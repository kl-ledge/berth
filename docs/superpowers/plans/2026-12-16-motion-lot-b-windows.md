# Motion lot B — Windows and dock — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Windows' own minimize and restore animation flies to and from the window's app icon in Berth's dock (Berth answers `HSHELL_GETMINRECT`), and a window Berth places (Ctrl Alt chords, Win+arrows, drop on a zone, the app menu's « Ancrer ») glides to its place in 240 ms ease-pop under `full` motion, if the bench keeps it.

**Architecture:** The decision is pure and lives in berth-core: `dock::min_rect` turns the dock's slots, its reported plate and its visibility into one target rectangle per dock and picks the one for a window's app and screen; `placement::glide` says where a gliding window stands at each instant. berth-shell's event listener thread already owns a registered shell hook window (`crates/berth-shell/src/events.rs:206-221`); it answers `HSHELL_GETMINRECT` synchronously from a callback the app gives at spawn, and never decides. The app keeps a small table (dock targets, window → app key) in managed state, refreshed when the docks sync, when a plate is reported and when the running windows are read, so the hook thread never takes the core lock. The glide runs on its own thread, paced on DWM frames like the dock slide (`apps/berth/src-tauri/src/dock/slide.rs:124-164`), and moves the window with the existing `berth_shell::move_window` (`SWP_ASYNCWINDOWPOS`).

**Tech Stack:** Rust (berth-core, berth-shell, Tauri 2 app crate `berth`), cargo test via `tools/win/berth-win`; no view, no CSS, no settings change.

**Spec:** `docs/superpowers/specs/2026-12-16-motion-menus-settings-design.md`, « Lot B — Fenêtres et dock », « Niveaux de mouvement », « Durées et courbes » (`--ease-pop`, `--dur-place`), « À éviter absolument ». Mockups: `docs/mockups/motion-menus/Main.dc.html` (minimize/restore scenes), `Spec.dc.html` (tokens).

## Global Constraints

- Base: the branch where lot A's `berth_core::motion` module is committed (lot A plan `docs/superpowers/plans/2026-12-16-motion-lot-a-surfaces.md`). Tasks 2 to 6 do not need it; Task 7 does. If the glide runs on lot A's `crate::frames::animate`: `animate` drops the animation without a step when the frame thread can't start, so the caller checks `crate::frames::ticking() -> bool` right after it and sets the final state itself. Nothing is pushed or merged without the owner's go; PRs wait for Lyssaen's review.
- **Stop rule.** Task 1 is a bench spike. If it shows that Windows does not use Berth's rectangle with the native taskbar hidden and Windows' animations on, the lot stops after Task 1: the controller records the result and asks the owner. The ghost fallback (DWM thumbnail animated by Berth, native transitions off) is not in this plan. Point 3 of the spec (the glide, Tasks 7 to 9) does not depend on the spike; it runs only if the owner says so after a negative spike.
- **Motion levels** (spec table « Niveaux de mouvement »): minimize target given under `full` and `reduced` (Windows' animation is Windows'), nothing under `none` (`Motion::None`). The glide runs under `full` only; `reduced` and `none` move the window at once, as today. « Comme Windows » (`Motion::System`) resolves through lot A's `berth_core::motion::motion_level`.
- `unsafe` and Win32 only in `crates/berth-shell`, each `unsafe` with a `// SAFETY:` comment; berth-core has no Windows, Tauri or network. No `SetWindowRgn` (AGENTS.md rule 9).
- Lock rule: the shell hook thread never takes the core lock and never calls Win32 while holding a lock of the app; the table's lock is held only to copy or swap data. Nothing on the main thread waits on the glide.
- No settings version change, no snapshot change, no new Tauri command, no capability change.
- English code and docs, French UI strings (none in this lot), `//!` on every new module, `///` on every public item, files around 300 lines (`crates/berth-core/src/core/dock_tests.rs` is already 389: new core tests go in a new file).
- Conventional Commits without scope (`feat:`, `fix:`, `docs:`), body ending with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
- **Full gate:** `tools/check.sh` on the owner's machine (WSL + Windows through `tools/win/berth-win`). Linux-only runs for berth-core: `cargo test -p berth-core`, `cargo clippy -p berth-core --all-targets -- -D warnings`, `cargo fmt --all -- --check`. One heavy suite at a time. Never claim a Windows test ran unless it ran through `tools/win/berth-win`.
- Never start the installed Berth, never push. Bench runs are the controller's (Tasks 1, 6, 9), with the owner warned first (`AGENTS.md`, « Testing »; `docs/recette/README.md`). Acceptance notes (French, like the others) go in `docs/recette/motion-lot-b.md`.

## Review Focus

1. The `HSHELL_GETMINRECT` answer reads and writes `lParam` only under the conditions the spike recorded (non-null, sent from another thread); a posted message or a null pointer is answered `LRESULT(0)` without touching memory — tested in Task 3.
2. The hook thread's answer takes only the app's table lock, never the core lock, and does no Win32 call under it; the table is refreshed outside the core lock — checked in Task 5's review and by its tests.
3. The target rectangle: the icon of the window's app in the dock of the window's screen; the primary's dock for a screen without one; the bottom edge at the dock's centre while that dock is hidden; nothing for a window with no dock icon (not listed); nothing under `Motion::None` — tested in Task 2.
4. The glide never runs under `reduced`/`none`, never for a placement that restores a maximized window in the same move (`restore_first`), stops when the primary button goes down or when the same window is placed again, and its last frame is exactly the planned rectangle — tested in Tasks 7 and 8.
5. A drop (`placement::place_on`, main thread) still returns at once: the glide is a thread of its own — Task 8.

---

### Task 1: Spike — does Windows use Berth's minimize rectangle? (controller, bench)

**Files:**
- Scratch branch `spike/getminrect` from this lot's head, never merged: `crates/berth-shell/src/events.rs` (probe branch in `window_proc`, beside `:260`).
- Create on the lot branch: `docs/recette/motion-lot-b.md` (section « Spike HSHELL_GETMINRECT »).

**Interfaces:**
- Produces: the recorded facts Task 3 relies on: whether `HSHELL_GETMINRECT` (code 5) reaches Berth's shell hook window at all; the `InSendMessageEx(None)` flags seen; whether `lParam` is a readable `SHELLHOOKINFO` (its `hwnd` equals the minimized window); the incoming `rc` (all zero, or Explorer's answer); whether Windows animates towards Berth's rectangle when Berth writes it and returns 1; whether it does when Berth writes it and returns 0.

- [ ] **Step 1: Probe.** On `spike/getminrect`, in `window_proc`'s shell hook branch, before `win_events::on_shell_hook`: when `wparam.0 & !HSHELL_HIGHBIT == 5`, log one line `events: GETMINRECT lparam={:#x} sent={:#x}` with `InSendMessageEx(None)`; when `lparam != 0` and the flags are not `ISMEX_NOSEND`, read the `SHELLHOOKINFO` (`windows::Win32::UI::Shell::SHELLHOOKINFO` if the `Win32_UI_Shell` feature, already on in `crates/berth-shell/Cargo.toml`, exposes it; otherwise a private `#[repr(C)] struct { hwnd: HWND, rc: RECT }`, the layout Microsoft Learn gives) and log its `hwnd` and `rc`. Under `cfg(debug_assertions)` only, when `BERTH_SPIKE_MINRECT` is `write1`, write into `rc` the top-left 64 × 64 of the window's monitor (`MonitorFromWindow(…, MONITOR_DEFAULTTONEAREST)` + `GetMonitorInfoW`, `rcMonitor`) and return `LRESULT(1)`; when it is `write0`, write the same and return `LRESULT(0)`; otherwise return `LRESULT(0)` as today. Sources to cite in the probe: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-registershellhookwindow> (`HSHELL_GETMINRECT`, `SHELLHOOKINFO`), <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-insendmessageex>.
- [ ] **Step 2: Build.** `tools/win/berth-win tauri build --debug`.
- [ ] **Step 3: Preconditions on the bench**, written down: Berth's debug build hides the native taskbar (`berth.log` has « taskbar: hid »); Windows « Animation effects » on (Settings › Accessibility › Visual effects) and « Animate windows when minimizing and maximizing » on (`SystemPropertiesPerformance.exe`); the dock shown on the primary.
- [ ] **Step 4: Three runs**, each after `tools/win/berth-win stop` and the debug exe with `--restore`: without the variable, then `WSLENV=BERTH_SPIKE_MINRECT BERTH_SPIKE_MINRECT=write1 tools/win/berth-win run`, then the same with `write0`. In each run, with the owner watching (warn first, `bt idle 120` before every action): minimize Notepad by its title-bar button; restore it by its dock icon; minimize it with Win+↓; minimize and restore a Notepad on the portrait screen. Ask the owner where each animation went (dock, bottom-left, the top-left corner of the screen, nowhere) and note the answer verbatim beside the log lines.
- [ ] **Step 5: Verdict.** GO when, in the `write1` run, the minimize and the restore of the primary's Notepad visibly fly to and from the top-left corner and the log shows the message sent with a readable `SHELLHOOKINFO`. Record which return value Windows needs (`write1` and/or `write0`). NO-GO otherwise: record it, stop the lot (stop rule), ask the owner.
- [ ] **Step 6: Record** in `docs/recette/motion-lot-b.md` (« Spike HSHELL_GETMINRECT » : build, preconditions, the three runs, the log lines, the owner's words, the verdict). Delete the scratch branch locally once recorded. Commit on the lot branch `docs: record whether windows takes berth's minimize rectangle`.

### Task 2: Pure minimize target (berth-core)

**Files:**
- Create: `crates/berth-core/src/dock/min_rect.rs` (module + `#[cfg(test)] mod tests`)
- Modify: `crates/berth-core/src/dock/mod.rs` (`mod min_rect;` and its `pub use`), `crates/berth-core/src/dock/geometry.rs` (new `SHELL_PAD_BOTTOM`, exported beside `SHELL_PAD_X`; `min_rect` uses the existing `pub(super) fn physical`, `geometry.rs:41`)
- Modify: `crates/berth-core/src/core/dock.rs:224` (`fn dock_items` → `pub(super) fn dock_items`), `crates/berth-core/src/core/dock_layout.rs` (`Core::dock_targets`)
- Create: `crates/berth-core/src/core/dock_target_tests.rs`, declared in `crates/berth-core/src/core/mod.rs` beside `mod dock_tests;` (`:17`)
- Modify: `crates/berth-core/README.md` (the new public items)

**Interfaces:**
- Produces, all in `berth_core::dock`:
  - `pub const SHELL_PAD_BOTTOM: f64 = 13.0;` — logical room under the icons in the shell; mirrors `padding: 0 16px 13px` of `.berth-dock-shell` (`apps/berth/src/views/dock/dock.css:23`).
  - `pub fn icon_offsets(items: &[DockItemView], dock_pct: u16, gap: u16) -> Vec<(AppKey, f64)>` — for each `DockItemView::App`, in order, the logical distance from the shell's left edge to the icon's left edge (padding included), using the same widths and gaps as `shell_width` (`geometry.rs:28-39`).
  - `#[derive(Debug, Clone, PartialEq, Eq)] pub struct DockTarget { pub monitor: Rect, pub primary: bool, pub shown: bool, pub icons: Vec<(AppKey, Rect)>, pub hidden: Rect }` — one dock: its monitor's bounds; whether it is the primary's; whether it is shown (`DockPlacement::visible`); each app icon's rectangle on the screen at rest (physical px, no magnification); the target while it is hidden: an icon-sized square standing on the monitor's bottom edge, centred on the shell's centre.
  - `pub fn dock_target(monitor: &MonitorInfo, plate: Option<Rect>, shown: bool, items: &[DockItemView], dock_pct: u16, gap: u16) -> DockTarget` — the shell is `plate` when the view reported one, else the shell at rest: `w = physical(shell_width)`, `h = physical(icon + SHELL_EXTRA)`, centred (`x = bounds.x + (bounds.w - w) / 2`), bottom at `bounds.y + bounds.h - physical(DOCK_FLOAT)`. An icon is `x = shell.x + physical(offset)`, `w = h = physical(icon_logical(dock_pct))`, bottom at `shell.y + shell.h - physical(SHELL_PAD_BOTTOM)`.
  - `pub fn min_rect(targets: &[DockTarget], key: &AppKey, window_monitor: Rect, motion: Motion) -> Option<Rect>` — `None` under `Motion::None`; the target whose `monitor == window_monitor`, else the one with `primary`; `None` when the key has no icon in it; `hidden` when not `shown`; else the key's icon.
- Produces on `Core`: `pub fn dock_targets(&self) -> Vec<DockTarget>` — one per `dock_layouts()` entry, same order (primary first), from the monitor, `dock_plate`, `visible`, `dock_items()`, `dock_pct`, `dock_gap`.

- [ ] **Step 1: Write the failing tests** in `dock/min_rect.rs`, with items `[app a, app b, separator, app c]`, pct 100, gap 12, the primary of `placement::fixtures` (3840 × 2160 at 125 %) and the plate `Rect { x: 1812, y: 2075, w: 216, h: 73 }` (the one of `core/dock_hide_tests.rs`):
  - `icon_offsets_follow_the_shell_width`: `[(a, 16.0), (b, 60.0), (c, 125.0)]`, and `125.0 + 32.0 + SHELL_PAD_X == shell_width(&items, 100, 12)` (173).
  - `an_icon_sits_in_the_reported_plate`: `dock_target(primary, Some(plate), true, …)` gives `c` at `Rect { x: 1968, y: 2092, w: 40, h: 40 }` and `a` at `x: 1832`.
  - `without_a_plate_the_shell_rests_centred_above_the_bottom`: `dock_target(primary, None, true, …)` gives `a` at `Rect { x: 1832, y: 2091, w: 40, h: 40 }` (shell x 1812, w 216, h 73, bottom 2147).
  - `a_hidden_dock_gives_the_bottom_edge_at_its_centre`: with the plate and `shown: false`, `min_rect(…, &c, primary.bounds, Motion::System)` is `Rect { x: 1900, y: 2120, w: 40, h: 40 }`.
  - `an_app_without_an_icon_gets_nothing`: key `z` → `None`, shown or hidden.
  - `no_motion_gives_nothing_and_reduced_still_gives_the_icon`: `Motion::None` → `None`; `Motion::Reduced` and `Motion::System` → the icon of `c`.
  - `a_window_takes_the_dock_of_its_own_screen`: two targets (primary and portrait of the fixtures), a window on the portrait gets the portrait dock's icon.
  - `a_screen_without_a_dock_uses_the_primary_dock`: one target (primary), window on the portrait → the primary's icon of `c`.
  In `core/dock_target_tests.rs`: `dock_targets_follow_the_layouts_and_the_plates` — the bench core of `dock_hide_tests.rs` (`core_with(vec![primary(), portrait()])`), `set_dock_screens(DockScreens::All)`, `set_dock_plate(primary, PLATE)`: two targets, primary first with `primary: true`; its first icon's `x == 1812 + 20`; each `shown` equals `dock_layouts()[i].visible`; the portrait target uses the resting shell (no plate).
- [ ] **Step 2: Run** `cargo test -p berth-core min_rect dock_target` — FAIL (missing items).
- [ ] **Step 3: Implement** `min_rect.rs`, the constant, `Core::dock_targets`; README lines.
- [ ] **Step 4: Run** `cargo test -p berth-core`, `cargo clippy -p berth-core --all-targets -- -D warnings`, `cargo fmt --all -- --check` — PASS.
- [ ] **Step 5: Commit** `feat: say where a minimized window goes in the dock`.

### Task 3: Answer HSHELL_GETMINRECT (berth-shell)

**Files:**
- Create: `crates/berth-shell/src/events/min_rect.rs` (+ `#[cfg(test)] mod tests` inline)
- Modify: `crates/berth-shell/src/events.rs` (`spawn` signature `:125`, thread-local source beside `CALLBACK` `:100-105`, `listen` `:166`, `window_proc` shell hook branch `:260`, the drop test `:288`), `crates/berth-shell/src/lib.rs:150` (export `MinRectQuery`), `crates/berth-shell/README.md`
- Modify: `apps/berth/src-tauri/src/app.rs:190` (pass `|_| None` for now; Task 5 wires the real answer)

**Interfaces:**
- Consumes: Task 1's record (flags and return value).
- Produces:
  - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub struct MinRectQuery { pub window: WindowHandle, pub monitor: (i32, i32, i32, i32) }` — the window being minimized or restored and the bounds of the monitor `MonitorFromWindow(MONITOR_DEFAULTTONEAREST)` gives for it (for a minimized window that is the monitor of its restored place, per Learn's `MonitorFromWindow` remarks).
  - `EventListener::spawn(on_event: impl Fn(ShellEvent) + Send + 'static, min_rect: impl Fn(MinRectQuery) -> Option<(i32, i32, i32, i32)> + Send + 'static) -> io::Result<EventListener>` — `min_rect` runs on the listener thread, synchronously, while the other application waits: it must only copy data.
  - In `events/min_rect.rs`: `pub(super) const HSHELL_GETMINRECT: usize = 5;`, `pub(super) fn on_get_min_rect(lparam: isize) -> LRESULT`, `fn edges(rect: (i32, i32, i32, i32)) -> RECT` (`(x, y, w, h)` → `left x, top y, right x + w, bottom y + h`), `fn fill(info: &mut SHELLHOOKINFO, answer: Option<(i32, i32, i32, i32)>) -> bool` (writes `rc` and returns true only for `Some`).

- [ ] **Step 1: Write the failing tests** (Windows): `edges_turn_a_size_into_right_and_bottom` (`(10, 20, 30, 40)` → `RECT { left: 10, top: 20, right: 40, bottom: 60 }`); `fill_writes_only_an_answer` (`None` leaves `rc` untouched and returns false; `Some` writes it and returns true); `a_null_pointer_is_answered_without_reading` (`on_get_min_rect(0) == LRESULT(0)` and the source is not called — a source that panics proves it); `listener_stops_when_dropped` updated to the new `spawn`.
- [ ] **Step 2: Run** `tools/win/berth-win cargo test -p berth-shell events` — FAIL.
- [ ] **Step 3: Implement.** `window_proc`: when `m == SHELL_HOOK` and `wparam.0 & !HSHELL_HIGHBIT == HSHELL_GETMINRECT`, return `min_rect::on_get_min_rect(lparam.0)`; other codes keep `win_events::on_shell_hook`. `on_get_min_rect`: return `LRESULT(0)` without reading when `lparam == 0` or `InSendMessageEx(None)` is `ISMEX_NOSEND` (or whatever flag set Task 1 recorded as unsafe); else read `hwnd`, build the query (monitor bounds through `MonitorFromWindow` + `GetMonitorInfoW`; `LRESULT(0)` when that fails), call the source from the thread-local, `fill`, and return the value Task 1 found Windows needs (`LRESULT(1)` if `write1` was the working run) when written, `LRESULT(0)` otherwise. `// SAFETY:` on the pointer read and write cites Task 1's record and the Learn page. Module docs: answers only; deciding is the caller's.
- [ ] **Step 4: Run** the same command and `tools/win/berth-win cargo clippy -p berth-shell --all-targets -- -D warnings` — PASS; `tools/win/berth-win cargo test -p berth` still builds with the `|_| None` source.
- [ ] **Step 5: Commit** `feat: let the shell ask berth where a window minimizes`.

### Task 4: The app's minimize table

**Files:**
- Create: `apps/berth/src-tauri/src/dock/min_rect.rs` (+ tests inline)
- Modify: `apps/berth/src-tauri/src/dock.rs:28-35` (`pub mod min_rect;`)

**Interfaces:**
- Consumes: `berth_core::dock::{DockTarget, min_rect}`, `berth_core::settings::Motion`, `berth_shell::{MinRectQuery, WindowHandle}`.
- Produces:
  - `#[derive(Debug, Default)] struct MinRects { targets: Vec<DockTarget>, motion: Motion, windows: Vec<(WindowHandle, AppKey)> }` and `fn answer_from(table: &MinRects, query: MinRectQuery) -> Option<Rect>` — the key of `query.window` in `windows` (`None` if absent: the window has no taskbar button, so no dock icon), then `berth_core::dock::min_rect(&table.targets, key, rect(query.monitor), table.motion)`.
  - `#[derive(Default)] pub struct MinRectState(Mutex<MinRects>)` (managed state).
  - `pub fn refresh(app: &AppHandle)` — reads `core.dock_targets()` and `core.settings().motion` under the core lock, releases it, then swaps them into the table.
  - `pub fn set_windows(app: &AppHandle, windows: Vec<(WindowHandle, AppKey)>)` — swaps the window list.
  - `pub fn answer(app: &AppHandle, query: MinRectQuery) -> Option<(i32, i32, i32, i32)>` — locks the table only, copies nothing else, calls `answer_from`.

- [ ] **Step 1: Write the failing tests** (`cargo test -p berth`, Windows): `a_listed_window_gets_its_app_s_icon` (a table with one target holding `c`'s icon and the window `0x10` → `c`; the query on that monitor gives the icon); `an_unlisted_window_gets_nothing`; `no_motion_answers_nothing` (`Motion::None`); `an_empty_table_answers_nothing` (the state before the first refresh).
- [ ] **Step 2: Run** `tools/win/berth-win cargo test -p berth min_rect` — FAIL.
- [ ] **Step 3: Implement.** The table's mutex is never held across a Win32 call or the core lock (module docs say so, as `dock/running.rs:13-17` does).
- [ ] **Step 4: Run** — PASS; clippy clean.
- [ ] **Step 5: Commit** `feat: keep the dock targets where the shell hook can read them`.

### Task 5: Wire the answer

**Files:**
- Modify: `apps/berth/src-tauri/src/app.rs:190` (`app.manage(MinRectState::default())` before the spawn; second closure `move |query| dock::min_rect::answer(&min_handle, query)`)
- Modify: `apps/berth/src-tauri/src/dock.rs:95-113` (`sync_docks` ends with `min_rect::refresh(app)`)
- Modify: `apps/berth/src-tauri/src/dock/glass.rs:196-221` (`report_plates` calls `min_rect::refresh(app)` after its core block, whether or not the layouts changed: a plate move alone changes the icons)
- Modify: `apps/berth/src-tauri/src/dock/running.rs:256-300` (`read_running`: after `groups`, `min_rect::set_windows(app, pairs)` with every `(window, key)` of the groups, outside the `RunningState` and core locks)
- Modify: `apps/berth/src-tauri/src/app.rs` (`sync_and_publish_later` already reaches `sync_docks`; `set_motion` goes through it, so the motion copy follows — check, no code if so)

**Interfaces:**
- Consumes: Tasks 3 and 4.

- [ ] **Step 1: Write the failing test** in `dock/running/tests.rs`: `pairs_list_every_window_of_every_group` — the pure helper `fn window_keys(groups: &[Group]) -> Vec<(WindowHandle, AppKey)>` (new, in `running.rs`) gives each window with its group's key, in order.
- [ ] **Step 2: Run** `tools/win/berth-win cargo test -p berth running` — FAIL.
- [ ] **Step 3: Implement** the helper and the four call sites. Check the lock order by reading each site: no `min_rect` call inside a `shared.lock()` block or a `state.running()` block.
- [ ] **Step 4: Full gate** (`tools/check.sh`) — PASS.
- [ ] **Step 5: Commit** `feat: send minimized windows to their dock icon`.

### Task 6: Minimize bench and ADR (controller, bench)

**Files:**
- Modify: `docs/recette/motion-lot-b.md` (« Réduire vers le dock »)
- Create: `docs/adr/NNNN-minimize-target-rectangle.md` — the next free number (0018 when this plan was written; lots A, C, D and E may take one first: `ls docs/adr`)
- Modify: `docs/adr/0007-dock-window.md` (one amendment line pointing to the new ADR)
- Modify: `apps/berth/src-tauri/src/dock/min_rect.rs` (`ANSWER_MIN_RECT`)

- [ ] **Step 0: Flip `ANSWER_MIN_RECT`**, only after Task 1's GO: set `pub const ANSWER_MIN_RECT: bool = true;` in `apps/berth/src-tauri/src/dock/min_rect.rs` (it ships `false`: `app.rs` then spawns `EventListener` with no min-rect source, and berth-shell answers `HSHELL_GETMINRECT` with `LRESULT(0)` without reading lParam; `true` passes `Some(answer)`, and the pointer is read), update its rustdoc to name the spike's record, run `tools/win/berth-win cargo test -p berth min_rect` and clippy, and rebuild the debug build for Step 1. Commit `feat: answer the minimize query now the bench verified it`. On NO-GO it stays `false` and this task stops.
- [ ] **Step 1: Bench** on a debug build (owner warned, same preconditions as Task 1): Notepad, Chrome and Explorer minimized by title bar, Win+↓ and the dock click (`Click::Minimize`, `dock/running/actions.rs:109`), restored by the dock icon; with the dock hidden (« Masquer le dock » › Toujours); a dialog without a taskbar button (Notepad's « Enregistrer sous » is owned: not listed); the portrait screen with `dockScreens` = primary only, then all; « Animations » on Complètes, Réduites, Aucune. Note where each animation goes, as the owner says it.
- [ ] **Step 2: ADR**: context (spec lot B point 1, Explorer still running, the spike), decision (answer on the listener's shell hook window, `SHELLHOOKINFO` conditions and return value from Task 1, `ANSWER_MIN_RECT` flipped on after the GO (Step 0), the target rules of Task 2, the table and its lock rule), consequences (magnified icons are not followed; a window opened less than 150 ms before its minimize may not be listed yet, `ShellEvent::WindowsChanged` debounce, `events.rs:82-85`; the listener thread answers after the event it is handling), the bench results.
- [ ] **Step 3: Commit** `docs: record how minimized windows find their dock icon`.

### Task 7: Pure glide (berth-core)

**Files:**
- Create: `crates/berth-core/src/placement/glide.rs` (+ tests inline)
- Modify: `crates/berth-core/src/placement/mod.rs` (`mod glide;`, `pub use glide::{glides, Glide};`, the module list in the `//!`), `crates/berth-core/README.md`

**Interfaces:**
- Consumes (lot A): `berth_core::motion::{EASE_POP, DUR_PLACE_MS, MotionLevel}` — `EASE_POP` is `CubicBezier` `(.34, 1.3, .64, 1)`, `EASE_POP.ease(x: f64) -> f64` maps progress 0..1 (x clamped); `DUR_PLACE_MS: u32 = 240` (`--dur-place`); `MotionLevel::{Full, Reduced, None}`. Lot A's `lerp_rect` rounds each field and may be used for `at`, with the w/h ≥ 1 floor applied after.
- Produces:
  - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub struct Glide { from: Rect, to: Rect }` with `pub fn new(from: Rect, to: Rect) -> Glide`, `pub fn at(&self, elapsed_ms: f64) -> Rect` (each of x, y, w, h: `from + ((to - from) as f64 * EASE_POP.ease(elapsed / f64::from(DUR_PLACE_MS))).round()`; `from` for a negative time; exactly `to` from `DUR_PLACE_MS` on and for a non-finite time; w and h at least 1) and `pub fn done(&self, elapsed_ms: f64) -> bool` (`elapsed_ms >= f64::from(DUR_PLACE_MS)`, or not finite).
  - `pub fn glides(level: MotionLevel, restore_first: bool, from: Rect, to: Rect) -> bool` — `level == Full && !restore_first && from != to`.

- [ ] **Step 1: Write the failing tests**, with `from = Rect { x: 100, y: 100, w: 800, h: 600 }`, `to = Rect { x: 12, y: 52, w: 1908, h: 2011 }`:
  - `a_glide_starts_on_the_window_and_ends_on_its_place`: `at(0.0) == from`, `at(-5.0) == from`, `at(240.0) == to`, `at(1000.0) == to`, `at(f64::NAN) == to`; `done(239.9)` false, `done(240.0)` and `done(f64::NAN)` true.
  - `a_glide_follows_ease_pop`: `at(120.0).x == 100 + ((12 - 100) as f64 * EASE_POP.ease(0.5)).round() as i32` (≈ 0.991 of the way), same for w.
  - `the_overshoot_stays_within_four_percent`: for every whole ms 0..=240, each edge stays within the span from `from` to `to` widened by 4 % of the travel (ease-pop peaks near 1.03).
  - `the_size_never_reaches_zero`: from `w: 800, h: 600` to `w: 10, h: 10`, every `at(t)` has `w >= 1 && h >= 1`.
  - `only_full_motion_glides`: `Full` → true; `Reduced`, `None` → false; `restore_first` → false; `from == to` → false.
- [ ] **Step 2: Run** `cargo test -p berth-core glide` — FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test -p berth-core`, clippy, fmt — PASS.
- [ ] **Step 5: Commit** `feat: interpolate a placed window's rectangle`.

### Task 8: Run the glide on placements

**Files:**
- Create: `apps/berth/src-tauri/src/placement/glide.rs` (+ tests inline)
- Modify: `apps/berth/src-tauri/src/placement.rs` (`mod glide;`; `place_in` `:65-107`: read `core.settings().motion` with the gap and strips at `:94-97`; after the lock, `let level = berth_core::motion::motion_level(motion, berth_shell::animations_enabled());` (or lot A's app helper `crate::motion::level(app)` read before taking the core lock); `from` = `geometry.window` as a `Rect`; when `glides(level, planned.restore_first, from, planned.outer)`, `glide::start(app, window, from, planned.outer)`, else `berth_shell::move_window` as today; `start` `:117` manages `Glides::default()`; module docs: the glide is the only path that moves a window over time)

**Interfaces:**
- Consumes: Task 7; `berth_shell::{move_window, wait_for_frame, primary_button_down, WindowHandle}`.
- Produces:
  - `#[derive(Default)] pub(super) struct Glides(Mutex<Vec<(WindowHandle, Arc<AtomicBool>)>>)` with `fn begin(&self, window: WindowHandle) -> Arc<AtomicBool>` (sets a running flag of the same window to false, records and returns a new one) and `fn end(&self, window: WindowHandle, flag: &Arc<AtomicBool>)` (removes that entry only if it is still `flag`).
  - `pub(super) fn start(app: &AppHandle, window: WindowHandle, from: Rect, to: Rect)` — spawns a `place-glide` thread and returns at once. The thread: each step waits for a DWM frame (`wait_for_frame`, else sleeps 16 ms), stops without a last move when its flag is false or `primary_button_down()` (the user took the window), else moves to `Glide::at(elapsed)` with `move_window(window, …, false)`; after the step where `done(elapsed)`, the window stands exactly on `to`; then `end`, and one log line `placement: glide of {:#x}: {frames} frames in {ms} ms` (the bench gate reads it). If the thread cannot start, `move_window(window, to, false)` at once.

- [ ] **Step 1: Write the failing tests**: `a_new_glide_stops_the_old_one_of_the_same_window` (`begin(w)` twice: the first flag is false, the second true); `glides_of_two_windows_run_side_by_side` (`begin(a)`, `begin(b)`: both true); `an_ended_glide_leaves_a_newer_one_alone` (`end(w, &old)` after a second `begin(w)` keeps the new entry).
- [ ] **Step 2: Run** `tools/win/berth-win cargo test -p berth glide` — FAIL.
- [ ] **Step 3: Implement** `glide.rs` and the `place_in` wiring. The core lock is still released before any Win32 call (`placement.rs:12-15`).
- [ ] **Step 4: Full gate** (`tools/check.sh`) — PASS.
- [ ] **Step 5: Commit** `feat: glide placed windows to their place under full motion`.

### Task 9: Glide bench gate, keep or drop (controller, bench)

**Files:**
- Modify: `docs/recette/motion-lot-b.md` (« Pose des fenêtres »), `docs/adr/0011-window-placement.md` (new section « Placed windows glide (motion lot B) » under « Decision », and its bench lines under « Consequences »)

- [ ] **Step 1: Bench** on a debug build, « Animations » on Complètes, Windows' animations on (owner warned): Chrome, Explorer and VS Code, each placed by Ctrl Alt ← → ↑ and U, by Win+← (bench mode for injected keys, `docs/recette/README.md` « Touches injectées »), by a drop on an edge zone and on a Ctrl zone, at 125 % and on the portrait screen at 150 %; once from maximized (restored and waited: it glides from the restored rectangle). Read each `placement: glide …` line (frames, ms). Ask the owner, per application: fluid, or jerky / content lagging behind the frame. Also:
  - **Across screens of mixed DPI**: Win+← from the left half of the 125 % primary to the portrait screen at 150 %, and back with Win+→; a Ctrl Alt chord on a window lying across both screens. Watch for a jump or a size flicker when the window crosses the edge (`WM_DPICHANGED` mid-glide) and for the end rectangle being the planned one.
  - **Dock hidden on « Fenêtre qui le touche »** (Réglages › Dock): places that reach the bottom of the free zone (Ctrl Alt ← → ↑, a bottom quarter) and Win+↓ on the primary. `EASE_POP` overshoots by about 8 to 10 %, so the intermediate rectangles may cross a screen edge or brush the dock plate: note whether the dock hides and shows again during the glide.
  - A click elsewhere mid-glide (the window lands on its place at once, log « cut short by a click »), a grab of the gliding window's title bar (it stops where it is, log « stopped »), and Win+↑ mid-glide (log « dropped »).
  - If either of the first two cases misbehaves, the fallback before DROP is to clamp the intermediate rectangles to the target screen's work area, or not to glide a move that changes screens (it jumps); note which one the owner prefers.
- [ ] **Step 2: Decide.** KEEP when the owner finds it fluid on all three applications and the log shows at least 12 frames within 200 to 300 ms each time. Otherwise DROP, without touching `berth_core::motion::RectTween` (lot C's tile glide builds on it, ruling B-F2): `git revert` the glide commits newest first — the final fix wave's `fix: end glides on their place on a click, drop those of lost windows`, `feat: tell whether the user holds a window` (its `held` helpers have no other caller) and `fix: plan a placement mid-glide from the window's place`, then Task 8's `22e91af` (look the hashes up with `git log --oneline -- apps/berth/src-tauri/src/placement crates/berth-shell/src/held.rs` if the branch was rebased). Task 7's commit is not reverted: remove by hand only `crates/berth-core/src/placement/glide.rs`, its `mod glide;` and `pub use glide::{glides, Glide};` lines and the `glide` clause of the module docs in `crates/berth-core/src/placement/mod.rs`, and the `glide` sentence of the placement paragraph in `crates/berth-core/README.md`; keep `crates/berth-core/src/motion/rect_tween.rs`, its `pub mod rect_tween;` / `pub use rect_tween::RectTween;` in `motion/mod.rs` and the README's `RectTween` mention. Commit that removal as `revert: drop the placed-window glide`. The placement stays direct, as today.
- [ ] **Step 3: ADR 0011**: the section says what was built (240 ms ease-pop, ~15 frames, `SWP_ASYNCWINDOWPOS`, full only; a new placement replaces it and plans from its place; on a click every glide lands on its place at once but that of the window the user holds, which stops; dropped when the window closes, minimizes or maximizes), the bench numbers and the owner's words, and KEEP or DROP with the reason. On DROP it also says the code was reverted and names the reverted commits.
- [ ] **Step 4: Full gate**, then commit `docs: record the placed-window glide bench`.

---

## Self-review

- **Spec coverage.** Lot B point 1 (icon rect, hidden dock → bottom edge at the dock's centre, no icon → nothing, `none` → nothing): Tasks 2–5, tested in Task 2. Point 2 (measure first, stop if not, no ghost): Task 1 and the stop rule. Point 3 (240 ms ease-pop, ~15 frames, `SWP_ASYNCWINDOWPOS`, full only, keep only if fluid on Chrome, Explorer, VS Code, ADR 0011): Tasks 7–9. Point 4 (out of scope: lifted window, launch animation): nothing built. Motion table row « Réduction et restauration » (`full` and `reduced` give the rectangle, `none` nothing): Task 2's `no_motion_gives_nothing_and_reduced_still_gives_the_icon`. « À éviter »: no `SetWindowRgn`; the click still acts at once (the glide never delays the placement decision, and the drop returns at once); no movement under `reduced`/`none` (Task 7 `only_full_motion_glides`).
- **Choices the spec leaves open, made here** (to confirm with the owner when Task 6 reports): a window on a screen without a dock goes to the primary's dock; the hidden target is an icon-sized square standing on the bottom edge; icon rectangles are those at rest (magnification ignored).
- **Dependencies.** Task 7 consumes lot A's `berth_core::motion::{EASE_POP, DUR_PLACE_MS, MotionLevel, motion_level}` (names reconciled with the lot A plan's « Interfaces reused by lots B–E »); the glide may run on lot A's `crate::frames::animate` loop instead of its own thread if that keeps it DWM-paced.
- **No placeholders.** Every step names its file, function, test and values; the two values only the bench can give (flags, return value) are produced by Task 1 and consumed by Task 3 by name.
- **Type consistency.** `MinRectQuery.monitor` and the answer are `(x, y, w, h)` tuples like the rest of berth-shell (`window_place.rs:27-40`); berth-core takes `Rect`; the app converts in `answer_from`.
