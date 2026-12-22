# Settings window as a real window — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: superpowers:executing-plans (native execution, chosen here: three small tasks that share interfaces).

**Goal:** the settings window resizes, maximizes and obeys Berth's window placement like another program's window.

**Architecture:** Tauri already resizes a frameless `resizable` window (edge overlay) and maximizes it to the work area. Berth's placement gets one named exception to "never our own windows". The settings window's own Tauri events feed the dock what the WinEvent hooks, which skip this process, cannot see.

**Tech Stack:** Tauri 2.13, windows-rs, React 19, Vitest.

**Spec:** `docs/superpowers/specs/2026-12-22-settings-window-design.md`

## Global Constraints

- Minimum 900 × 560 logical, less on a small work area (same 48 px margin as the opening size). Left column stays 480 px.
- Only the settings window changes; every other Berth window stays unplaceable.
- No settings schema change. `unsafe` only in `berth-shell`. UI strings in French, code in English.
- Checks: `cargo xwin` clippy for `berth`, `berth-shell` tests run from WSL with a filter; CI Windows; then the owner on the release.

## Review Focus

- Work area smaller than the minimum: the minimum never exceeds the opening size (test in Task 1).
- Berth's tiles, menus and panels must stay unplaceable when the settings window is named (test in Task 1).
- Settings maximized then restored, or left for another window: the dock hides, then comes back (`own_moved`, Task 2; owner check).
- Pages at the minimum width: nothing overflows sideways (render at 900 × 560, Task 3).
- The button's name follows a maximize made elsewhere (double click, Win+↑): test in Task 3.

### Task 1: placeable by name, resizable, maximizable

**Files:** `crates/berth-shell/src/window_place.rs` (+ `tests.rs`, `examples/probe/place.rs`), `crates/berth-shell/src/move_size.rs`, `apps/berth/src-tauri/src/windows/settings.rs`, `windows.rs`, `placement.rs`, `placement/drag.rs`, `placement/win_hook.rs`

**Produces:** `berth_shell::placeable(window: WindowHandle, own: Option<WindowHandle>) -> bool`; `crate::windows::placeable(window: WindowHandle) -> bool` (names the settings window); `settings_min_size(work_width: f64, work_height: f64) -> (f64, f64)`.

- [ ] Tests: `our_own_window_is_placeable_only_when_named` (a framed test window: `None` → false, itself → true, another handle → false); `the_minimum_is_900_by_560_on_a_large_screen`; `the_minimum_never_exceeds_the_opening_size` (work 800 × 500 → both 752 × 452).
- [ ] Implement; every app call goes through `windows::placeable`. The move/size start and end hook stops skipping this process, the location hook keeps skipping it.
- [ ] Builder: `.resizable(true)`, `.maximizable(true)`, `.min_inner_size(..)`.
- [ ] Run the `window_place::` and `move_size::` tests, clippy for both crates. Commit.

### Task 2: the dock follows a maximized settings window

**Files:** `placement/front.rs`, `placement.rs`, `bar/observe.rs`, `front.rs`, `windows/settings.rs`

**Produces:** `placement::own_moved(app: &AppHandle, window: WindowHandle)`: `moved` for a Berth window, called from its Tauri event on the main thread; it posts through the async runtime, since a post from the main thread runs at once, inside the event.

- [ ] `maximized_in_front` counts the settings window.
- [ ] `front::own`, settings branch: `placement::front_changed` then `bar::observe_foreground`.
- [ ] Settings window `Moved` and `Resized` call `own_moved`.
- [ ] Clippy, `berth` unit tests build and run with the `placement::`, `windows::` filters. Commit.

### Task 3: title bar, maximized look, docs

**Files:** `views/settings/useMaximized.ts` (new), `TitleBar.tsx`, `SettingsWindow.tsx`, `settings.css`, `SettingsWindow.test.tsx`, `capabilities/settings.json`, `tools/render/settings.cjs`, ADR 0011, `apps/berth/README.md`, `AGENTS.md` if needed

**Produces:** `useMaximized(): boolean`.

- [ ] Tests: the button « Agrandir les réglages » calls `toggleMaximize`; once the window reports maximized after a resize event, it is named « Restaurer les réglages » and the card carries `data-maximized="on"`.
- [ ] Grant `core:window:allow-toggle-maximize`, `allow-internal-toggle-maximize`, `allow-is-maximized`.
- [ ] CSS: maximized, no radius and no border. The search shrinks with the window.
- [ ] Render every page at 900 × 560 and look; add a minimum-size shot to the render tool.
- [ ] Docs, full Linux checks. Commit.
