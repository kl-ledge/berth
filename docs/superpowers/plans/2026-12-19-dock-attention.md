# Dock attention badge and pending UAC prompt — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The dock lists a pending UAC prompt (click opens it) and marks with a beating accent badge every app whose window asks for attention, coming back when hidden to show it.

**Architecture:** `berth-shell` recognises the UAC « interim » window by its class and relays `HSHELL_FLASH` as `ShellEvent::Attention`. The app keeps the pending windows in a pure `berth_core::dock::Attention` set inside its `Running` record, and gives the core per-app `attention` and `prompt` flags with the running apps. The core publishes them in `DockItemView::App`, refuses pin and move for the prompt, and shows a hidden dock while an attention is pending (only the prompt through fullscreen). The dock view draws the badge.

**Tech Stack:** Rust (windows-rs 0.6x, Tauri 2), React 19 + Vitest, CSS.

**Spec:** `docs/superpowers/specs/2026-12-19-dock-attention-design.md` (French). Mockup: `docs/mockups/berth-dock-attention.html`.

## Global Constraints

- Code, identifiers and doc comments in English; strings a person sees in French (root `AGENTS.md`).
- All `unsafe` and Win32 stay in `crates/berth-shell`, behind `#[cfg(windows)]`, public functions safe, `# Safety`/source comments as the crate does (`crates/berth-shell/AGENTS.md`).
- `berth-core` has no Windows and no Tauri; its tests run on Linux (`cargo test -p berth-core`).
- The UAC window class, exactly: `$$$Secure UAP Dummy Window Class For Interim Dialog`.
- The prompt's executable, built not read: `%SystemRoot%\System32\consent.exe`.
- `HSHELL_FLASH` = `HSHELL_REDRAW (6) | HSHELL_HIGHBIT (0x8000)` = `0x8006`; lParam is the window. A plain `HSHELL_REDRAW` (no high bit) ends nothing.
- Attention ends only when the window comes to the foreground or is destroyed (`IsWindow` false); leaving the list (cloaked, hidden, other virtual desktop) does not end it.
- A flash is attached to `GetAncestor(window, GA_ROOTOWNER)`; a flash for the foreground window or for a window of Berth's process is ignored.
- Visibility: any pending attention shows a dock hidden by the « Masquer le dock » mode; only a pending prompt shows a dock hidden for fullscreen.
- Badge: 10 px disc, top-right of the icon offset 4 px outward, `var(--at-coral)` (the accent), 2 px ring `var(--at-card)`; scale 1 → 1.35 → 1 over 1.1 s, `ease-in-out`, infinite, only under `[data-motion="full"]`; still otherwise.
- Screen-reader state text: « demande votre attention ».
- The prompt entry: never launched, minimized, pinned, moved, closed, nor given « Nouvelle fenêtre »; its menu is its header and its windows only.
- Name of the prompt entry: its window title; icon: Windows' stock shield (`SHGetStockIconInfo(SIID_SHIELD)`), not `consent.exe`'s.
- Windows checks run on the owner's machine: `tools/win/berth-win cargo test -p <crate>` and `tools/win/berth-win cargo clippy -p <crate> --all-targets -- -D warnings`. Anything that drives the real desktop (probe, bench) is run by the owner, never unattended: ask them.

## Review Focus

1. An app that flashes again and again (Teams, Discord: `FLASHW_TIMER`) → one badge, gone at the first time it comes in front, not re-added by its own title change. Test: Task 4 `flashing_twice_keeps_one_entry_and_front_clears_it`.
2. A flash for the window already in front, or for Berth's own window → no badge. Tests: Task 4 `a_flash_for_the_window_in_front_is_ignored`; Task 3 filter on the own process (bench).
3. A flashing window closed before being seen → badge and forced reveal go away with the next list. Tests: Task 4 `a_destroyed_window_is_forgotten`; Task 5 `attention_ending_hides_the_dock_again`.
4. A pinned app that flashes → the pinned slot gets the badge (not a second slot). Test: Task 5 `a_pinned_app_carries_the_attention_of_its_running_entry`.
5. A flash during fullscreen video → dock stays hidden, the badge is there once fullscreen ends; a UAC prompt during fullscreen → dock shows. Test: Task 5 `fullscreen_shows_the_dock_only_for_the_prompt`.

---

### Task 1: Recognise the pending UAC prompt and list it; measure the click (gate)

**Files:**
- Create: `crates/berth-shell/src/elevation_prompt.rs`
- Modify: `crates/berth-shell/src/task_windows.rs` (`identify`, `collect`/`task_windows_with`), `crates/berth-shell/src/task_windows/tests.rs`, `crates/berth-shell/src/lib.rs` (module + exports)
- Create: `crates/berth-shell/examples/probe/prompt.rs`; Modify: `crates/berth-shell/examples/probe/main.rs` (flag `--prompt`, doc line)

**Interfaces:**
- Produces: `pub fn is_elevation_prompt(window: WindowHandle) -> bool`; `pub fn consent_path() -> String` (`<GetSystemDirectoryW>\consent.exe`); `pub(crate) fn is_elevation_prompt_class(class: &str) -> bool`. `task_windows()` now returns the prompt as `TaskWindow { app: AppIdentity::Exe(consent_path()), .. }` even when its process cannot be opened.

- [ ] **Step 1: Write the failing tests** in `task_windows/tests.rs` and `elevation_prompt.rs`:

```rust
#[test]
fn the_interim_class_is_the_prompt_and_nothing_else() {
    assert!(is_elevation_prompt_class("$$$Secure UAP Dummy Window Class For Interim Dialog"));
    assert!(!is_elevation_prompt_class("$$$Secure UAP Dummy Window Class"));
    assert!(!is_elevation_prompt_class("Notepad"));
}

#[test]
fn an_unreadable_prompt_is_listed_as_consent() {
    let window = WindowHandle(42);
    assert_eq!(
        identify(window, 7, None, None, true),
        Some(TaskWindow { window, pid: 7, app: AppIdentity::Exe(consent_path()) })
    );
    assert_eq!(identify(window, 7, None, None, false), None);
}
```

`consent_path()` ends with `\System32\consent.exe` (case-insensitive): assert it in a third test.

- [ ] **Step 2: Run on Windows and see them fail** — `tools/win/berth-win cargo test -p berth-shell task_windows` → compile errors (`is_elevation_prompt_class`, 5-argument `identify`).

- [ ] **Step 3: Implement.** `identify(window, pid, path, aumid, prompt: bool)`: when `path` is `None` and `prompt`, return the consent identity; every other case unchanged. `collect` reads the class with `crate::fullscreen::class_name` only for windows that pass `shows_in_taskbar`, and passes `prompt` through `shown()` (keep `listed_handles` unchanged). `is_elevation_prompt(window)` = class test on `class_name(window.hwnd())`. Export both public functions from `lib.rs`. Update the task-windows doc comment (the prompt is the one unreadable window kept).

- [ ] **Step 4: Run the tests and clippy on Windows** — both commands of Global Constraints for `berth-shell` → PASS, no warning.

- [ ] **Step 5: Add `probe --prompt`.** Waits up to 60 s for `task_windows()` to hold a window with `is_elevation_prompt`, prints its handle, title and identity, waits 5 s (the owner keeps the terminal in front), calls `berth_shell::activate(window)`, prints the returned bool, then 2 s later prints whether the window still exists. Document the flag at the top of `main.rs`.

- [ ] **Step 6: Bench gate — ask the owner to run it.** Recipe (spec, « Reproduire l'invite en attente »): in one terminal `tools/win/berth-win cargo run -p berth-shell --example probe -- --prompt`; in a PowerShell, request elevation through `ShellExecuteEx` verb `runas`, file `cmd.exe`, parameters `/c exit`, `hwnd` = a visible window of another app that is not in front. Expected: the probe lists the prompt as `consent.exe`, `activate` prints `true` and the secure-desktop prompt opens; the owner answers Non. If `activate` is refused, try `SwitchToThisWindow(hwnd, TRUE)` in the probe; if both fail, **stop and report to the owner** (spec: no third route). Write the result (date, which call worked) into the spec's « Risques et mesures au banc ».

- [ ] **Step 7: Commit**

```bash
git add crates/berth-shell docs/superpowers/specs/2026-12-19-dock-attention-design.md
git commit -m "feat(shell): list the pending UAC prompt as consent.exe"
```

### Task 2: Name and shield icon for the prompt

**Files:**
- Modify: `crates/berth-shell/src/app_info.rs`, `crates/berth-shell/src/image.rs` (or `elevation_prompt.rs`) for the stock icon

**Interfaces:**
- Consumes: `is_elevation_prompt` (Task 1).
- Produces: `app_info(prompt_window)` returns `Some(AppInfo { pid, name: <window title>, icon_png: <shield PNG> })`; `pub fn shield_icon_png() -> Option<Vec<u8>>` (large stock icon, through the existing `icon_png(HICON)`, the icon destroyed after).

- [ ] **Step 1: Write the failing test** (Windows) in `app_info.rs`'s tests: `shield_icon_png()` returns `Some` bytes that start with the PNG signature `[0x89, b'P', b'N', b'G']`.
- [ ] **Step 2: Run it** — `tools/win/berth-win cargo test -p berth-shell shield` → FAIL (not defined).
- [ ] **Step 3: Implement** `shield_icon_png` with `SHGetStockIconInfo(SIID_SHIELD, SHGSI_ICON | SHGSI_LARGEICON, ..)` (source link in a comment), and in `app_info`, before `image_path(pid)?`: when `is_elevation_prompt(window)`, return the title (`window_title`, falling back to « Contrôle de compte d'utilisateur ») and the shield.
- [ ] **Step 4: Run tests and clippy for `berth-shell`** → PASS.
- [ ] **Step 5: Commit** — `git commit -m "feat(shell): name the UAC prompt by its title, with the shield icon"`

### Task 3: Relay `HSHELL_FLASH` as `ShellEvent::Attention`

**Files:**
- Modify: `crates/berth-shell/src/events.rs` (variant), `crates/berth-shell/src/events/win_events.rs` (`on_shell_hook`), `apps/berth/src-tauri/src/app/events.rs` (no-op arm until Task 6)

**Interfaces:**
- Produces: `ShellEvent::Attention { window: WindowHandle }` — the root owner of the flashing window, never a window of this process; doc: « A window asks for attention (the taskbar would flash its button) ». `fn is_flash(code: usize) -> bool` in `win_events.rs`.

- [ ] **Step 1: Write the failing test** in `win_events.rs`:

```rust
#[test]
fn only_redraw_with_the_high_bit_is_a_flash() {
    assert!(is_flash(0x8006));
    assert!(!is_flash(6));
    assert!(!is_flash(0x8004)); // HSHELL_RUDEAPPACTIVATED
    assert!(!is_flash(53));
}
```

- [ ] **Step 2: Run it on Windows** → FAIL (not defined).
- [ ] **Step 3: Implement.** In `on_shell_hook`, before the fullscreen filter: when `is_flash(code)` and `subject != 0`, take `GetAncestor(HWND(subject), GA_ROOTOWNER)` (the window itself when that fails), drop it when `crate::focus::is_own_window` says so, and `emit(ShellEvent::Attention { window })`. In the app's `on_event`, add `ShellEvent::Attention { .. } => {}` with a comment pointing to the dock (Task 6 fills it).
- [ ] **Step 4: Tests and clippy for `berth-shell` and `berth`** on Windows → PASS.
- [ ] **Step 5: Bench — ask the owner:** run `probe` (default mode prints every event for 20 s) and, meanwhile, from a PowerShell whose window is not in front, call `FlashWindowEx` on a Notepad window (`FLASHW_ALL | FLASHW_TIMERNOFG`). Expected: `Attention { window: <notepad> }` lines; a flash from a dialog of Notepad (Ctrl+O) names the Notepad main window. Note the result in the spec's bench section (including whether the UAC prompt sends a flash).
- [ ] **Step 6: Commit** — `git commit -m "feat(shell): report windows that ask for attention"`

### Task 4: The attention set (core, pure)

**Files:**
- Create: `crates/berth-core/src/dock/attention.rs`; Modify: `crates/berth-core/src/dock/mod.rs` (module + `pub use attention::Attention`)

**Interfaces:**
- Produces:

```rust
/// The windows asking for attention, raw handles of root windows, oldest first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Attention { windows: Vec<isize> }
impl Attention {
    /// Records a flash of `window`; ignored when it is `front`. Returns whether the set changed.
    pub fn flash(&mut self, window: isize, front: Option<isize>) -> bool;
    /// Forgets `front`, now in front. Returns whether the set changed.
    pub fn seen(&mut self, front: Option<isize>) -> bool;
    /// Keeps only the windows `alive` says still exist. Returns whether the set changed.
    pub fn retain_alive(&mut self, alive: impl Fn(isize) -> bool) -> bool;
    /// Whether one of `windows` asks for attention.
    pub fn any_of(&self, windows: &[isize]) -> bool;
}
```

- [ ] **Step 1: Write the failing tests** (inline `mod tests`):

```rust
#[test]
fn flashing_twice_keeps_one_entry_and_front_clears_it() {
    let mut a = Attention::default();
    assert!(a.flash(7, Some(1)));
    assert!(!a.flash(7, Some(1)));
    assert!(a.any_of(&[3, 7]));
    assert!(!a.seen(Some(1)));
    assert!(a.seen(Some(7)));
    assert!(!a.any_of(&[7]));
}

#[test]
fn a_flash_for_the_window_in_front_is_ignored() {
    let mut a = Attention::default();
    assert!(!a.flash(7, Some(7)));
    assert!(!a.any_of(&[7]));
}

#[test]
fn a_destroyed_window_is_forgotten() {
    let mut a = Attention::default();
    a.flash(7, None);
    a.flash(8, None);
    assert!(a.retain_alive(|w| w == 8));
    assert!(!a.any_of(&[7]) && a.any_of(&[8]));
    assert!(!a.retain_alive(|w| w == 8));
}
```

- [ ] **Step 2: Run** `cargo test -p berth-core attention` → FAIL (module missing).
- [ ] **Step 3: Implement** the four methods.
- [ ] **Step 4: Run** `cargo test -p berth-core` and `cargo clippy -p berth-core --all-targets -- -D warnings` → PASS.
- [ ] **Step 5: Commit** — `git commit -m "feat(core): keep the windows that ask for attention"`

### Task 5: Attention and prompt in the dock view and its visibility (core + snapshot types)

**Files:**
- Modify: `crates/berth-core/src/dock/view.rs` (`RunningApp`, `DockItemView::App`, `dock_view`), `crates/berth-core/src/core/dock.rs` (`dock_pin`, `dock_move`), `crates/berth-core/src/core/mod.rs` (`Refusal::ElevationPrompt`), `crates/berth-core/src/core/dock_layout.rs` (`dock_placement`)
- Modify tests: `crates/berth-core/src/core/dock_tests.rs` (`open()` gains the two fields), `crates/berth-core/src/core/dock_visibility_tests.rs`, `crates/berth-core/src/dock/view.rs` tests, `crates/berth-core/tests/snapshot_fixture.rs` (+ blessed `tests/fixtures/snapshot.json`)
- Modify: `apps/berth/src-tauri/src/dock/running.rs` (`Running::apps` sets `attention: false, prompt: false` until Task 6, so the app crate keeps compiling)
- Modify: `packages/widgets/src/snapshot.ts` (`DockItemView` app variant), and every TS fixture building an app slot (`apps/berth/src/views/menu/separator.test.ts`, `apps/berth/src/views/dock/reorder.test.ts`, `apps/berth/src/views/dock/testing.tsx`, others `tsc` names)

**Interfaces:**
- Consumes: nothing from Tasks 1–4.
- Produces: `RunningApp { .., attention: bool, prompt: bool }`; `DockItemView::App { .., attention: bool, prompt: bool }` serialised `attention`, `prompt`; TS `attention: boolean; prompt: boolean` with doc comments (« Whether a window of the app asks for attention », « Whether this is the pending UAC prompt, not an app »); `Refusal::ElevationPrompt` (`#[error("the elevation prompt is not an app")]`).

- [ ] **Step 1: Write the failing tests.**
  - `dock_tests.rs`: `a_pinned_app_carries_the_attention_of_its_running_entry` — pin `a`, `set_running(vec![RunningApp { attention: true, ..open("a") }])`, the one `DockItemView::App` for `a` has `attention: true`; `the_prompt_cannot_be_pinned_or_moved` — running `RunningApp { prompt: true, attention: true, ..open("p") }`: `dock_pin(&key("p"), true)` and `dock_move(&key("p"), 0)` are `Err(Refusal::ElevationPrompt)`, and the dock still lists `p` unpinned.
  - `dock_visibility_tests.rs`: `attention_shows_a_dock_hidden_by_a_maximized_window` — `maximized(&mut c, Some("primary"))`, then running app with `attention: true` → `dock_layouts()[0].visible`; `attention_ending_hides_the_dock_again` — same, then `set_running` with `attention: false` → not visible; `fullscreen_shows_the_dock_only_for_the_prompt` — fullscreen on primary (`Observation { covers: Some(primary), .. }`), an app with `attention` → hidden; a prompt (`prompt: true, attention: true`) → visible; with `set_dock_screens(DockScreens::All)` on `bench_all()` the other screen's dock is visible in both cases.
- [ ] **Step 2: Run** `cargo test -p berth-core` → compile errors (fields, variant).
- [ ] **Step 3: Implement.** `dock_view` copies `attention`/`prompt` from the running entry (pinned slot: from its running entry, else `false`). `dock_pin(.., true)` and `dock_move` return `Err(Refusal::ElevationPrompt)` when the running entry of `key` has `prompt`. `dock_placement.visible` becomes:

```rust
let attention = self.running.iter().any(|r| r.attention);
let prompt = self.running.iter().any(|r| r.prompt);
visible: !((self.dock_hidden_for_fullscreen(&m.id) && !prompt)
    || (self.hidden_by_mode(&m.id) && !revealed && !attention)),
```

  `dock_reveal` is unchanged: attention is not a pointer reveal, so the dock follows the usual rule as soon as it ends (it hides again unless the pointer revealed it from the bottom edge; the spec's « si le pointeur n'est pas dessus » is read this way).
- [ ] **Step 4: Bless and align TS.** `BERTH_BLESS=1 cargo test -p berth-core --test snapshot_fixture`, check the diff adds only `"attention": false, "prompt": false` to app slots; add the two fields to `packages/widgets/src/snapshot.ts` and to the TS fixtures.
- [ ] **Step 5: Run** `cargo test -p berth-core`, `cargo clippy -p berth-core --all-targets -- -D warnings`, `tools/win/berth-win cargo test -p berth`, `pnpm -r exec tsc --noEmit`, `pnpm -r test` → PASS.
- [ ] **Step 6: Commit** — `git commit -m "feat(core): attention and the UAC prompt in the dock and its visibility"`

### Task 6: Wire attention and the prompt in the app

**Files:**
- Modify: `apps/berth/src-tauri/src/dock/running.rs` (`Running`, `read_running`, `Running::apps`), `apps/berth/src-tauri/src/dock/running/actions.rs` (`click`, `close`), `apps/berth/src-tauri/src/app/events.rs` (the `Attention` arm), `apps/berth/src-tauri/src/dock/running/tests.rs`

**Interfaces:**
- Consumes: `ShellEvent::Attention` (Task 3), `berth_core::dock::Attention` (Task 4), `RunningApp.attention/prompt` (Task 5), `berth_shell::consent_path`, `app_info` for the prompt (Tasks 1–2).
- Produces: `pub(super) fn decide_prompt(windows: &[WindowHandle]) -> Option<Click>` in `actions.rs` (`Some(Click::Activate(top))`, `None` without a window); `pub fn attention(app: &AppHandle, window: WindowHandle)` in `dock::running` (records the flash against the current foreground window, then `refresh(app)`); `fn is_prompt_key(key: &AppKey) -> bool` (`*key == AppKey::exe(&berth_shell::consent_path())`).

- [ ] **Step 1: Write the failing tests** in `running/tests.rs`: `apps_flag_attention_and_the_prompt` — a `Running` with `attention.flash(w2, None)` and groups `[a: w1, b: w2, consent: w3]` gives `apps(..)` with `attention` false/true/true and `prompt` false/false/true (the prompt always asks for attention); `a_click_on_the_prompt_always_activates_its_top_window` — `decide_prompt(&[w3, w4]) == Some(Click::Activate(w3))` and `decide_prompt(&[]) == None`; `click` uses it for a prompt key whatever `front` and `new_instance`.
- [ ] **Step 2: Run** `tools/win/berth-win cargo test -p berth dock::running` → FAIL.
- [ ] **Step 3: Implement.** `Running` gains `attention: Attention`. In `read_running`, under the `Running` lock, before `apps`: `retain_alive(|w| berth_shell::is_window(WindowHandle(w)))` and `seen(front)` (foreign front only, as `running.front` is set). `apps` sets `prompt = is_prompt_key(&g.key)` and `attention = prompt || attention.any_of(<g.windows as isize>)`. For a prompt group, the icon is `info.icon_png` only (skip `target_icon_png`, which would give `consent.exe`'s). `click` on a prompt key activates the top window (`decide_prompt`), never launches or minimizes; `close` on a prompt key does nothing and logs `dock: close refused for the elevation prompt`. The `Attention` arm of `on_event` calls `dock::running::attention(app, window)`.
- [ ] **Step 4: Run** `tools/win/berth-win cargo test -p berth` and clippy for `berth` → PASS.
- [ ] **Step 5: Commit** — `git commit -m "feat(dock): track attention and the UAC prompt"`

### Task 7: The badge and the prompt's menu in the views

**Files:**
- Modify: `apps/berth/src/views/dock/DockItem.tsx`, `apps/berth/src/views/dock/DockWindow.tsx` (`states.attention` + hidden text), `apps/berth/src/views/dock/dock.css`, `apps/berth/src/views/dock/useDockDrag.ts` (no drag for `prompt`), `apps/berth/src/views/menu/DockMenu.tsx`
- Test: `apps/berth/src/views/dock/DockWindow.test.tsx`, `apps/berth/src/views/menu/DockMenu.test.tsx`, `apps/berth/src/views/dock/useDockDrag.test.ts`, a CSS assertion next to the dot's in `apps/berth/src/styles/accentWash.test.ts`

**Interfaces:**
- Consumes: TS `attention`, `prompt` (Task 5).
- Produces: `StateIds.attention: string`; badge element `<span className="badge" aria-hidden="true" />` inside the app button when `item.attention`.

- [ ] **Step 1: Write the failing tests.**
  - `DockWindow.test.tsx`: `an_app_asking_for_attention_wears_the_badge` — fixture app with `attention: true` has `.badge` and its `aria-describedby` includes the id whose text is « demande votre attention »; an app without it has no `.badge`.
  - `DockMenu.test.tsx`: `the_prompt_menu_lists_only_its_windows` — `app` with `prompt: true, running: true`: rows are the windows only; no « Nouvelle fenêtre », « Garder dans le dock », separator row, nor « Fermer ».
  - `useDockDrag.test.ts`: a drag started on a `prompt` slot does not start (no move intent).
  - `accentWash.test.ts`: `ruleBody(dock, ".dk .badge")` contains `background: var(--at-coral)`; the `@keyframes` use sits under `[data-motion="full"]` only.
- [ ] **Step 2: Run** `pnpm --filter @berth/app test` → FAIL.
- [ ] **Step 3: Implement** per Global Constraints (badge geometry, colour, ring, keyframes under `[data-motion="full"]`). `aria-describedby` lists the state id and, when `attention`, the attention id (space-separated). The badge lives inside the button so it follows the magnified size. Update `DockItem`'s doc comment (badge) and `DockMenu`'s (prompt rows).
- [ ] **Step 4: Run** `pnpm --filter @berth/app test`, `pnpm -r exec tsc --noEmit`, `pnpm exec eslint .`, `pnpm format:check` → PASS.
- [ ] **Step 5: Commit** — `git commit -m "feat(dock): beat a badge on apps that ask for attention"`

### Task 8: Docs and the bench run

**Files:**
- Create: `docs/adr/0019-dock-attention-and-uac-prompt.md`, `docs/recette/dock-attention.md`
- Modify: `docs/superpowers/specs/2026-12-06-berth-shell-design.md` (« Dock (validé) »: one bullet linking the spec and the mockup), `docs/superpowers/specs/2026-12-19-dock-attention-design.md` (État: built; bench results)

- [ ] **Step 1: Write ADR 0019** (English, the repo's ADR shape: Context, Decision, Consequences): the UAC interim window recognised by class and listed without a readable process; `HSHELL_FLASH` relayed with the root owner; the end rule (foreground or destroyed, not `HSHELL_REDRAW`); visibility rule; which activation call the Task 1 bench found.
- [ ] **Step 2: Write `docs/recette/dock-attention.md`** (French, like the other recette files) with each bench case: pending UAC prompt listed with shield and title, click opens it, entry gone after Non; prompt during fullscreen video shows the dock; `FlashWindowEx` on Notepad → badge, dock back over a maximized window, badge gone when Notepad comes in front; flash during fullscreen → dock stays hidden, badge after exit; dialog flash marks the main app; badge colour after changing the accent; badge still under « Animations : réduites »; two docks (`dock_screens` all).
- [ ] **Step 3: Owner runs the bench** with an installed debug build (`tools/win/berth-win tauri build --debug` then `run`); record pass/fail per case in the recette file. Fix any failure in the task that owns it before going on.
- [ ] **Step 4: Full gate** — `tools/check.sh` (owner's machine) → PASS.
- [ ] **Step 5: Commit** — `git commit -m "docs: ADR and acceptance run for the dock's attention badge"`
