# AI agent task orchestrator

## 2026/08/29

- Connect project to remote Git repository.

## 2026/08/30

- Build local-first AI agent task orchestrator MVP

## 2026/08/31

- feat: add Codex usage and pausable TODO tasks

- feat: add completed and failed task history

- chore: move development UI to port 4300

## 2026/09/01

- feat: adopt balanced task verification policy

- feat: add review-gated task publishing with canonical agent commit summaries.

## 2026/09/02

- Remove the Electron application menu and add a draggable custom title bar with a secure close control.

- feat: hide claimed tasks and require approval before removing published task branches.

## 2026/09/03

- Make the taskboard close button close both Electron and browser windows.

- Add selectable Codex reasoning strength for task creation and retries.

- Add icon-based review actions with revision prompts, task lineage, and rejected branch cleanup.

- Cover review retry lineage, revision guidance, and rejected branch cleanup with API tests.

- fix: resolve merge regressions in task creation, migrations, and retry dialogs.

## 2026/09/04

- feat: make retry and reject available from every task detail with safe active-run cancellation and branch cleanup.

- feat: add retry prompts that continue work on the existing task branch.

- refactor: modularize the Angular dashboard with typed components and reliable task approval actions.

- feat: add a secure Electron window minimize control to the custom title bar.

- Fix Electron development startup and restore functional sandboxed window controls with a CommonJS preload bridge.

- Add a collapsible icon sidebar and move task history into a dedicated Angular page.

## 2026/09/05

- Keep the desktop header and navigation fixed while taskboard content scrolls.

- Keep all Taskboard statuses in one horizontal row and move compact Codex usage indicators into the fixed header.

- feat: group tasks by shared Feature branches and add a graphical branch history page.

- fix: generate unique Feature branch names and report duplicate conflicts clearly.

- feat: add a header play-pause control for gating Worker task claims.

## 2026/09/06

- feat: rebase Feature branches onto main before fast-forwarding and pushing main.

- feat: show precise Codex reset timing and render synchronized, color-coded Feature branch history with continuous fork connections.

## 2026/09/07

- feat: refine Feature maps with persistent branch ordering, clean main connectors, and project-scoped Feature creation controls.

- fix: preserve Worker dispatch state across restarts and return interrupted tasks to paused Todo.

## 2026/09/08

- fix: keep retries and interrupted Feature tasks dispatchable across restarts while preserving the user's inspected branch.

- feat: replace Feature branch maps with lazy-loaded interactive Cytoscape graphs.

- fix: preserve Cytoscape branch graph view state across refreshes and add a reset-view control.

## 2026/09/09

- feat: add Feature branch endpoint controls for creating preselected tasks.

- fix: require all Feature branches to start from main and normalize legacy nested bases.

## 2026/09/10

- Publish only approved Feature task commits to main with cherry-pick and review-gated Codex conflict resolution.

- Add user-selected Review branches with explicit exit, approval, and project-level Worker blocking.

- Create linked Retry tasks with new IDs while preserving superseded task history and Feature branch lineage.

- Capture and display per-run file summaries and read-only code diffs in task details.

## 2026/09/11

- Present each task run as an expandable per-file commit diff with line-level changes.

- Keep Taskboard errors visible until users dismiss them with an accessible close control.

- Make the desktop header draggable everywhere except interactive buttons.

- Fit the Feature branch graph to the window and add a project selector.

## 2026/09/12

- Limit Done, Rejected, and Failed columns to five recent tasks and fit scrollable Taskboard columns to the window.

- Preserve full task card heights while scrolling each Taskboard status column independently.

- Separate the sidebar from a viewport-locked content pane with page-specific internal scrolling.

## 2026/09/13

- Persist the selected Feature project and per-project zoom multiplier across page and app reloads.

- Keep visible Feature branch labels pinned to the graph's left edge while vertically tracking their lanes.

## 2026/09/15

- Add fan-out Feature branch actions for task creation and safely resetting local branch pointers to main.

- Protect single and bulk Feature pointer resets from review-state tasks and add an atomic red reset-all control.

- Render main commits chronologically and preserve pointer reset checkpoints in rightmost HEAD-anchored branch histories.

- Detach dragged navigation pages into secure Electron windows after crossing the sidebar threshold.

- Add confirmed hierarchical Feature branch deletion controls that remove local Git refs or Feature records while preserving task history.

- Enable confirmed Git deletion for unconfigured legacy agent and Feature branches from their HEAD nodes.

- Align each Feature HEAD with its actual main commit, reserve left-side history space, and replace ambiguous dashed reset edges with labeled muted nodes.

## 2026/09/16

- Stabilize Feature graph view state and add main-aligned POINTER markers that separate pre-reset history from current branch work.

- Run only the current Todo batch and automatically retry Codex quota-limited tasks after usage resets.

- Add a Settings page with five persistent, synchronized color themes for the Angular desktop app.

## 2026/09/17

- Publish complete Feature retry history as one commit while preserving failed-attempt checkpoints.

## 2026/09/18

- Create Feature Git branches immediately and materialize missing branches during pointer resets.

- Replace Agentboard's desktop and header icons with a compact C-and-crossbar mark.

## 2026/09/19

- Add a native Electron folder picker for project repository paths.

- Initialize project branch maps from existing Git history and render main-only repositories.

- Add Traditional Chinese documentation with a linked English primary README.

## 2026/09/27

- Add local frontend connections with loopback-only iframe embedding and CSP support.

## 2026/09/29

- Enable dragging connected frontend pages into dedicated Electron windows.

## 2026/10/16

- Persist per-task Codex model and reasoning selections across execution, retries, and conflict resolution.

- Repair stale task foreign keys during database migrations while preserving Feature and task history.

- Load the complete Codex model catalog dynamically with model-specific reasoning options.

## 2026/10/17

- Prevent Electron header drag regions from blocking interactions in task modals.

- Add a detachable update log page that securely displays packaged worklog entries newest first.

## 2026/11/12

- Migrate the desktop app from Electron to Tauri 2 with native window controls, a bundled authenticated Node.js backend, first-launch SQLite and connection migration, updated installers, and an explicit tslib dependency for Angular builds.

- Make the native Rust desktop client the default with task workflows, interactive Git graphs, detachable previews, and portable packaging, coordinate shared SQLite access with Tauri, and fix task retry SQL while updating model and conflict-resolution tests.

## 2026/11/13

- Add SVG icons to collapsed Rust navigation, show Crust and WebViewer memory alongside five-hour and weekly Codex quotas, and enable window dragging from the toolbar.

## 2026/11/15

- Share the native backend, SQLite database, and worker with browser development through an authenticated local bridge, add an isolated browser mode and per-database locking, and enable task review and existing Feature branch registration from the Rust and Angular graphs.
