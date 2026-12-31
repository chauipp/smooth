# Desktop buttons implementation plan

Use executing-plans in the existing Win10 worktree. Rust and Win32. Preserve ordinary mouse input, existing music changes and script startup.

- [x] Task 1: Route mouse events
  - [x] Test side button direction, release and meter bounds in crates/shell/src/win.rs and app.rs with cargo test -p smooth-shell mouse_trial.
  - [x] Add bar.desktop_buttons in crates/core/src/config.rs. Queue wheel_desk(1) for Back and wheel_desk(-1) for Forward. Close a meter on an external click using screen hit testing.
- [x] Task 2: Trial
  - [x] Run cargo test --workspace and cargo build --release. Back up smooth.exe, stop only the matching script, restart and verify process paths and input.

## Kết quả
[Summary](../summaries/2026-12-31-desktop-buttons-summary.md)
