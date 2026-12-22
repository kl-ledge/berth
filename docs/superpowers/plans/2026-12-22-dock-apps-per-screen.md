# The apps of each screen in its own dock — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** With a dock on every screen, an option makes each secondary dock show the pinned apps plus only the apps open on its own screen, while the primary dock keeps showing everything.

**Architecture:** `berth-shell` says which screen a window is on. The app gives the core each running app's windows with their screen, and reads again when a window changes screen. `berth-core` owns one rule, `DockScope`, which decides both what a dock shows and which windows its click, previews and menu act on; the snapshot carries one item list per secondary dock.

**Tech Stack:** Rust (windows-rs, Tauri 2), React 19, TypeScript, Vitest.

**Spec:** `docs/superpowers/specs/2026-12-22-dock-apps-per-screen-design.md` (French). Mockup, the visual reference: `docs/mockups/berth-dock-screens.html`.

## Global Constraints

- Code, identifiers and doc comments in English; strings a person sees in French, typographic apostrophe `’`.
- `unsafe` and Win32 only in `crates/berth-shell`, with a `SAFETY` comment and a Learn URL. `berth-core` has no Windows and no Tauri.
- Setting: `dockApps`, `"all"` (default, and what any other value reads as) or `"screen"`. `SETTINGS_VERSION` 18 → 19.
- Copy, exactly: label « Applications ouvertes »; description « Le dock de l’écran principal les montre toujours toutes. »; choices « Toutes » and « Celles de l’écran ». The row shows only with « Tous les écrans ».
- With `"all"`, nothing changes from today.
- The primary dock always shows and acts on every window.
- The pending UAC prompt shows on every dock and brings every dock back.
- No polling.
- Commits: Conventional Commits, English, no scope. Work on a branch (`feat/dock-apps-per-screen`), never on `main`.
- Windows checks run from WSL without MSVC, `~/.cargo/bin` on `PATH`:
  - shell lint: `cargo clippy -p berth-shell --target x86_64-pc-windows-msvc --all-targets -- -D warnings`
  - shell tests: `RUSTUP_TOOLCHAIN=stable cargo xwin test -p berth-shell --target x86_64-pc-windows-msvc --locked --lib --no-run`, then run the printed `.exe` **with a filter** (the full suite touches the live desktop)
  - app lint: `pnpm --filter @berth/app build`, then `RUSTUP_TOOLCHAIN=stable cargo xwin clippy -p berth --target x86_64-pc-windows-msvc --all-targets --locked -- -D warnings`
  - app tests: the same with `cargo xwin test -p berth … --no-run`, then the `.exe` with a filter; delete the generated `apps/berth/src-tauri/permissions/` afterwards.

## Review Focus

1. A window moved by one single event (Win+arrow) → its icon changes dock, although no earlier move was seen. Test: Task 4 `a_window_on_another_screen_than_read_asks_for_a_reading`.
2. Two windows of the front app on two screens → only the dock of the front window's screen shows « active ». Test: Task 2 `an_app_on_two_screens_is_active_only_where_its_front_window_is`.
3. The primary screen changes while Berth runs → the new primary dock shows everything, the old one filters. Test: Task 2 `the_new_primary_shows_everything`.
4. « Fermer » from a secondary dock with the app also open elsewhere → the other screen's windows stay open. Test: Task 5 `closing_spares_the_other_screens`.
5. A pinned app open only elsewhere, its closed-app icon never read → it still shows its icon, not its initial. Test: Task 2 `a_pinned_app_open_elsewhere_keeps_its_icon`.

---

### Task 1: The `dockApps` setting, from the file to the Dock page

**Files:**
- Modify: `crates/berth-core/src/dock/mod.rs`, `src/lib.rs` (`SETTINGS_VERSION`), `src/settings/{schema,migrate}.rs`, `src/snapshot.rs`, `src/core/mod.rs` (next to `dock_screens`), `src/core/dock_layout.rs`
- Modify: `crates/berth-core/tests/fixtures/snapshot.json` (`BERTH_BLESS=1`)
- Modify: `packages/widgets/src/{snapshot,snapshotGuards}.ts`; wherever `DockScreens` is re-exported
- Modify: `apps/berth/src-tauri/src/commands/dock.rs`, `src/main.rs`, `build.rs`, the capability that grants `set_dock_screens`
- Modify: `apps/berth/src/lib/ipc.ts`, `apps/berth/src/views/settings/pages/Dock.tsx`
- Test: the `tests` modules beside those files, `Dock.test.tsx`

**Interfaces:**
- Produces: `berth_core::dock::DockApps { Screen, All }` (built like `DockScreens`: `lowercase`, `#[default] #[serde(other)] All` last); `Settings.dock_apps`; `SettingsView.dock_apps`; `Core::set_dock_apps(&mut self, apps: DockApps)`.
- Produces: TS `type DockApps = "all" | "screen"`, `SettingsView.dockApps`; command `set_dock_apps { apps }`; `intents.setDockApps(apps: DockApps)`.

- [ ] **Step 1: Write the failing Rust tests**

In `dock/mod.rs`, `dock_apps_read_all_unless_screen`: `"screen"` → `Screen`; `"all"` and `"left"` → `All`; `Screen` serialises to `"screen"`. In `settings/migrate.rs`:

```rust
#[test]
fn v18_to_v19_shows_every_app_in_every_dock() {
    let s = migrate(serde_json::json!({"version":18,"dockScreens":"all"}), 18).unwrap();
    assert_eq!((s.version, s.dock_apps), (SETTINGS_VERSION, crate::dock::DockApps::All));
    assert_eq!(s.dock_screens, crate::dock::DockScreens::All);
    let s = migrate(serde_json::json!({"version":19,"dockApps":"screen"}), 19).unwrap();
    assert_eq!(s.dock_apps, crate::dock::DockApps::Screen);
}
```

In `core/dock_visibility_tests.rs`, `the_apps_choice_survives_a_return_to_the_primary_screen`: set `DockApps::Screen`, then `DockScreens::Primary`; `settings().dock_apps` is still `Screen`.

- [ ] **Step 2:** Run `cargo test -p berth-core`. Expected: compile errors on `DockApps`.
- [ ] **Step 3:** Implement the Rust side; add the `18 → 19` line to `migrate`'s doc list; bless the fixture. `git diff` on it must show only `"dockApps": "all"`.
- [ ] **Step 4:** Run `cargo test -p berth-core`. Expected: PASS.
- [ ] **Step 5: Write the failing view tests** in `Dock.test.tsx`

```tsx
test("the open apps choice shows with a dock on every screen and sends set_dock_apps", () => {
  render(<Dock settings={settingsWith({ dockScreens: "all", dockApps: "all" })} />);
  expect(screen.getByRole("group", { name: "Applications ouvertes" })).toBeTruthy();
  expect(screensChoice("Toutes").getAttribute("aria-pressed")).toBe("true");
  fireEvent.click(screensChoice("Celles de l’écran"));
  expect(callsTo("set_dock_apps")).toEqual([{ apps: "screen" }]);
});

test("the open apps choice is hidden with one dock", () => {
  render(<Dock settings={settingsWith({ dockScreens: "primary", dockApps: "screen" })} />);
  expect(screen.queryByRole("group", { name: "Applications ouvertes" })).toBeNull();
});
```

- [ ] **Step 6:** Implement: TS type and guard, `setDockApps`, the command (same shape as `set_dock_screens`) with its registration, allow-list entry and permission, and the row, right under « Écrans », with the markup of that row.
- [ ] **Step 7:** Run `pnpm -r exec tsc --noEmit && pnpm exec eslint . && pnpm format:check && pnpm -r test`. Expected: PASS.
- [ ] **Step 8:** Commit `feat: add the setting that keeps each dock to its screen's apps`.

### Task 2: One item list per dock in the core

**Files:**
- Create: `crates/berth-core/src/dock/scope.rs`, `crates/berth-core/src/core/dock_scope_tests.rs`
- Modify: `crates/berth-core/src/dock/{mod,view}.rs`, `src/core/{mod,dock,dock_layout}.rs`, every test building a `RunningApp`, `tests/snapshot_fixture.rs` and its fixture
- Modify: `packages/widgets/src/{snapshot,snapshotGuards}.ts`

**Interfaces:**
- Consumes: `DockApps`, `Settings.dock_apps`, `Core::set_dock_apps`.
- Produces, in `berth_core::dock`:

```rust
/// One open window of a running app.
pub struct RunningWindow { pub monitor: Option<MonitorId>, pub attention: bool }

// RunningApp: `windows: Vec<RunningWindow>` replaces the count; the `attention` field goes.
impl RunningApp { pub fn attention(&self) -> bool } // any window asks

/// Which windows a dock shows.
pub enum DockScope { All, Screen(MonitorId) }
impl DockScope {
    pub fn shows(&self, monitor: Option<&MonitorId>) -> bool; // Screen: equal; unknown: false
    /// The windows a dock acts on: its own, else all of them.
    pub fn aim<T>(&self, windows: Vec<T>, monitor_of: impl Fn(&T) -> Option<MonitorId>) -> Aimed<T>;
}
/// `local`: the windows are on the dock's own screen. Always true for `All`.
pub struct Aimed<T> { pub windows: Vec<T>, pub local: bool }

/// The slots of a secondary dock that filters.
pub struct ScreenDock { pub monitor: MonitorId, pub items: Vec<DockItemView> }
// DockView gains `screens: Vec<ScreenDock>`; `items` stays the full list.
```

- Produces, on `Core`: `dock_scope(&self, monitor: Option<&MonitorId>) -> DockScope`; `set_active_monitor(&mut self, monitor: Option<MonitorId>)`.
- Produces, TS: `interface ScreenDock { monitor: string; items: DockItemView[] }`, `DockView.screens: ScreenDock[]`.

Rules the tests pin: `dock_scope` is `Screen` only when `dock_apps` is `Screen`, `dock_screens` is `All`, and the monitor is a connected non-primary one; else `All` (`None` included). `screens` holds one entry per dock whose scope is `Screen`, in `dock_layouts` order; empty otherwise. A prompt app is never filtered.

- [ ] **Step 1: Write the failing tests**

In `scope.rs`: `a_screen_shows_its_own_windows_only` (own → true, other → false, `None` → false; `All` → true for all three) and:

```rust
#[test]
fn a_dock_aims_at_its_own_windows_first_then_at_all() {
    let windows = vec![(1, "a"), (2, "b"), (3, "a")];
    let at = |w: &(i32, &str)| Some(id(w.1));
    let own = DockScope::Screen(id("a")).aim(windows.clone(), at);
    assert_eq!((own.windows, own.local), (vec![(1, "a"), (3, "a")], true));
    let away = DockScope::Screen(id("c")).aim(windows.clone(), at);
    assert_eq!((away.windows, away.local), (windows.clone(), false));
    let all = DockScope::All.aim(windows.clone(), at);
    assert_eq!((all.windows, all.local), (windows, true));
}
```

In `dock_scope_tests.rs`, on three monitors `one` (primary), `two`, `three`, both settings on, `chrome` pinned, `code` on `one`, `term` on `two`, `chrome` on `three`. A helper `shown(&Core, monitor) -> Vec<(String, bool)>` gives each app's key and `running`, falling back to `dock.items` when `screens` has no entry.

```rust
#[test]
fn each_dock_shows_the_pins_and_its_own_apps() {
    let c = example();
    assert_eq!(shown(&c, "one"), [on("chrome"), on("code"), on("term")]);
    assert_eq!(shown(&c, "two"), [off("chrome"), on("term")]);
    assert_eq!(shown(&c, "three"), [on("chrome")]);
}
```

And, each asserting on `snapshot().dock` or `dock_layouts()`:
  - `every_dock_is_the_same_by_default`: `DockApps::All` → `screens` is empty; the same with `DockScreens::Primary`.
  - `an_app_on_two_screens_is_active_only_where_its_front_window_is`: `term` also on `three`, active key `term`, active monitor `two` → active in the full list and on `two`, not on `three`; running on both.
  - `a_window_on_an_unknown_screen_shows_on_the_primary_only`.
  - `the_new_primary_shows_everything`: `set_monitors` with `two` primary → no `screens` entry for `two`, one for `one`, listing `chrome` (not running) and `code`.
  - `a_pinned_app_open_elsewhere_keeps_its_icon`: `chrome` running with `icon_id: Some("run")` and no pinned icon → `icon_id` is `Some("run")` on `two`.
  - `attention_marks_and_brings_back_only_its_screen_and_the_primary`: `DockHide::Always`, `term` asks on `two` → visible is `[true, true, false]`; the badge is absent from `three`.
  - `the_prompt_shows_on_every_dock`: a prompt on `one`, `DockHide::Always` → listed with `attention` on all three, all visible.
  - `each_dock_target_has_its_own_icons`: `dock_targets()[2].icons` holds `chrome` only.

- [ ] **Step 2:** Run `cargo test -p berth-core`. Expected: compile errors.
- [ ] **Step 3:** Implement. `dock_items` takes `&DockScope`: it narrows each running app's windows (prompt aside), drops apps left without one, passes the active key only when the scope shows the active monitor, and resolves a pinned app's icon from the running app first, then `pinned_icons`. `dock_placement` reads attention and prompt from the narrowed apps; `dock_targets` uses each monitor's scope. With `All`, the active key passes whatever the monitor.
- [ ] **Step 4:** Update existing `RunningApp` literals to `windows: vec![RunningWindow { monitor: None, attention }]`; no existing assertion may change. Bless the fixture: the only new line is `"screens": []`. Mirror `screens` in TypeScript and in `isDock` (each entry's `monitor` a string, `items.every(isDockItem)`).
- [ ] **Step 5:** Run `cargo test -p berth-core && cargo clippy -p berth-core --all-targets -- -D warnings && pnpm -r exec tsc --noEmit && pnpm -r test`. Expected: PASS. The `berth` crate does not compile until Task 4.
- [ ] **Step 6:** Commit `feat: give each secondary dock its own list of apps`.

### Task 3: The screen of a window, in `berth-shell`

**Files:**
- Modify: `crates/berth-shell/src/monitors.rs`, `src/lib.rs` (exports), `README.md` if it lists the public API

**Interfaces:**
- Produces: `#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)] pub struct Screen(isize)`; `pub fn window_screen(window: WindowHandle) -> Option<Screen>`; `pub fn screen_id(screen: Screen) -> Option<String>` (same string as `Monitor::id`).

- [ ] **Step 1: Write the failing tests** in `monitors.rs`: `a_window_s_screen_is_a_listed_monitor` (a hidden test window at the origin of the primary monitor's bounds, created as `fullscreen/tests.rs` does: `screen_id(window_screen(w)?)` equals the primary's `id` in `monitors()`), and `no_window_has_no_screen` (`WindowHandle(0)` → `None`).
- [ ] **Step 2:** Run the shell tests with the filter `monitors::`. Expected: they fail to compile.
- [ ] **Step 3:** Implement `window_screen` with `MonitorFromWindow(…, MONITOR_DEFAULTTONEAREST)`, `None` first when `IsWindow` is false. It must stay cheap: it runs at every step of a drag, so the id lookup (`monitor_for`) lives in `screen_id` only. Document that a minimized window answers with the screen it was on before (<https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-monitorfromwindow>).
- [ ] **Step 4:** Run the shell lint and the filtered tests. Expected: PASS.
- [ ] **Step 5:** Commit `feat: read which screen a window is on`.

### Task 4: The app reads each window's screen, and again when it changes

**Files:**
- Create: `apps/berth/src-tauri/src/dock/running/screens.rs`
- Modify: `apps/berth/src-tauri/src/dock/running.rs`, `src/dock/running/tests.rs`, `src/app/events.rs`, `src/windows/settings.rs`

**Interfaces:**
- Consumes: Task 2's `RunningWindow`, `Core::set_active_monitor`; Task 3's functions.
- Produces: `running::moved(app: &AppHandle, window: WindowHandle)`; in `screens.rs`:

```rust
/// The screen each listed window was last read on.
#[derive(Debug, Default)]
pub(super) struct Screens { /* window → (Screen, Option<MonitorId>) */ }
impl Screens {
    /// Replaces the record; `id_of` is called once per distinct screen.
    pub fn read(&mut self, found: Vec<(WindowHandle, Screen)>, id_of: impl FnMut(Screen) -> Option<MonitorId>);
    pub fn monitor(&self, window: WindowHandle) -> Option<MonitorId>;
    /// Whether a listed window is now on another screen than recorded; records it.
    pub fn moved(&mut self, window: WindowHandle, now: Screen) -> bool;
}
```

`Running` holds a `Screens`; `Running::apps(&groups)` keeps its signature and fills each window's `monitor` and `attention` (a prompt's windows always ask). `Running.given` also holds the front window's monitor.

- [ ] **Step 1: Write the failing tests**

```rust
#[test]
fn a_window_on_another_screen_than_read_asks_for_a_reading() {
    let mut s = Screens::default();
    s.read(vec![(WindowHandle(1), A)], |_| None);
    assert!(!s.moved(WindowHandle(1), A));
    assert!(s.moved(WindowHandle(1), B)); // the first event seen is already on B
    assert!(!s.moved(WindowHandle(1), B)); // once per change, not per step
    assert!(!s.moved(WindowHandle(9), B)); // not in the dock
}
```

`Screen`'s field is private: add `Screen::for_tests(isize)`, `#[doc(hidden)]`, in Task 3's file if the tests need it. Also `a_reading_asks_each_screen_s_id_once` (three windows on two screens → `id_of` called twice), `apps_carry_each_window_s_screen_and_attention`, and the existing attention tests moved to `a.attention()`.

- [ ] **Step 2:** Run the app tests with the filter `dock::running`. Expected: they fail to compile.
- [ ] **Step 3:** Implement:
  - `read_running` calls `window_screen` for every open window before taking the lock, and `core.set_active_monitor` beside `set_active_key`.
  - `moved` calls `window_screen`, then `Screens::moved` under the `RunningState` lock, and `refresh` when true. A move during a reading is safe: the refresh is queued behind it.
  - `ShellEvent::ForegroundMoved { window }` calls `running::moved`; update the comment that says only `front_rect` reads it.
  - `ShellEvent::DisplaysChanged` ends with `dock::running::refresh(app)`.
  - The settings window's `WindowEvent::Moved` calls `running::moved` with its handle: shell events skip Berth's own windows.
- [ ] **Step 4:** Run the app lint and the filtered tests. Expected: PASS.
- [ ] **Step 5:** Commit `feat: follow windows from one screen's dock to another's`.

### Task 5: Click, previews, window list and closing aim at the dock's screen

**Files:**
- Modify: `apps/berth/src-tauri/src/dock/running/{actions,tests}.rs`, `src/preview.rs`, `src/preview/opening.rs`, `src/commands/{dock,menu}.rs`, `src/menu/{target,opening}.rs`

**Interfaces:**
- Consumes: `Core::dock_scope`, `DockScope::aim`, `Aimed`, `Screens::monitor`.
- Produces, on the wire: `dock_click { key, newInstance, monitor }`, `dock_windows { key, monitor }`, `dock_close { key, monitor }` with `monitor: string | null`; `MenuTarget::DockApp { key, monitor: Option<MonitorId> }`, JSON `{"kind":"dockApp","key":…,"monitor":…}`, query `kind=dockApp&key=…&monitor=…` (`&monitor=` left out when `None`).
- Produces, in Rust: `click`, `windows`, `close`, `preview_windows`, `window_count` each take a trailing `monitor: Option<&MonitorId>`; `choose(prompt, windows, front, new_instance, local: bool)`.

- [ ] **Step 1: Write the failing tests**

```rust
#[test]
fn a_dock_never_minimizes_another_screen_s_window() {
    let (a, b) = (WindowHandle(1), WindowHandle(2));
    let front = Some(Front { window: b, minimized: false });
    assert_eq!(choose(false, &[a, b], front, false, false), Some(Click::Activate(b)));
    assert_eq!(choose(false, &[a, b], front, false, true), Some(Click::Minimize(b)));
    assert_eq!(choose(false, &[a, b], front, true, false), Some(Click::Launch));
}
```

`closing_spares_the_other_screens`, on a pure `closable(Aimed<WindowHandle>) -> Vec<WindowHandle>`: `local` → its windows; not `local` → empty. In `menu/target.rs`, extend the JSON and query tests with a monitor `\\?\DISPLAY#A` and with `None`.

- [ ] **Step 2:** Run the app tests with the filters `dock::running` and `menu::`. Expected: they fail to compile.
- [ ] **Step 3:** Implement. One private `aimed(app, key, monitor) -> Aimed<TaskWindow>` reads the windows afresh with their screen now, takes the scope from the core (lock released before any Win32 call), and serves every action. `window_count` aims over the last reading. The preview passes its `Target.monitor` to `window_count` in `hover`, and to `preview_windows` through `list`, for a relist too.
- [ ] **Step 4:** Run the app lint and the filtered tests. Expected: PASS.
- [ ] **Step 5:** Commit `feat: aim a dock's actions at its own screen's windows`.

### Task 6: The views render their screen's list

**Files:**
- Create: `apps/berth/src/views/dock/dockItems.ts`, `dockItems.test.ts`
- Modify: `apps/berth/src-tauri/src/dock.rs` (`create`), `src/dock/window.rs`
- Modify: `apps/berth/src/lib/ipc.ts`, `views/dock/{DockWindow,DockItem}.tsx`, `views/menu/{target.ts,MenuWindow.tsx,DockMenu.tsx}` and their tests

**Interfaces:**
- Consumes: Task 2's `DockView.screens`, Task 5's wire.
- Produces: `dockItems(dock: DockView, monitor: string | null): DockItemView[]`; dock URL `index.html?view=dock&monitor=<encoded id>`; `intents.dockClick(key, newInstance, monitor)`, `dockWindows(key, monitor)`, `dockClose(key, monitor)`; `DockMenu` props `monitor: string | null` and `open: boolean`.

- [ ] **Step 1: Write the failing tests**
  - `dockItems.test.ts`: the matching `screens` entry's items; `dock.items` for a monitor without an entry and for `null`.
  - `DockWindow.test.tsx`: with `?monitor=B` in the URL and a `screens` entry for `B` holding Notepad alone, only Notepad renders; a click sends `{ key, newInstance: false, monitor: "B" }`; a right click opens `{ kind: "dockApp", key, monitor: "B" }`.
  - `DockMenu.test.tsx`: `a pinned app open on another screen lists its windows without « Fermer »`: `NOTEPAD` (`running: false`) with `open` → rows are the two windows, « Nouvelle fenêtre », « Désépingler du dock »; `dock_windows` got `{ key, monitor: "B" }`. With `running: true`, « Fermer » sends `dock_close { key, monitor: "B" }`.
  - `target.test.ts`: `monitor` read from the query, `null` when absent; a non-string, non-null `monitor` is refused.
  - `window.rs`: the URL carries the encoded monitor, before the theme.
- [ ] **Step 2:** Run `pnpm --filter @berth/app test`. Expected: FAIL.
- [ ] **Step 3:** Implement. The dock reads its monitor once from the URL, as `BarWindow` does, and Rust encodes it as `bar/window.rs` does. `MenuWindow` finds the app with `dockItems(snapshot.dock, target.monitor)`, and `open` is `running` of the same key in the full `snapshot.dock.items`. `DockMenu` asks for windows when `open`, and shows « Fermer » only when `app.running` and windows are listed. Existing expectations gain `monitor: null`.
- [ ] **Step 4:** Run `pnpm -r exec tsc --noEmit && pnpm exec eslint . && pnpm format:check && pnpm -r test && pnpm exec typedoc`, then the app lint and `cargo test`'s `.exe` with the filter `dock::window`. Expected: PASS.
- [ ] **Step 5:** Commit `feat: show each screen's apps in its own dock`.

### Task 7: Check against the mockup, and record the decision

**Files:**
- Create: `docs/adr/0020-dock-apps-per-screen.md`, `docs/recette/dock-apps-per-screen.md`
- Modify: `docs/adr/0015-dock-on-every-screen.md` (one line: extended by 0020), `docs/superpowers/specs/2026-12-06-berth-shell-design.md` (« Dock »), this feature's spec (state), `AGENTS.md` (schema 19, next ADR number)

- [ ] **Step 1:** Build the views and render, dark and light, the Dock settings page with « Tous les écrans » (`tools/render/settings.cjs`) and the docks of the example's three screens (`tools/render/dock.cjs`, with `screens` in its snapshot). Compare side by side with the same states of the mockup; fix any difference in the views.
- [ ] **Step 2:** Write ADR 0020 in English: context, decision (`DockScope` as the one rule, screen read on move, full list kept in `items`), consequences (the background-move limit from the spec).
- [ ] **Step 3:** Write the acceptance list in French, unchecked, from the spec's « Vérification » (owner's Windows): drag across screens; Win+arrows; minimize and reopen from a secondary dock; click, previews and « Fermer » with an app on two screens; attention with a hidden dock; UAC prompt; the settings window dragged across; unplug and replug a screen; switch the setting both ways.
- [ ] **Step 4:** Run every Linux check of `.github/workflows/ci.yml`, then both Windows lints. Expected: PASS.
- [ ] **Step 5:** Commit `docs: record the dock's apps per screen`.
