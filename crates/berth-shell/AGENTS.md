# berth-shell

Repo-wide rules are in the root `AGENTS.md`. This crate is the only place for `unsafe` and Win32: monitors, the desktop layer, glass, the media session, the guard, autostart, paths, the run log, and for external widgets the mouse as Windows sees it (`pointer.rs`), ending a stuck view's process (`webview_process.rs`) and the archive chooser (`file_dialog.rs`).

Every module is behind `#[cfg(windows)]`. On Linux the crate is empty. `cargo test -p berth-shell` then reports 0 tests. That run does not exercise this code. Real tests need the owner's Windows:

```sh
tools/win/berth-win cargo test -p berth-shell
tools/win/berth-win cargo clippy -p berth-shell --all-targets -- -D warnings
tools/win/berth-win cargo run -p berth-shell --example probe
```

`probe` prints monitors, then events for 20 seconds. `-- --media` prints the session (read only). `-- --tile` shows a coral tile. Those drive the real desktop; do not run them unattended.

## Boundaries

- Public functions are safe. `unsafe` stays in the body, with `# Safety` when the invariant is not obvious. Cite the Win32 doc or the measurement the way `desktop_layer.rs` and `events.rs` already do.
- No Tauri dependency. The app passes `WindowHandle(isize)`.
- No `SetWindowRgn`. No `SetParent` onto the desktop (`Progman` / `WorkerW`). A tile is a tool window, not activated, out of Alt+Tab and the taskbar (`make_desktop_tile`).
- Do not hide the native taskbar here until a `RestoreAction` can put it back. Lot 1's marker stores an empty action list on purpose.
- Paths and the Run key use `Berth` in release and `Berth-dev` in debug (`cfg!(debug_assertions)` in `paths.rs`). Keep that compile-time split so a bench cannot write an installed Berth's files.
- The guard marker belongs to the process that wrote it (pid + creation time). `pending_marker` applies only when that process is gone. Never clear a live owner's marker.
- `set_autostart` writes or deletes one `HKCU` Run value and nothing else.
- Tray restart rules (`Sweep`, identity, `reuses_entry`, `early_re_adds`, `stale`) live in `berth-core`. This crate depends on `berth-core` for them. Win32 stays here: `IsWindow`, the owner process id, the timers and the run log.
