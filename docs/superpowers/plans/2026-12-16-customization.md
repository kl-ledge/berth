# Berth personnalisation (lots A et B) — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Every floating Berth surface wears the chosen material; add the Theme, Accent, Glass intensity, Motion and Dock-hide settings; move the Ctrl Alt placement chords to the keyboard hook so AltGr typing passes (#67).

**Architecture:** Each setting follows the `dock_magnify` path (schema → migration → `Core` intent → `SettingsView` → TS mirror + guard + fixture → Tauri command → `ipc.ts` → settings page). Views apply appearance as attributes/variables on their root (`data-theme`, `data-motion`, `--glass-k`, accent variables), resolved by Rust. Bar panels leave the bar window for a `panel` window of their own, modelled on the `menu` window, so both the strip and the panel keep their glass.

**Tech Stack:** Rust (berth-core, berth-shell, Tauri 2 app), React 19 + TypeScript, vitest, Windows-only cargo through `tools/win/berth-win`.

**Spec:** `docs/superpowers/specs/2026-12-16-customization-design.md`

## Global Constraints

- Branch from `origin/main` (local `main` is stale). Work on `feat/customization`; nothing is pushed or merged without the owner's go; PRs wait for Lyssaen's review.
- Rust owns state; views render the snapshot and send intents. No settings in React state or `localStorage`.
- `unsafe` and Win32 only in `crates/berth-shell`; `berth-core` has no Windows, Tauri or network.
- A new Tauri command: handler in `commands/*.rs`, `main.rs` `generate_handler!`, `build.rs` allow-list, a permission in the narrowest capability (`capabilities/settings.json` for settings-only commands); `commands/allow_list.rs` test must pass.
- Schema change = bump `SETTINGS_VERSION` (`crates/berth-core/src/lib.rs:27`) + doc line in `migrate.rs` + a `vN_…` migration test + update the `lib.rs:35` assert. Versions: theme 11, accent 12, glass 13, motion 14, dock hide 15. Every default reproduces today's behaviour; a v10 file loads with no visible change.
- Snapshot change = Rust `SettingsView`, `packages/widgets/src/snapshot.ts`, `snapshotGuards.ts` (`isSettings`), fixture re-blessed with `BERTH_BLESS=1` and the diff reviewed, `apps/berth/src/lib/snapshot.test.ts` passing.
- French UI strings, English code and docs, TSDoc on every export. Files split around 300 lines.
- Conventional Commits, no scope (`feat:`, `fix:`, `docs:`), ending with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
- Never claim a Windows test ran unless it ran through `tools/win/berth-win`. Linux runs: `pnpm -r exec tsc --noEmit`, `pnpm -r test`, `pnpm exec eslint .`, `pnpm format:check`. Windows runs: `tools/win/berth-win cargo test --workspace`, `tools/win/berth-win cargo clippy --workspace --all-targets -- -D warnings`. One heavy suite at a time.
- Contrast thresholds: accent ≥ 3:1 against the theme's `--at-card` and `--at-pane`; ink on accent ≥ 4.5:1. Theme base colours: light card `#fffefb`, pane `#fbf7f1`; dark card `#2c2924`, pane `#221f1b`.
- Glass: the slider never makes a surface more see-through than today (owner, 2026-12-16).
- Placement chords: Ctrl Alt only, keys unchanged (owner, 2026-12-16).

## Review Focus

1. A panel, menu or preview opened on a secondary screen with another DPI or in portrait stays inside that screen's work area and wears glass — tested in Task 2 (`panel_rect` on a 150 % portrait monitor).
2. A forced theme or a Windows accent change while a menu or panel is open repaints it without a flash of the other theme — tested in Task 4 and Task 7 (root attributes update from a new snapshot without remount).
3. AltGr on a layout that types with it (US-International AltGr+D = ð, Belgian AZERTY AltGr+é = @) reaches the application, and a key auto-repeat of Ctrl Alt + → places once — tested in Task 12.
4. With « Toujours », a dock on a screen that has another screen below it can still be revealed (the pointer passes through the bottom 2 px) — tested in Task 11.
5. A v10 settings file, and a newer-than-known file, load as today — tested in each migration step and kept by `LoadOutcome::Newer`.

---

## Lot A — Apparence

### Task 1: Menu and preview windows wear the surface

**Files:**
- Modify: `apps/berth/src-tauri/src/menu.rs`, `apps/berth/src-tauri/src/preview/window.rs` (dress on create and on every sync, like tiles in `windows.rs:178-190`)
- Modify: `apps/berth/src-tauri/src/app.rs` (sync hook that re-dresses menu and preview windows on surface change)
- Modify: `apps/berth/src/views/menu/MenuWindow.tsx`, `apps/berth/src/views/preview/PreviewWindow.tsx`, `apps/berth/src/views/menu/menu.css`, `apps/berth/src/views/preview/preview.css`
- Test: `apps/berth/src/views/menu/MenuWindow.surface.test.tsx` (new), `apps/berth/src/views/preview/PreviewWindow.test.tsx`, Rust test beside the new decision function

**Interfaces:**
- Produces: `pub fn popup_dress(surface: Surface, accent_refused: bool) -> Option<Dress>` in `apps/berth/src-tauri/src/surface.rs` (same mapping as `dress_of`, acrylic when the accent was refused). Reused by Task 2.
- Produces CSS: `.berth-menu` and `.berth-panel` follow `:root[data-surface="translucent"] … [data-glass="on"]` → `var(--translucent-fill)`; liquid → the `.berth-panel` liquid rules of `bar.css:186-190` moved to `berth.css` so menu, preview and panel windows share them.

- [ ] **Step 1: Write the failing tests.** Rust: `popup_dress_follows_the_surface` (Opaque → None, Translucent → Accent, Liquid → Acrylic, Translucent+refused → Acrylic). Vitest `MenuWindow.surface.test.tsx`: with a translucent snapshot the root gets `data-surface="translucent"` and the card `data-glass="on"` once `useGlass` reports it; same for `PreviewWindow`.
- [ ] **Step 2: Run them.** `tools/win/berth-win cargo test -p berth popup_dress` FAIL (missing fn); `pnpm --filter berth exec vitest run src/views/menu src/views/preview` FAIL.
- [ ] **Step 3: Implement.** `popup_dress`; dress menu and preview windows with `Corners::Round` when created and on surface change; views call `useRootSurface` and `useGlass`; move the shared liquid/translucent panel rules into `berth.css`; menu and preview cards drop their own opaque background only under `data-glass="on"`; keep the opaque card as fallback (and under `prefers-reduced-transparency: reduce`).
- [ ] **Step 4: Run tests.** Both commands PASS; `pnpm -r exec tsc --noEmit` clean.
- [ ] **Step 5: Commit** `feat: dress the menus and the window previews in the chosen surface`.

### Task 2: A panel window for the bar (Rust)

**Files:**
- Create: `apps/berth/src-tauri/src/panel.rs` (module root: open, show, close, re-dress), `apps/berth/src-tauri/src/panel/window.rs` (create the `panel` webview window, `?view=panel`, owned like the menu window), `apps/berth/src-tauri/src/panel/place.rs` (pure placement)
- Create: `apps/berth/src-tauri/src/commands/panel.rs` (`open_panel`, `show_panel`, `close_panel`)
- Modify: `apps/berth/src-tauri/src/bar/panel.rs` (drop `panel_open` from `wears_glass`, `glass_change`, `dress_wanted`, `dress_change`: the bar keeps its glass; keep the foreground decisions `give_back_at_opening` / `closing` and reuse them for the panel window), `bar.rs` (bar window no longer grows for panels), `main.rs`, `build.rs`, `capabilities/bar.json` + a new `capabilities/panel.json`
- Test: `panel/place.rs` tests, updated `bar/panel.rs` tests

**Interfaces:**
- Consumes: `popup_dress` (Task 1); `menu/place.rs` `CardSize`, the measuring pattern of `MenuWindow.tsx:79-84`.
- Produces:
  - `#[serde(tag = "kind", rename_all = "camelCase")] pub enum PanelTarget { BerthMenu, AppMenu { index: usize }, WindowMenu, Help, Tray, Control, Clock }` with `pub struct PanelOpening { target: PanelTarget, monitor: MonitorId, anchor_x: f64 /* logical px from the bar's left */, count: u32 }`, emitted to the panel window as event `berth://panel`.
  - Commands: `open_panel(monitor: MonitorId, target: PanelTarget, anchor_x: f64)`, `show_panel(size: CardSize)`, `close_panel(choice: Choice)` (`Choice` as today in `bar/panel.rs`).
  - `pub fn panel_rect(anchor: (i32, i32), card: CardSize, monitor: &Monitor, bar_height: i32) -> (i32, i32, i32, i32)`: card top under the strip, left at anchor, clamped to the monitor's work area, same 8/28 px shadow margins as menus.
  - Snapshot: `bar.panel: Option<{ monitor, target }>` replaces the bar-window open state, so bar buttons show their pressed state.

- [ ] **Step 1: Failing tests.** `panel_rect` cases: under the strip at 125 %; pushed left at the right edge; portrait 150 % secondary monitor stays inside work area (Review Focus 1). `bar/panel.rs`: rename `an_open_panel_takes_the_glass_off_its_bar` to `a_bar_keeps_its_glass_while_a_panel_is_open` asserting the dress is unchanged.
- [ ] **Step 2: Run** `tools/win/berth-win cargo test -p berth panel` — FAIL.
- [ ] **Step 3: Implement** the module, commands and capability. Panel window: hidden until `show_panel`, dressed with `popup_dress`, closes on deactivation exactly as the bar's backdrop closes today, gives the foreground back through `closing`. Opening a second target while one is open replaces it (the ← → walk between bar menus). Only one panel window for all bars.
- [ ] **Step 4: Run** the same command plus `cargo test -p berth allow_list` — PASS; clippy clean.
- [ ] **Step 5: Commit** `feat: open the bar's panels in a window of their own`.

### Task 3: The panel view

**Files:**
- Create: `apps/berth/src/views/panel/PanelWindow.tsx` (listens to `berth://panel`, renders the target, measures the card and calls `intents.showPanel`), `apps/berth/src/views/panel/PanelWindow.test.tsx`
- Modify: `apps/berth/src/App.tsx` (route `view=panel`), `apps/berth/src/lib/ipc.ts` (`openPanel`, `showPanel`, `closePanel`), `apps/berth/src/views/bar/useOpenMenu.ts` (sends `openPanel`/`closePanel` instead of holding the panel), `BarWindow.tsx` (no backdrop, no panel children), `menus/Popup.tsx`, `clock/ClockPanel.tsx`, `control/ControlCenter.tsx`, `tray/*` (rendered by `PanelWindow`, positioned at (8, 0) like `.berth-menu`)
- Move/adapt tests: `BarWindow.keyboard.test.tsx`, `BarWindow.surface.test.tsx`, `Clock.test.tsx`, `ControlCenter.test.tsx`

**Interfaces:**
- Consumes: `PanelTarget`, `PanelOpening`, commands of Task 2; `popup` CSS of Task 1.
- Produces: `intents.openPanel(monitor: string, target: PanelTarget, anchorX: number)`, `intents.showPanel(size: {width:number;height:number})`, `intents.closePanel(choice: Choice)`; TS `PanelTarget` union mirroring Rust.

- [ ] **Step 1: Failing tests.** Keep every behaviour the bar keyboard tests pin today (Enter/Space/↓ open, Esc closes and focuses the button back, ← → walk to the neighbouring menu, typing a letter jumps) — now asserted as `openPanel`/`closePanel` calls from the bar and focus handling inside `PanelWindow`. `PanelWindow.test.tsx`: a `clock` opening renders the clock panel with `data-surface` on the root and calls `showPanel` with the measured card.
- [ ] **Step 2: Run** `pnpm --filter berth exec vitest run src/views/bar src/views/panel` — FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** the same — PASS; `pnpm -r exec tsc --noEmit`, `pnpm exec eslint .` clean.
- [ ] **Step 5: Commit** `feat: draw the bar's menus, clock and control center in the panel window`.

### Task 4: Theme setting

**Files:**
- Modify: `crates/berth-core/src/settings/schema.rs` (`pub enum ThemeChoice { #[default] Auto, Light, Dark }`, serde lowercase, field `theme`), `migrate.rs`, `lib.rs` (version 11), `core/mod.rs` (`set_theme`), `snapshot.rs` (`SettingsView.theme`), fixture
- Modify: `packages/widgets/src/snapshot.ts` (`theme: "auto" | "light" | "dark"`), `snapshotGuards.ts`
- Modify: `apps/berth/src/lib/theme.ts` (`applyTheme(choice: ThemeChoice | undefined): () => void` — Auto or undefined follows `prefers-color-scheme`, Light/Dark set `data-theme` and stop following), `apps/berth/src/main.tsx` + a `useRootTheme(snapshot)` hook called by every view that calls `useRootSurface` and by settings, menu, preview, panel windows
- Modify: `apps/berth/src-tauri/src/surface.rs` `theme(window)` (forced choice before Tauri's theme), dark frame applied for a forced theme, `dock/glass.rs` `retheme` on change; `commands/widgets.rs` (`set_theme`), registration files
- Modify: `apps/berth/src/views/settings/pages/Appearance.tsx` (segmented « Thème » : Auto / Clair / Sombre; note under it: « Les icônes de la zone de notification suivent le thème de Windows. »)
- Test: schema/migrate tests, `lib/theme.test.ts` (new), `Appearance.test.tsx`

**Interfaces:**
- Produces: `ThemeChoice`, `intents.setTheme(theme: ThemeChoice)`, `useRootTheme(choice: ThemeChoice | undefined): void` in `apps/berth/src/lib/theme.ts`.

- [ ] **Step 1: Failing tests.** `v10_document_gets_auto_theme`; `theme_wire_format_is_lowercase`; `applyTheme("dark")` sets `data-theme="dark"` while the media query says light and ignores later media changes; `applyTheme("auto")` follows; a snapshot changing `theme` re-renders the same root without remount (Review Focus 2); Appearance sends `set_theme` with `"light"`.
- [ ] **Step 2: Run** `tools/win/berth-win cargo test -p berth-core settings` and `pnpm -r test` — FAIL.
- [ ] **Step 3: Implement** along the `dock_magnify` path.
- [ ] **Step 4: Run** both + `BERTH_BLESS=1` fixture refresh, diff reviewed (only `theme` added) — PASS.
- [ ] **Step 5: Commit** `feat: let berth wear the light or dark theme whatever windows wears`.

### Task 5: Accent colour logic (pure)

**Files:**
- Create: `crates/berth-core/src/appearance/accent.rs` (+ `appearance/mod.rs`, `pub mod appearance` in `lib.rs`)

**Interfaces:**
- Produces:
  - `pub struct Rgb(pub u8, pub u8, pub u8)` with `fn hex(&self) -> String` (`#rrggbb`).
  - `pub enum AccentChoice { #[default] Coral, Amber, Sage, Lagoon, Blue, Lavender, Rose, Graphite, Windows, Custom }` (serde lowercase).
  - `pub fn parse_hex(s: &str) -> Option<Rgb>` (`#rrggbb`, case-insensitive).
  - `pub fn contrast(a: Rgb, b: Rgb) -> f64` (WCAG 2.x relative luminance ratio).
  - `pub fn ink_on(accent: Rgb) -> Rgb` — whichever of `#ffffff` and `#1b1712` contrasts more.
  - `pub fn fit(accent: Rgb, theme: Theme) -> Rgb` — unchanged if ≥ 3:1 against both the theme's card and pane, else OKLCH lightness stepped by 0.01 (darker in light theme, lighter in dark) until it is.
  - `pub struct AccentPair { pub accent: String, pub ink: String, pub hover: String, pub adjusted: bool }` (`adjusted` = `fit` changed the colour) (`hover` = accent OKLCH L −0.05 in light, +0.05 in dark).
  - `pub struct AccentView { pub light: AccentPair, pub dark: AccentPair }` (serde camelCase).
  - `pub fn resolve(choice: AccentChoice, custom: Rgb, system: Option<[Rgb; 8]>) -> AccentView` — palette values from the spec table; `Custom` takes `custom` for both themes through `fit`; `Windows` takes `AccentPalette` index 4 (Dark1) for light and index 1 (Light2) for dark, through `fit`; `Windows` with `None` falls back to Coral.
  - `pub enum Theme { Light, Dark }` local to this module.

- [ ] **Step 1: Failing tests.** `contrast(#000,#fff)` = 21.0 ± 0.01; Coral resolves to exactly `#d6543d`/`#f27a63` with inks `#ffffff`/`#1b1712` (light/dark) and its ink contrast ≥ 4.5; every palette entry resolves to ≥ 3:1 on card and pane and ink ≥ 4.5:1 (table-driven); `fit` darkens a pale yellow `#ffe680` in light until ≥ 3:1; `resolve(Windows, _, None)` == `resolve(Coral, _, None)`; `resolve(Custom, #ffe680, _)` is adjusted in light (`adjusted: true`) and untouched in dark; `parse_hex` accepts `#A1b2C3`, rejects `a1b2c3`, `#abc`, `#gg0000`.
- [ ] **Step 2: Run** `tools/win/berth-win cargo test -p berth-core appearance` — FAIL.
- [ ] **Step 3: Implement.** If a palette value from the spec misses a threshold, adjust that value in the table (spec allows it) and note the measured ratio in a comment.
- [ ] **Step 4: Run** — PASS.
- [ ] **Step 5: Commit** `feat: resolve accent colours that keep their contrast`.

### Task 6: Read the Windows accent

**Files:**
- Create: `crates/berth-shell/src/status/accent.rs` (`pub fn accent_palette() -> std::io::Result<[[u8; 3]; 8]>` reading REG_BINARY `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Accent\AccentPalette`, 32 bytes = 8 × RGBA; doc comment cites the Learn/known layout)
- Modify: `crates/berth-shell/src/status/watcher.rs` (re-read on the `ImmersiveColorSet` setting change it already handles for the theme), the app's status plumbing so `Core` gets `set_system_accent(Option<[Rgb; 8]>)`
- Test: parse function `parse_palette(bytes: &[u8]) -> Option<[[u8;3];8]>` unit-tested (wrong length → None)

- [ ] **Step 1: Failing test** `parse_palette` on a 32-byte sample and a 31-byte one.
- [ ] **Step 2: Run** `tools/win/berth-win cargo test -p berth-shell accent` — FAIL.
- [ ] **Step 3: Implement**; log once if the value is missing.
- [ ] **Step 4: Run** — PASS. Manual probe: `tools/win/berth-win cargo run -p berth-shell --example probe -- control` prints the palette (add it to `examples/probe/control.rs`).
- [ ] **Step 5: Commit** `feat: read the windows accent palette`.

### Task 7: Accent setting end to end

**Files:**
- Modify: settings schema (`accent: AccentChoice`, `accent_custom: String` default `"#d6543d"`, invalid hex reset to the default in `clamped()`), version 12, `Core::set_accent_custom(hex) -> Result<(), String>` (rejects invalid hex), `Core::set_accent`, `SettingsView.accent`, new `SnapshotAppearance { accent: AccentView }` field on the snapshot (resolved with the system palette), TS mirror + guard + fixture
- Create: `apps/berth/src/lib/accent.ts` (`useRootAccent(view: AccentView | undefined): void` — sets `--at-coral`, `--at-coral-ink`, `--primary`, `--primary-hover`, `--sidebar-primary`, `--ide-tab-front` on `:root` for the current `data-theme`, re-applies when `data-theme` changes)
- Create: `apps/berth/src/views/settings/controls/Swatches.tsx` (radio group of round swatches, label in `title` and `aria-label`, current one ringed; the last swatch « Personnalisée » shows `accent_custom` and wraps a visually hidden `<input type="color">` that sends `set_accent_custom` then `set_accent("custom")` on change)
- Modify: every view root that calls `useRootTheme`; `Appearance.tsx` (« Couleur d'accent »: Corail, Ambre, Sauge, Lagon, Bleu, Lavande, Rose, Graphite, Windows, Personnalisée; « Ajustée pour rester lisible » under the row when the current theme's pair is `adjusted`); `packages/widgets/src/calendar/Calendar.tsx:42` → `var(--at-coral-ink)`; `commands/widgets.rs` `set_accent`, `set_accent_custom` + registration
- Test: migrate `v11_document_gets_coral` (and `accentCustom` `#d6543d`); `set_accent_custom_rejects_bad_hex`; `clamped_resets_a_bad_custom_hex`; `lib/accent.test.ts`; `Swatches` keyboard (← → move, Space selects); `Appearance.test.tsx` sends `set_accent` `"sage"`; snapshot guard rejects a malformed `appearance`

**Interfaces:**
- Consumes: Task 5 `resolve`, `AccentView`; Task 6 `set_system_accent`; Task 4 `useRootTheme`.
- Produces: `intents.setAccent(accent: AccentChoice)`, `intents.setAccentCustom(hex: string)`; `useRootAccent`.

- [ ] **Step 1: Failing tests** as listed; Review Focus 2: a new snapshot with another accent updates `--at-coral` without remounting.
- [ ] **Step 2: Run** Rust core tests and `pnpm -r test` — FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** both + fixture re-bless reviewed — PASS.
- [ ] **Step 5: Commit** `feat: choose berth's accent colour or follow windows`.

### Task 8: Glass intensity

**Files:**
- Modify: schema `glass_pct: u16` in `0..=100`, default 100, `GLASS_PCT_MIN/MAX` constants, `clamped()`, version 13, `Core::set_glass_pct`, `SettingsView.glassPct`, mirror/guard/fixture, `set_glass_pct` command + registration
- Modify: `apps/berth/src/lib/surface.ts` (`useRootGlass(pct: number | undefined)` sets `--glass-k` = `(100 − pct) / 100`)
- Modify CSS: every tint (`berth.css` `--translucent-tint`, `--liquid-tint` and the dark/light overrides, `--bar-liquid-tint`; `dock.css` `--dock-tint`; `search.css` `--search-translucent-tint`, `--search-liquid-tint`) keeps its current value as `--…-tint-base` and becomes `calc(var(--…-tint-base) + (100% - var(--…-tint-base)) * var(--glass-k, 0))`; tiles get a `prefers-reduced-transparency: reduce` rule like the bar's.
- Modify: `Appearance.tsx` (Range « Transparence », 0–100, step 5, disabled under Opaque, labels « Opaque » … « Comme aujourd'hui »)
- Test: `clamp_glass_pct` (150 → 100), `v12_document_gets_glass_100`; vitest: `useRootGlass(40)` sets `--glass-k: 0.6`; `berth.css` contains no tint without `--glass-k` (a test reading the CSS text for each listed variable); Appearance range disabled under Opaque

- [ ] **Step 1–2: Failing tests, run** (core + `pnpm -r test`) — FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** — PASS; fixture reviewed.
- [ ] **Step 5: Commit** `feat: let the glass go from opaque to today's transparency`.

### Task 9: Motion setting

**Files:**
- Modify: schema `pub enum Motion { #[default] System, Reduced, None }` field `motion`, version 14, `Core::set_motion`, `SettingsView.motion`, mirror/guard/fixture, `set_motion` command
- Create: `apps/berth/src/lib/motion.ts` (`useRootMotion(motion: Motion | undefined)` sets `data-motion` to `full`, `reduced` or `none`; `system` resolves from `prefers-reduced-motion` and follows it)
- Modify CSS: `dock.css` (magnifier size, tip transform, reorder → only under `[data-motion="full"]`; tip opacity fade allowed under `reduced`), `control.css`, `settings/controls/controls.css` (switch knob slide only under `full`, background fade under `full|reduced`); remove the now redundant `@media (prefers-reduced-motion)` blocks
- Modify: `apps/berth/src-tauri/src/dock/slide.rs` `animate(motion: Motion) -> bool` (System → `berth_shell::animations_enabled()`, else false)
- Modify: `Appearance.tsx` (segmented « Animations » : Comme Windows / Réduites / Aucune)
- Test: `animate` table test (Rust); `useRootMotion` with matchMedia mock; Appearance sends `set_motion`

- [ ] **Step 1–2: Failing tests, run** — FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** — PASS.
- [ ] **Step 5: Commit** `feat: choose how much berth moves`.

### Task 10: Lot A acceptance (Windows bench, with the owner)

**Files:**
- Create: `docs/recette/customization-surfaces.md`

- [ ] **Step 1:** Build the debug app: `tools/win/berth-win tauri build --debug`, start it with `tools/win/berth-win run` (it does not touch the installed Berth).
- [ ] **Step 2:** For each of the 12 surfaces of spec § 7 × light/dark × Opaque/Translucide/Liquide, record respecte / ne respecte pas / sans objet. Screenshots of the owner's screen only with the owner's go; otherwise the owner reports and the agent records.
- [ ] **Step 3:** Check accent (Corail, Bleu, Windows after changing Windows' accent), Transparence 0/50/100, Animations three values, Thème forced against Windows' theme.
- [ ] **Step 4:** Full gate `tools/check.sh` green; record counts.
- [ ] **Step 5: Commit** `docs: record the customization lot A bench`.

## Lot B — Comportement

### Task 11: Dock hide modes

**Files:**
- Modify: schema `pub enum DockHide { #[default] Maximized, Touching, Always }` field `dock_hide`, version 15, `Core::set_dock_hide`, `SettingsView.dockHide`, mirror/guard/fixture, `set_dock_hide` command
- Modify: `crates/berth-core/src/core/dock_layout.rs` (`visible` rule, `dock_reveal` watches the monitor in Touching/Always cases, `dock_strips()` returns no strip under Always), `crates/berth-core/src/dock/visibility.rs` (unchanged `reveal_step`)
- Modify: `crates/berth-core/src/core/bar.rs` (`set_front_rect(monitor: MonitorId, rect: Option<Rect>)`), `apps/berth/src-tauri/src/bar/observe.rs` (report the foreground window's rect, Berth's own windows excluded), `crates/berth-shell` (WinEvent `EVENT_OBJECT_LOCATIONCHANGE` on the foreground window so a hand move or resize reports within one frame)
- Modify: `apps/berth/src/views/settings/pages/Dock.tsx` (segmented « Masquer le dock » : Fenêtre agrandie / Fenêtre qui le touche / Toujours)
- Test: `crates/berth-core/src/core/dock_visibility_tests.rs`

**Interfaces:**
- Produces: `DockHide`, `intents.setDockHide(mode: DockHide)`, `Core::set_front_rect`.
- Visibility rule (plate = the dock's `hover_rect` on that monitor):
```rust
let hidden_by_mode = match self.settings.dock_hide {
    DockHide::Maximized => self.maximized_on.as_ref() == Some(&m.id),
    DockHide::Touching => self.maximized_on.as_ref() == Some(&m.id)
        || self.front_rect(&m.id).is_some_and(|r| r.intersects(&plate)),
    DockHide::Always => true,
};
visible = !(self.dock_hidden_for_fullscreen(&m.id) || (hidden_by_mode && !revealed));
```

- [ ] **Step 1: Failing tests.** `always_hides_until_revealed`; `always_frees_the_strip_for_tiles_and_placement` (`dock_strips()` empty); `touching_hides_when_the_front_window_crosses_the_plate` and `touching_shows_when_it_moves_away`; `touching_ignores_a_window_beside_the_plate` (overlaps the band, not the plate); `fullscreen_still_hides_without_reveal`; `always_reveals_on_a_screen_with_a_screen_below` (Review Focus 4); `v14_document_gets_maximized`.
- [ ] **Step 2: Run** `tools/win/berth-win cargo test -p berth-core dock` — FAIL.
- [ ] **Step 3: Implement.** A dock menu or the previews panel open keeps it visible (existing hold, extended to the new modes).
- [ ] **Step 4: Run** — PASS; `pnpm -r test` for the page.
- [ ] **Step 5: Commit** `feat: hide the dock until called, or when a window touches it`.

### Task 12: Tell left Alt from AltGr in the keyboard hook

**Files:**
- Modify: `crates/berth-shell/src/keyboard_hook.rs` (`Modifiers` gains `left_alt: bool`, `right_alt: bool`, read from `VK_LMENU` / `VK_RMENU` at :212-220; `alt` stays = either)
- Create: `apps/berth/src-tauri/src/placement/chords.rs` (pure verdict)
- Test: `placement/chords.rs` tests

**Interfaces:**
- Produces: `pub struct ChordState { held: Option<u16> }` and `pub fn chord_verdict(state: &mut ChordState, ev: &KeyEvent, bench: bool) -> (KeyAnswer, Option<PlaceKey>)`:
  - key down of a bound key (`keys::bindings()` keys) with `ctrl && left_alt && !right_alt && !shift && !win`, not injected (unless `bench`) → `Swallow`, `Some(place)` the first time, `Swallow, None` on auto-repeat while `held == Some(key)`;
  - key up of `held` → `Swallow`, clear `held`;
  - anything else → `Pass`, `None`.

- [ ] **Step 1: Failing tests.** `ctrl_left_alt_d_places_first_third`; `altgr_d_passes` (ctrl + right_alt, as AltGr reports LCtrl+RMenu) (Review Focus 3); `autorepeat_places_once`; `release_is_swallowed_with_its_press`; `injected_passes_outside_the_bench`; `shift_or_win_passes`; `e_is_not_bound` (AltGr+E = €).
- [ ] **Step 2: Run** `tools/win/berth-win cargo test -p berth chords` — FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** — PASS.
- [ ] **Step 5: Commit** `feat: tell the left alt from altgr in the placement chords`.

### Task 13: Placement chords through the hook

**Files:**
- Modify: `apps/berth/src-tauri/src/placement.rs` (start the hook always, not only when snapping is off; one hook handles Win+arrows (`win_arrows`) then `chord_verdict`; work leaves the hook thread through the existing channel; no `HotkeySet` for placement), `placement/keys.rs` (keep `bindings()` as the key table, drop `RegisterHotKey`-only code and `place_for`'s right-Alt guard), `win_hook.rs`
- Modify: `crates/berth-core` (`set_place_keys_taken` and `windows.taken` removed from the snapshot), TS mirror/guard/fixture
- Modify: `apps/berth/src/views/settings/pages/Windows.tsx` (no « pris » state; under the shortcuts: « L'Alt de droite (AltGr) n'est jamais pris : la frappe passe à l'application. »)
- Test: `placement/tests.rs`, `Windows.test.tsx`

- [ ] **Step 1: Failing tests.** Windows page shows the AltGr line and no taken state; placement test: the hook is installed with snapping on.
- [ ] **Step 2: Run** `tools/win/berth-win cargo test -p berth placement` and `pnpm -r test` — FAIL.
- [ ] **Step 3: Implement.** The Alt release after a swallowed chord: send the existing neutral key (`KeyAnswer::PassAfterNeutralKey`) so the foreground app does not activate its menu bar.
- [ ] **Step 4: Run** — PASS; clippy clean.
- [ ] **Step 5: Commit** `fix: let altgr typing through the placement chords` with `Closes #67` in the body.

### Task 14: Lot B acceptance

**Files:**
- Modify: `docs/recette/customization-surfaces.md` (Lot B section)

- [ ] **Step 1:** Debug build on the bench. Dock: each mode on the primary and the portrait screen; a window dragged onto the plate, beside it, maximized, fullscreen video.
- [ ] **Step 2:** Keys on Belgian AZERTY: AltGr+é = @, AltGr+" = #, Ctrl Alt D/F/G/R/Y/U/I/J/K/arrows place; US-International: AltGr+D = ð (switch layout with the owner's go). Bench mode for injected keys per `test/bench-injected-keys` if the owner is away.
- [ ] **Step 3:** Full gate `tools/check.sh` green.
- [ ] **Step 4: Commit** `docs: record the customization lot B bench`.
