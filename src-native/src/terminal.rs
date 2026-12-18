use crate::app::{BG, MUTED};
use eframe::egui::{self, Color32, Event, FontId, Key, Modifiers, Pos2, Rect, Vec2};
use portable_pty::{native_pty_system, Child, CommandBuilder, MasterPty, PtySize};
use std::{
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{mpsc, Arc, Mutex},
    thread,
};

const SCROLLBACK: usize = 2_000;
const PADDING: f32 = 8.0;

#[derive(Default)]
pub struct Terminal {
    session: Option<Session>,
    error: Option<String>,
}

struct Session {
    directory: PathBuf,
    master: Box<dyn MasterPty + Send>,
    child: Option<Box<dyn Child + Send + Sync>>,
    input: mpsc::SyncSender<Vec<u8>>,
    parser: Arc<Mutex<vt100::Parser<TerminalReplies>>>,
    size: PtySize,
    exit: Option<String>,
}

#[derive(Default)]
struct TerminalReplies(Vec<u8>);

impl vt100::Callbacks for TerminalReplies {
    fn unhandled_csi(
        &mut self,
        screen: &mut vt100::Screen,
        first: Option<u8>,
        second: Option<u8>,
        params: &[&[u16]],
        command: char,
    ) {
        match (first, second, params, command) {
            (None, None, [[5]], 'n') => self.0.extend_from_slice(b"\x1b[0n"),
            // Windows ConPTY waits for this cursor report before starting the shell.
            (None | Some(b'?'), None, [[6]], 'n') => {
                let (row, col) = screen.cursor_position();
                let prefix = if first.is_some() { "?" } else { "" };
                let _ = write!(self.0, "\x1b[{prefix}{};{}R", row + 1, col + 1);
            }
            _ => {}
        }
    }
}

impl Session {
    fn start(
        ctx: egui::Context,
        directory: PathBuf,
        size: PtySize,
        mut command: CommandBuilder,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        command.cwd(&directory);
        command.env("TERM", "xterm-256color");

        let pair = native_pty_system().openpty(size)?;
        let mut reader = pair.master.try_clone_reader()?;
        let mut writer = pair.master.take_writer()?;
        let child = pair.slave.spawn_command(command)?;
        drop(pair.slave);

        let parser = Arc::new(Mutex::new(vt100::Parser::new_with_callbacks(
            size.rows,
            size.cols,
            SCROLLBACK,
            TerminalReplies::default(),
        )));
        let output = Arc::clone(&parser);
        let (input, pending) = mpsc::sync_channel::<Vec<u8>>(128);
        let terminal_replies = input.clone();
        thread::spawn(move || {
            let mut bytes = [0; 8192];
            loop {
                match reader.read(&mut bytes) {
                    Ok(0) => break,
                    Ok(count) => {
                        let replies = {
                            let mut parser = output.lock().unwrap();
                            parser.process(&bytes[..count]);
                            std::mem::take(&mut parser.callbacks_mut().0)
                        };
                        if !replies.is_empty() {
                            let _ = terminal_replies.try_send(replies);
                        }
                        ctx.request_repaint();
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                    Err(_) => break,
                }
            }
            ctx.request_repaint();
        });
        thread::spawn(move || {
            for bytes in pending {
                if writer
                    .write_all(&bytes)
                    .and_then(|()| writer.flush())
                    .is_err()
                {
                    break;
                }
            }
        });
        Ok(Self {
            directory,
            master: pair.master,
            child: Some(child),
            input,
            parser,
            size,
            exit: None,
        })
    }

    fn poll_exit(&mut self) -> std::io::Result<()> {
        if let Some(child) = &mut self.child {
            if let Some(status) = child.try_wait()? {
                self.exit = Some(format!("Shell exited ({status})."));
                self.child = None;
            }
        }
        Ok(())
    }

    fn resize(&mut self, size: PtySize) -> Result<(), Box<dyn std::error::Error>> {
        if self.size == size || self.child.is_none() {
            return Ok(());
        }
        self.master.resize(size)?;
        self.parser
            .lock()
            .unwrap()
            .screen_mut()
            .set_size(size.rows, size.cols);
        self.size = size;
        Ok(())
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            thread::spawn(move || {
                let _ = child.wait();
            });
        }
    }
}

#[cfg(windows)]
fn shell_command() -> CommandBuilder {
    let executable = std::env::var_os("SystemRoot").map_or_else(
        || PathBuf::from("powershell.exe"),
        |root| PathBuf::from(root).join(r"System32\WindowsPowerShell\v1.0\powershell.exe"),
    );
    let mut command = CommandBuilder::new(executable);
    command.arg("-NoLogo");
    command
}

#[cfg(not(windows))]
fn shell_command() -> CommandBuilder {
    CommandBuilder::new(
        std::env::var_os("SHELL")
            .filter(|shell| !shell.is_empty())
            .unwrap_or_else(|| "/bin/sh".into()),
    )
}

impl Terminal {
    pub fn show(&mut self, ui: &mut egui::Ui, project_directory: Option<&Path>) {
        if let Some(session) = &mut self.session {
            if let Err(error) = session.poll_exit() {
                self.error = Some(format!("Could not check the shell status: {error}"));
            }
        }
        let directory = project_directory
            .map(Path::to_path_buf)
            .or_else(dirs::home_dir)
            .unwrap_or_else(|| PathBuf::from("."));
        let running = self
            .session
            .as_ref()
            .is_some_and(|session| session.child.is_some());
        let mut start = false;
        let mut copy = false;
        ui.horizontal(|ui| {
            ui.heading("Terminal");
            if running {
                if ui.button("Stop shell").clicked() {
                    self.session = None;
                    self.error = None;
                }
            } else {
                start = ui.button("Start shell").clicked();
            }
            copy = ui
                .add_enabled(self.session.is_some(), egui::Button::new("Copy screen"))
                .clicked();
        });
        let starting_directory = self
            .session
            .as_ref()
            .map_or(&directory, |session| &session.directory);
        let directory_label = if self.session.is_some() {
            "Started in"
        } else {
            "Start in"
        };
        ui.label(
            egui::RichText::new(format!(
                "{directory_label} {}",
                starting_directory.display()
            ))
            .color(MUTED),
        );
        if let Some(exit) = self
            .session
            .as_ref()
            .and_then(|session| session.exit.as_ref())
        {
            ui.label(exit);
        }
        if let Some(error) = &self.error {
            ui.horizontal_wrapped(|ui| {
                crate::app::copy_button(ui, error);
                ui.colored_label(Color32::LIGHT_RED, error);
            });
        }

        let font = FontId::monospace(14.0);
        let cell =
            ui.fonts_mut(|fonts| Vec2::new(fonts.glyph_width(&font, 'M'), fonts.row_height(&font)));
        let (rect, response) = ui.allocate_exact_size(ui.available_size(), egui::Sense::click());
        let size = PtySize {
            rows: ((rect.height() - 2.0 * PADDING) / cell.y)
                .floor()
                .clamp(1.0, 200.0) as u16,
            cols: ((rect.width() - 2.0 * PADDING) / cell.x)
                .floor()
                .clamp(1.0, 400.0) as u16,
            pixel_width: 0,
            pixel_height: 0,
        };
        if start {
            match Session::start(ui.ctx().clone(), directory, size, shell_command()) {
                Ok(session) => {
                    self.session = Some(session);
                    self.error = None;
                    response.request_focus();
                }
                Err(error) => self.error = Some(format!("Could not start the shell: {error}")),
            }
            ui.ctx().request_repaint();
        }
        let painter = ui.painter().with_clip_rect(rect);
        painter.rect_filled(rect, 4.0, BG.gamma_multiply(0.62));
        let Some(session) = &mut self.session else {
            painter.text(
                rect.min + Vec2::splat(PADDING),
                egui::Align2::LEFT_TOP,
                "Start a shell to run commands.",
                font,
                MUTED,
            );
            return;
        };
        if let Err(error) = session.resize(size) {
            self.error = Some(format!("Could not resize the shell: {error}"));
        }

        if response.clicked() {
            response.request_focus();
        }
        let focused = response.has_focus() && session.child.is_some();
        let mut parser = session.parser.lock().unwrap();
        let screen = parser.screen_mut();
        if response.hovered() {
            let rows: f32 = ui.input(|input| {
                input
                    .events
                    .iter()
                    .filter_map(|event| {
                        let Event::MouseWheel { unit, delta, .. } = event else {
                            return None;
                        };
                        Some(
                            delta.y
                                * match unit {
                                    egui::MouseWheelUnit::Point => 1.0 / cell.y,
                                    egui::MouseWheelUnit::Line => 1.0,
                                    egui::MouseWheelUnit::Page => f32::from(size.rows),
                                },
                        )
                    })
                    .sum()
            });
            if rows != 0.0 {
                let offset = if rows > 0.0 {
                    screen.scrollback().saturating_add(rows.ceil() as usize)
                } else {
                    screen.scrollback().saturating_sub((-rows).ceil() as usize)
                };
                screen.set_scrollback(offset);
            }
        }
        if focused {
            ui.memory_mut(|memory| {
                memory.set_focus_lock_filter(
                    response.id,
                    egui::EventFilter {
                        tab: true,
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        escape: true,
                    },
                )
            });
            let bytes = ui.input(|input| {
                let mut bytes = Vec::new();
                for event in &input.events {
                    copy |= matches!(event, Event::Copy) && !input.modifiers.ctrl;
                    if let Event::Key {
                        key: Key::C,
                        pressed: true,
                        modifiers,
                        ..
                    } = event
                    {
                        copy |= modifiers.command && modifiers.shift;
                    }
                    terminal_input(event, input.modifiers, screen, &mut bytes);
                }
                bytes
            });
            if !bytes.is_empty() {
                match session.input.try_send(bytes) {
                    Ok(()) => screen.set_scrollback(0),
                    Err(error) => {
                        self.error = Some(format!("Could not send input to the shell: {error}"));
                    }
                }
            }
        }
        if copy {
            ui.ctx().copy_text(screen.contents());
        }
        let origin = rect.min + Vec2::splat(PADDING);
        draw_screen(&painter, screen, origin, cell, &font);
        if focused && screen.scrollback() == 0 && !screen.hide_cursor() {
            let (row, col) = screen.cursor_position();
            let position = origin + Vec2::new(f32::from(col) * cell.x, f32::from(row) * cell.y);
            let cursor = Rect::from_min_size(position, Vec2::new(2.0, cell.y));
            painter.rect_filled(cursor, 0.0, Color32::LIGHT_BLUE);
            ui.output_mut(|output| {
                output.ime = Some(egui::output::IMEOutput {
                    purpose: egui::IMEPurpose::Normal,
                    rect,
                    cursor_rect: cursor,
                    should_interrupt_composition: false,
                });
            });
        }
    }
}

fn terminal_input(
    event: &Event,
    modifiers: Modifiers,
    screen: &vt100::Screen,
    bytes: &mut Vec<u8>,
) {
    match event {
        Event::Text(text) | Event::Ime(egui::ImeEvent::Commit(text)) => {
            bytes.extend_from_slice(text.as_bytes());
        }
        Event::Paste(text) => {
            if screen.bracketed_paste() {
                bytes.extend_from_slice(b"\x1b[200~");
            }
            bytes.extend_from_slice(text.replace('\n', "\r").as_bytes());
            if screen.bracketed_paste() {
                bytes.extend_from_slice(b"\x1b[201~");
            }
        }
        // egui converts Ctrl+C and Ctrl+X into clipboard events on Windows and Linux.
        Event::Copy if modifiers.ctrl => bytes.push(3),
        Event::Cut if modifiers.ctrl => bytes.push(24),
        Event::Key {
            key,
            pressed: true,
            modifiers,
            ..
        } => {
            if modifiers.command && modifiers.shift && *key == Key::C {
                return;
            }
            if modifiers.ctrl && !modifiers.alt {
                if let [letter @ b'A'..=b'Z'] = key.name().as_bytes() {
                    bytes.push(letter - b'A' + 1);
                    return;
                }
            }
            let prefix = if screen.application_cursor() {
                b'O'
            } else {
                b'['
            };
            let arrow = match key {
                Key::ArrowUp => Some(b'A'),
                Key::ArrowDown => Some(b'B'),
                Key::ArrowRight => Some(b'C'),
                Key::ArrowLeft => Some(b'D'),
                Key::Home => Some(b'H'),
                Key::End => Some(b'F'),
                _ => None,
            };
            if let Some(direction) = arrow {
                bytes.extend([0x1b, prefix, direction]);
                return;
            }
            bytes.extend_from_slice(match key {
                Key::Enter => b"\r",
                Key::Tab if modifiers.shift => b"\x1b[Z",
                Key::Tab => b"\t",
                Key::Backspace => b"\x7f",
                Key::Escape => b"\x1b",
                Key::Insert => b"\x1b[2~",
                Key::Delete => b"\x1b[3~",
                Key::PageUp => b"\x1b[5~",
                Key::PageDown => b"\x1b[6~",
                Key::F1 => b"\x1bOP",
                Key::F2 => b"\x1bOQ",
                Key::F3 => b"\x1bOR",
                Key::F4 => b"\x1bOS",
                Key::F5 => b"\x1b[15~",
                Key::F6 => b"\x1b[17~",
                Key::F7 => b"\x1b[18~",
                Key::F8 => b"\x1b[19~",
                Key::F9 => b"\x1b[20~",
                Key::F10 => b"\x1b[21~",
                Key::F11 => b"\x1b[23~",
                Key::F12 => b"\x1b[24~",
                _ => b"",
            });
        }
        _ => {}
    }
}

fn draw_screen(
    painter: &egui::Painter,
    screen: &vt100::Screen,
    origin: Pos2,
    cell: Vec2,
    font: &FontId,
) {
    let (rows, cols) = screen.size();
    for row in 0..rows {
        for col in 0..cols {
            let Some(entry) = screen
                .cell(row, col)
                .filter(|entry| !entry.is_wide_continuation())
            else {
                continue;
            };
            let pos = origin + Vec2::new(f32::from(col) * cell.x, f32::from(row) * cell.y);
            let fg = terminal_color(entry.fgcolor(), Color32::LIGHT_GRAY);
            let bg = terminal_color(entry.bgcolor(), Color32::TRANSPARENT);
            let (fg, bg) = if entry.inverse() {
                (terminal_color(entry.bgcolor(), BG), fg)
            } else {
                (fg, bg)
            };
            if bg != Color32::TRANSPARENT {
                let width = if entry.is_wide() {
                    cell.x * 2.0
                } else {
                    cell.x
                };
                painter.rect_filled(Rect::from_min_size(pos, Vec2::new(width, cell.y)), 0.0, bg);
            }
            if entry.has_contents() {
                painter.text(
                    pos,
                    egui::Align2::LEFT_TOP,
                    entry.contents(),
                    font.clone(),
                    fg,
                );
            }
        }
    }
}

fn terminal_color(color: vt100::Color, default: Color32) -> Color32 {
    const ANSI: [u32; 16] = [
        0x000000, 0xcd3131, 0x0dbc79, 0xe5e510, 0x2472c8, 0xbc3fbc, 0x11a8cd, 0xe5e5e5, 0x666666,
        0xf14c4c, 0x23d18b, 0xf5f543, 0x3b8eea, 0xd670d6, 0x29b8db, 0xffffff,
    ];
    match color {
        vt100::Color::Default => default,
        vt100::Color::Rgb(r, g, b) => Color32::from_rgb(r, g, b),
        vt100::Color::Idx(index @ 0..=15) => {
            let rgb = ANSI[usize::from(index)];
            Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
        }
        vt100::Color::Idx(index @ 16..=231) => {
            let index = index - 16;
            let levels = [0, 95, 135, 175, 215, 255];
            Color32::from_rgb(
                levels[usize::from(index / 36)],
                levels[usize::from(index / 6 % 6)],
                levels[usize::from(index % 6)],
            )
        }
        vt100::Color::Idx(index) => Color32::from_gray(8 + (index - 232) * 10),
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn powershell_accepts_input_and_returns_output_through_the_pty() {
        let directory = std::env::temp_dir();
        let size = PtySize {
            rows: 24,
            cols: 100,
            pixel_width: 0,
            pixel_height: 0,
        };
        let mut command = shell_command();
        command.arg("-NoProfile");
        let mut session =
            Session::start(egui::Context::default(), directory, size, command).unwrap();
        let wait_for_output = |session: &mut Session, marker| {
            let deadline = Instant::now() + Duration::from_secs(10);
            loop {
                session.poll_exit().unwrap();
                let output = session.parser.lock().unwrap().screen().contents();
                if output.contains(marker) {
                    break;
                }
                assert!(
                    session.exit.is_none() && Instant::now() < deadline,
                    "Waiting for {marker:?}, shell status {:?}, terminal output:\n{output}",
                    session.exit,
                );
                thread::sleep(Duration::from_millis(30));
            }
        };
        wait_for_output(&mut session, "PS ");
        session.resize(PtySize { cols: 90, ..size }).unwrap();
        session
            .input
            .send(b"Write-Output ('agentboard-' + 'pty-smoke')\r".to_vec())
            .unwrap();
        wait_for_output(&mut session, "agentboard-pty-smoke");
        session.input.send(b"exit\r".to_vec()).unwrap();
        let deadline = Instant::now() + Duration::from_secs(10);
        while session.exit.is_none() {
            session.poll_exit().unwrap();
            assert!(Instant::now() < deadline, "PowerShell did not exit");
            thread::sleep(Duration::from_millis(30));
        }
    }
}
