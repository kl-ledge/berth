# Motion lot C — the desktop widgets Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The desktop tiles get the owner's widget menu: a size pill on hover (its own no-activate window, straddling the tile's bottom edge), a resize that glides the tile and every tile the sync moves, a rebuilt right-click menu (header, sizes, the widget's own section, « Réglages de {nom}… », « Dupliquer », « Ajouter un widget… », the lock switch, « Retirer ce widget »), own menu entries declared by the manifests, a gallery panel that rises from the dock and makes the new tile fly from its card, and a removal that fades before the window goes.

**Architecture:** berth-core gains four pure answers (`Core::add_on`, `Core::duplicate`, `Core::tile_frame`, `Core::gallery_anchor`). The app crate moves tile windows over time through lot A's frame loop (`frames::animate`), from what the intents asked for (`windows/pending.rs`). Two new reusable windows, built like the existing popups: `pill` (never activated) and `gallery` (focused, like the menu; enters and leaves through lot A's popup protocol). The manifest contract grows `glyph`, `source`, `settingsPage` and `menu` (entries of type action / toggle / choice that name only existing intents); the app adds « Afficher dans la barre » to every manifest with a `Bar`. The menu window keeps its protocol (`open_menu` → draw → `show_menu`); only the tile menu's view changes.

**Tech Stack:** Rust (berth-core, Tauri 2 app crate `berth`), React 19 + TypeScript, CSS, vitest, `cargo test` through `tools/win/berth-win` for the app crate.

**Spec:** `docs/superpowers/specs/2026-12-16-motion-menus-settings-design.md`, « Lot C — Les widgets du bureau », « Niveaux de mouvement », « Durées et courbes », « À éviter absolument ». Mockups: `docs/mockups/motion-menus/Main.dc.html` (pill `:73-77`, its motion `:23`, Berth menu `:113-121`, gallery `:148-160`, tile menu `:163-177`, keyframes `:28-34`, add/duplicate/remove `:331-344`) and `docs/mockups/motion-menus/Widgets.dc.html` (menu per widget `:46-72`, entries per widget in `defs()` `:107-125`).

## Base and dependencies

- Base: the branch that carries lot A (`docs/superpowers/plans/2026-12-16-motion-lot-a-surfaces.md`) on top of `feat/customization` after R6 (R2 glass on menus, R3 accent wash on hover, R5 readable switches). Work on `feat/motion-lot-c`. Nothing is pushed or merged without the owner's go; PRs wait for Lyssaen's review.
- **Consumed from lot A** (its « Interfaces reused by lots B–E », `2026-12-16-motion-lot-a-surfaces.md:32-114`; if the landed code spells them differently, use the landed names — behaviour and tests here do not change):
  - berth-core `berth_core::motion`: `MotionLevel::{Full, Reduced, None}`; `Tween::new(duration_ms: u32, curve: CubicBezier)` with `at(elapsed_ms) -> f64` (0 → 1, may overshoot, exactly 1 once done) and `done(elapsed_ms) -> bool`; `EASE_POP` (`.34, 1.3, .64, 1`), `EASE_BORN` (`.2, .9, .25, 1.2`); `lerp_rect(from: Rect, to: Rect, k: f64) -> Rect` (each field rounded); `DUR_RESIZE_MS = 260`, `DUR_BORN_MS = 420`, `DUR_HALO_MS = 700`, `DUR_FADE_MS = 150`, `OUT_DEADLINE_MS = 160`.
  - app crate, frame loop: `crate::frames::ticking() -> bool`; `animate` drops the animation without a step when the frame thread can't start, so callers set their final state (check `ticking()` right after `animate`).
  - app crate: `crate::motion::level(app: &AppHandle) -> MotionLevel` (never called holding the core lock); `crate::frames::animate(app, key: &'static str, step: impl FnMut(&AppHandle, f64) -> bool + 'static)` (DWM-paced, `step` gets the ms since that key started, `false` ends it, the same key replaces the step) and `frames::stop(key)`; `crate::popup::{shown(app, label, key: Option<u32>, anchor: (i32, i32), window: (i32, i32, i32, i32)), leave(app, label)}`; command `popup_out_done` (permission `allow-popup-out-done`).
  - views: `apps/berth/src/lib/popupMotion.ts` `usePopupMotion(from: "pop" | "rise", card: RefObject<HTMLElement | null>) -> { phase, listening, leave, reset, frameProps }`; `styles/motion.css` keyframes `berth-rise-in`, `berth-sink-out`, `berth-fade-in`, `berth-fade-out`; tokens `--ease-pop`, `--ease-born`, `--dur-pop` (200 ms), `--dur-out` (120 ms), `--dur-rise` (260 ms), `--dur-resize`, `--dur-born`, `--dur-halo` (700 ms), `--dur-fade` (150 ms). Lot A already gives the tile menu (`MenuWindow`, `from = "pop"`) its entrance and exit: nothing to do here for that.
- **Shared with lot D** (`2026-12-16-motion-lot-d-bar.md:17,141`): lot D consumes `MenuHeader({ glyph, name, line })`, `WidgetManifest.glyph`, `WidgetManifest.settingsPage` and the danger row `.berth-mi[data-tone="danger"]`, all produced here under those names.
- **Shared with lot E** (`2026-12-16-motion-lot-e-settings.md:18,49,377-382,422-452`): lot E consumes `intents.openWidgetGallery()` → command `open_widget_gallery` with permission `allow-open-widget-gallery` on the settings window, the deletion of `AddWidget.tsx`, and `SIZE_LABELS` from `@berth/widgets`; all produced here under those names. **Lot E owns the highlight of a widget's settings card** (`SettingsJump`, `openSettings(page, { highlight: true })`, its Tasks E1–E2). This lot sends every widget-menu opening of a settings page through one function, `runMenuIntent` in `apps/berth/src/views/menu/ownEntries.ts`, calling `intents.openSettings(page)`; lot E's step at its plan line 422 changes that single call to `intents.openSettings(page, { highlight: true })` and the tests named at its line 450. This lot only adds `SettingsPage::Lol` in Rust, which lot E1 then moves with the rest (`windows.rs:52-91` lacks it today, so `open_settings("lol")` is refused).

## Global Constraints

- Motion levels (spec table): window glides (resize 260 ms ease-pop, flight 420 ms ease-born) only under `MotionLevel::Full`; under `Reduced` and `None` windows jump. CSS: `full` moves and fades, `reduced` fades in 150 ms, `none` is instant, keyed off `data-motion` on the root (`useRootMotion`). An animation never delays the action: the intent is sent on the click.
- Rust owns state; views render the snapshot and send intents. **No snapshot field is added**: `tiles[].canGrow`, `settings.locked`, `settings.place`, `settings.aircraft`, `settings.lol.queue`, `settings.barWidgets` and `media` already carry what the menu, pill and gallery read. `crates/berth-core/tests/fixtures/snapshot.json` must pass unchanged; a task that finds it must add a field after all follows the snapshot rule (Rust `SettingsView`, `packages/widgets/src/snapshot.ts`, `snapshotGuards.ts`, re-bless with `WSLENV=BERTH_BLESS BERTH_BLESS=1 tools/win/berth-win cargo test -p berth-core --test snapshot_fixture`, copy back, diff reviewed) and says so in its commit body.
- No settings schema change (`SETTINGS_VERSION` stays).
- `unsafe`/Win32 only in berth-shell — this lot needs no new berth-shell function (`set_no_activate`, `show`, `hide`, `place`, `monitor_at` exist; frames come from lot A). berth-core has no Windows, Tauri or network.
- A new command: handler in `commands/*.rs`, `main.rs` `generate_handler!`, `build.rs` allow-list, a permission in the narrowest capability, a method on `intents` in `apps/berth/src/lib/ipc.ts`; `commands/allow_list.rs` (`every_registered_command_is_allowed_and_granted`) must pass. New capabilities: `capabilities/tile.json` (`tile-*`), `capabilities/tile-menu.json` (`menu`), `capabilities/gallery.json` (`gallery`), `capabilities/pill.json` (`pill`). `default.json` is never widened.
- Never `SetWindowRgn`; never a popup that takes the focus on hover: the pill gets `set_no_activate(true)` and is shown only with `berth_shell::show` (`SWP_NOACTIVATE`, `desktop_layer.rs:74-81`), never `set_focus`.
- French UI strings verbatim from the spec, English code and docs, rustdoc on every public Rust item and `//!` on every module, TSDoc on every TS export, files split around 300 lines. Conventional Commits without scope, each ending with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
- Never start the app, never take screenshots, never push (Task C10, the bench, is the controller's).
- Linux runs: `cargo test -p berth-core`, `cargo clippy -p berth-core --all-targets -- -D warnings`, `cargo doc -p berth-core --no-deps`, `pnpm -r exec tsc --noEmit`, `pnpm -r test`, `pnpm exec eslint .`, `pnpm format:check`, `pnpm exec typedoc`, `node --test "tools/new-widget/*.test.mjs"`. Windows runs: `tools/win/berth-win cargo test --workspace`, `tools/win/berth-win cargo clippy --workspace --all-targets -- -D warnings`. Full gate `tools/check.sh` before each commit that touches the app crate. One heavy suite at a time. Never claim a Windows test ran unless it ran through `tools/win/berth-win`.

## Review Focus

1. The pill never takes the foreground: hovering a tile while another app is in front leaves that app's keyboard focus — Task C8 (window built with `set_no_activate`, shown with `berth_shell::show`, its buttons `tabIndex=-1` with `mousedown` prevented).
2. A resize glides the tile and lands exactly on the core's rectangle at 260 ms; a sync that arrives mid-glide toward the same rectangle does not make it jump; a drag started mid-glide stops the glide — Task C4.
3. A new tile never stays hidden: without `tile_drawn` within 400 ms it is shown at its place — Task C5.
4. Every own-menu entry sends one of the existing intents and nothing else (`mediaCommand`, `setLolQueue`, `openSettings(page)`, `setBarWidgets`) — Task C2 types, Task C7 tests.
5. « Ajouter un widget… » adds on the screen it was asked from (the tile's, the bar's, the settings window's), never silently on the primary — Tasks C1, C6.
6. `open_settings` with `page: "lol"` is accepted by Rust — Task C3.

## File Structure

| File | Status | Task | Responsibility |
|---|---|---|---|
| `crates/berth-core/src/core/intents.rs` | modify | C1 | `add_on`, `duplicate` |
| `crates/berth-core/src/core/frames.rs` (+ `frames_tests.rs`, `add_tests.rs`) | create | C1 | `TileFrame`, `tile_frame`, `GalleryAnchor`, `gallery_anchor`; tests |
| `packages/widgets/src/menu.ts` (+ `menu.test.ts`) | create | C2 | `MenuEntry`, `MenuIntent`, `WidgetSettingsPage` |
| `packages/widgets/src/sizes.ts` | modify | C2 | `SIZE_LABELS` |
| `packages/widgets/src/types.ts`, `*/manifest.ts`, `registry.test.tsx`, `index.ts` | modify | C2 | manifest fields `glyph`, `source`, `settingsPage`, `menu` |
| `apps/berth/src-tauri/src/windows.rs` (+ `windows/tests.rs`) | modify | C3–C5 | `SettingsPage::Lol`; moves, births and removals in `sync` |
| `apps/berth/src-tauri/src/windows/{tween,pending,glide,birth,leaving}.rs` | create | C4, C5 | tile rectangle over time; what the last intent asked; the glide step; born tiles; leaving tiles |
| `apps/berth/src-tauri/src/gallery.rs`, `gallery/{place,window}.rs`, `commands/gallery.rs` | create | C6 | the gallery window |
| `apps/berth/src-tauri/src/pill.rs`, `pill/{hover,place,window}.rs`, `commands/pill.rs` | create | C8 | the size pill window |
| `apps/berth/src/views/menu/{MenuHeader,SizeSegment,OwnSection,MenuSwitch}.tsx`, `sizes.ts`, `ownEntries.ts` | create | C7 | the tile menu's parts |
| `apps/berth/src/views/menu/ContextMenu.tsx`, `ContextMenu.test.tsx`, `menu.css` | rewrite | C7 | the tile menu |
| `apps/berth/src/views/gallery/{GalleryWindow,Gallery}.tsx`, `gallery.css` | create | C6 | the gallery view |
| `apps/berth/src/views/pill/SizePillWindow.tsx`, `pill.css` | create | C8 | the pill view |
| `apps/berth/src/views/widget/widget.css` | create | C5 | born fade, halo, leaving fade |
| `apps/berth/src/views/settings/pages/AddWidget.tsx` | delete | C6 | replaced by the gallery |

---

### Task C1: Add on a screen, duplicate, tile frame, gallery anchor (berth-core)

**Files:**
- Modify: `crates/berth-core/src/core/intents.rs` (two methods beside `add`), `crates/berth-core/src/core/mod.rs` (`mod frames;`, `#[cfg(test)] mod frames_tests;`, `#[cfg(test)] mod add_tests;`, `pub use frames::{GalleryAnchor, TileFrame};`), `crates/berth-core/src/core/dock_layout.rs` (`dock_plate` and `dock_placement` become `pub(super)`)
- Create: `crates/berth-core/src/core/frames.rs`, `crates/berth-core/src/core/frames_tests.rs`, `crates/berth-core/src/core/add_tests.rs`

**Interfaces:**
- Produces:
  - `pub fn add_on(&mut self, kind: WidgetKind, size: Size, monitor: &MonitorId) -> Result<InstanceId, Refusal>` — the first free cell of `monitor` (an unknown id means the primary, through `monitor_or_primary`), scanning with `first_free`; allowed while locked (`AGENTS.md`: « adding a widget still works »). `Refusal::NoRoom` when none.
  - `pub fn duplicate(&mut self, id: InstanceId) -> Result<InstanceId, Refusal>` — same kind and size as `id`, first free cell of the monitor `id` is shown on (`shown`); allowed while locked; `Refusal::UnknownInstance`, `Refusal::NoRoom`.
  - `#[derive(Debug, Clone, PartialEq)] pub struct TileFrame { pub monitor: MonitorId, pub window: Rect, pub tile: Rect, pub dpi_scale: f64 }` and `pub fn tile_frame(&self, id: InstanceId) -> Option<TileFrame>` — from `placed()`: `window` as placed; `tile` = `grid.tile_rect(cell, size)` on the shown monitor's grid (`self.grid(monitor)`); that monitor's `dpi_scale`. `None` for an id not shown.
  - `#[derive(Debug, Clone, PartialEq)] pub struct GalleryAnchor { pub monitor: MonitorId, pub center_x: i32, pub bottom: i32, pub work: Rect, pub dpi_scale: f64 }` and `pub fn gallery_anchor(&self, monitor: &MonitorId) -> GalleryAnchor` — on `monitor` (unknown → primary): when that monitor's dock placement is `visible`, its plate as last reported (`dock_plate`), else the placement's `rect`: `center_x` its horizontal centre (`x + w / 2`), `bottom` its top edge; otherwise (no dock on that screen, or dock hidden) the work area's centre and bottom edge (`work.y + work.h`).

- [ ] **Step 1: Write the failing tests.**
  - `add_tests.rs` (`use super::tests::{cell, core_with, mid, monitor};`; the second monitor is built by hand at `bounds`/`work` `x: 1920`, since `monitor()` puts every screen at x 0):
    - `add_on_fills_the_given_screen_row_by_row`: monitors `a` (primary) and `b`; `add_on(clock, Small, &mid("b"))` twice → both on `mid("b")`, at `cell(0, 0)` then `cell(1, 0)`; nothing on `a`.
    - `add_on_an_unknown_screen_uses_the_primary`: `add_on(clock, Small, &mid("gone"))` → `monitor == mid("a")`.
    - `add_on_works_while_locked`: `set_locked(true)`, then `add_on` is `Ok`.
    - `duplicate_copies_kind_and_size_on_the_tile_s_screen`: on `b`, a `Wide` weather at `cell(0, 0)`; `duplicate(id)` → kind `weather`, size `Wide`, monitor `b`, `cell(2, 0)`.
    - `duplicate_refuses_an_unknown_tile_and_a_full_screen`: `duplicate(InstanceId(99))` is `Err(Refusal::UnknownInstance)`; on `monitor("a", 400, 268, 1.0, true)` (2 × 1 cells, as `tiny()`, `tests.rs:19-23`) with two small tiles, `Err(Refusal::NoRoom)`.
    - `duplicate_works_while_locked`.
  - `frames_tests.rs`:
    - `a_tile_frame_is_the_window_less_its_scaled_shadow_margin`: monitor `a` 1920 × 1000 at 1.25, default settings (opaque), one small clock → `tile.x - window.x == 8` (`round(6 × 1.25)`), `window.w - tile.w == 16`, `tile.y - window.y == 3` (`round(2.5)`), `window.h - tile.h == 16`, `dpi_scale == 1.25`, `monitor == mid("a")`.
    - `a_glass_tile_frame_is_its_window`: `set_glass_pct(40)` → `tile == window`.
    - `an_unknown_tile_has_no_frame`.
    - `the_gallery_rises_from_the_reported_plate`: `set_dock_plate(&mid("a"), Some(Rect { x: 800, y: 930, w: 320, h: 60 }))` → `center_x == 960`, `bottom == 930`, `work == a.work`, `dpi_scale == 1.0`.
    - `without_a_plate_the_gallery_rises_from_the_dock_strip`: `bottom == c.dock_layouts()[0].rect.y`, `center_x == rect.x + rect.w / 2`.
    - `a_hidden_dock_sends_the_gallery_to_the_bottom_of_the_work_area`: `set_dock_hide(DockHide::Always)` → `bottom == 1000`, `center_x == 960`.
    - `a_screen_without_a_dock_uses_its_work_area`: two monitors, dock on the primary only (default `dock_screens`), anchor on `b` (x 1920, 1920 × 1000) → `center_x == 2880`, `bottom == 1000`, `monitor == mid("b")`.
    - `an_unknown_screen_anchors_on_the_primary`.
- [ ] **Step 2: Run** `cargo test -p berth-core add_ frames` — FAIL (methods missing).
- [ ] **Step 3: Implement.** Rustdoc with `# Errors` on both intents; `frames.rs` `//!`: where a tile and the gallery stand; places no window. `intents.rs` stays under 300 lines.
- [ ] **Step 4: Run** `cargo test -p berth-core`, `cargo clippy -p berth-core --all-targets -- -D warnings`, `cargo doc -p berth-core --no-deps` — PASS, no warning.
- [ ] **Step 5: Commit** `feat: add a widget on a given screen, duplicate a tile, anchor the gallery`.

### Task C2: The manifest declares its icon, source line and own menu entries

**Files:**
- Create: `packages/widgets/src/menu.ts`, `packages/widgets/src/menu.test.ts`
- Modify: `packages/widgets/src/types.ts` (`WidgetManifest`), the eight `packages/widgets/src/{clock,calendar,weather,music,system,network,aircraft,lol}/manifest.ts`, `packages/widgets/src/sizes.ts` (+ `SIZE_LABELS`), `packages/widgets/src/sizes.test.ts`, `packages/widgets/src/registry.test.tsx`, `packages/widgets/src/index.ts`, `tools/new-widget/scaffold.mjs` + `scaffold.test.mjs`, `docs/widgets.md` (manifest table), `packages/widgets/AGENTS.md` (manifest fields line), `docs/adr/0010-open-widget-contract.md` (an « Amendment 2026-12-16 » paragraph: the manifest also declares `glyph`, `source`, optional `settingsPage` and `menu`; entries name existing intents only; the app adds « Afficher dans la barre »)

**Interfaces:**
- Produces (`packages/widgets/src/menu.ts`, exported from `index.ts`):
  ```ts
  /** A settings page a widget may own. */
  export type WidgetSettingsPage = "weather" | "aircraft" | "lol";
  /** What an own menu entry asks of the app: only intents that already exist. */
  export type MenuIntent =
    | { intent: "mediaCommand"; action: MediaCommand }
    | { intent: "setLolQueue"; queue: LolQueue }
    | { intent: "openSettings"; page: WidgetSettingsPage }
    | { intent: "setBarWidgets"; kinds: WidgetKind[] };
  /** A row that acts once, then closes the menu. */
  export interface MenuAction { type: "action"; label: string; hint?: string | undefined; disabled?: boolean | undefined; run: MenuIntent }
  /** A row with a switch; the menu stays open. */
  export interface MenuToggle { type: "toggle"; label: string; on: boolean; run: MenuIntent }
  /** A row with a segment of choices; the menu stays open. */
  export interface MenuChoice { type: "choice"; label: string; value: string; options: readonly { value: string; label: string; run: MenuIntent }[] }
  /** One entry of a widget's own section. */
  export type MenuEntry = MenuAction | MenuToggle | MenuChoice;
  ```
- Produces (`sizes.ts`): `export const SIZE_LABELS: Readonly<Record<WidgetSize, string>> = { small: "1×1", wide: "2×1", large: "2×2" };` (lot E imports it).
- Produces (`WidgetManifest<D>` in `types.ts`, TSDoc on each field):
  - `glyph: string` — the widget's icon, one SVG path in a 24 × 24 box, drawn stroked (1.8) as in the mockups.
  - `source(snapshot: Snapshot): string` — the menu header's line: where the data comes from.
  - `settingsPage?: WidgetSettingsPage` — the widget's page of Réglages; absent: no « Réglages de {nom}… ».
  - `menu?(snapshot: Snapshot): readonly MenuEntry[]` — the widget's own section, before the app's « Afficher dans la barre ».
- Values (glyphs copied from `Widgets.dc.html:107-125`; sources and entries from the spec table and the same `defs()`):

  | kind | `glyph` | `source(snapshot)` | `settingsPage` | `menu(snapshot)` |
  |---|---|---|---|---|
  | clock | `M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7v5l3 2` | « Heure de ce PC » | — | — |
  | calendar | `M4 6h16v14H4zM4 10h16M8 3v4M16 3v4` | « Date de ce PC » | — | — |
  | weather | `M7 18h10a4 4 0 0 0 0-8 6 6 0 0 0-11.5 1.5A3.3 3.3 0 0 0 7 18z` | `${place.name} · Open-Meteo`; « Open-Meteo » without a place | `weather` | action « Changer de ville… », hint `place.name` (none without a place), run `{ intent: "openSettings", page: "weather" }` |
  | music | `M9 18V6l10-2v12M9 18a2 2 0 1 1-4 0 2 2 0 0 1 4 0zM19 16a2 2 0 1 1-4 0 2 2 0 0 1 4 0z` | « Lecteur en cours » | — | action « Pause » when `media.playing`, else « Lecture » (`playPause`); « Piste suivante » (`next`); « Piste précédente » (`previous`); the three `disabled` while `media === null` |
  | system | `M6 6h12v12H6zM9 2v4M15 2v4M9 18v4M15 18v4M2 9h4M2 15h4M18 9h4M18 15h4` | « Ce PC, toutes les 2 s » | — | — |
  | network | `M7 4v14M4 15l3 3 3-3M17 20V6M14 9l3-3 3 3` | « Connexion active » | — | — |
  | aircraft | `M21 15.5v-2l-8-5V4a1 1 0 0 0-2 0v4.5l-8 5v2l8-2.5V18l-2 1.5V21l3-1 3 1v-1.5L13 18v-5z` | `followWeather` with a place: `${place.name} · ${radiusKm} km`; `followWeather` without a place: `${radiusKm} km`; otherwise `Maison · ${radiusKm} km` | `aircraft` | action « Régler le lieu et le rayon… », hint `${radiusKm} km`, run `{ intent: "openSettings", page: "aircraft" }` |
  | lol | `M4 6l4-3 4 3 4-3 4 3v8l-8 7-8-7zM9 11h6` | « Client du jeu sur ce PC » | `lol` | choice « File », value `settings.lol.queue`, options « Solo » (`setLolQueue solo`), « Flex » (`setLolQueue flex`) |

- [ ] **Step 1: Write the failing tests.**
  - `registry.test.tsx`, inside `contract of %s`: `declares an icon path` (`manifest.glyph` matches `/^M[MmLlHhVvCcSsQqTtAaZz0-9 .,-]+$/`); `names its source from the fixture` (`manifest.source(fixture)` is a non-empty string); `owns a known settings page, if any` (`settingsPage` is `undefined`, `"weather"`, `"aircraft"` or `"lol"`); `declares well-formed own entries` (each entry of `manifest.menu?.(fixture) ?? []` has a non-empty `label`; a `choice`'s `value` is one of its options' values and every option has a non-empty label). Top level: `weather, aircraft and lol are the widgets with a settings page` (`registry.filter((m) => m.settingsPage).map((m) => m.kind)` equals `["weather", "aircraft", "lol"]`).
  - `menu.test.ts` (fixture snapshot spread with overrides):
    - `the weather line and entry name the city`: `settings.place = { name: "Bruxelles", region: "Région de Bruxelles-Capitale, Belgique", latitude: 50.85, longitude: 4.35 }` → `source` « Bruxelles · Open-Meteo »; `menu` equals `[{ type: "action", label: "Changer de ville…", hint: "Bruxelles", run: { intent: "openSettings", page: "weather" } }]`; `place: null` → « Open-Meteo » and no hint.
    - `the music entries follow the player`: `media.playing: true` → labels `["Pause", "Piste suivante", "Piste précédente"]`, runs `playPause`, `next`, `previous`; `playing: false` → first label « Lecture »; `media: null` → the three `disabled: true`.
    - `the aircraft line says where and how far`: `followWeather: true`, Bruxelles, `radiusKm: 10` → « Bruxelles · 10 km »; `followWeather: true`, no place → « 10 km »; `followWeather: false` → « Maison · 10 km »; the entry's hint « 10 km », run `openSettings aircraft`.
    - `the League entry is a Solo/Flex choice on the queue`: `lol.queue: "flex"` → one choice « File », value `flex`, option labels `["Solo", "Flex"]`, runs `setLolQueue solo` / `flex`.
    - `clock, calendar, system and network declare no entries`: `menu` is `undefined`.
  - `sizes.test.ts`: `SIZE_LABELS names the sizes 1×1, 2×1, 2×2`.
  - `tools/new-widget/scaffold.test.mjs`, in `scaffold adds the folder and one registry line`: the manifest includes `glyph: "` and `source: () => "`.
- [ ] **Step 2: Run** `pnpm --filter @berth/widgets test` and `node --test "tools/new-widget/*.test.mjs"` — FAIL.
- [ ] **Step 3: Implement.** Types, the eight manifests (`source`/`menu` read the snapshot only; no Tauri import), exports, the scaffold (`glyph: "M4 4h16v16H4z", // TODO: the widget's icon, one SVG path in a 24 × 24 box` and `source: () => "À compléter.", // TODO: where the data comes from, shown under the name in the tile menu`, in the style of `scaffold.mjs:47-48`), the docs table rows for the four fields, the ADR amendment.
- [ ] **Step 4: Run** both commands, `pnpm -r exec tsc --noEmit`, `pnpm exec eslint .`, `pnpm exec typedoc`, `pnpm format:check` — PASS.
- [ ] **Step 5: Commit** `feat: let a widget declare its icon, source line and own menu entries`.

### Task C3: Réglages › League of Legends can be opened by name

**Files:**
- Modify: `apps/berth/src-tauri/src/windows.rs:52-91` (`SettingsPage::Lol`, `as_str` → `"lol"`), `apps/berth/src-tauri/src/windows/tests.rs:28-43`

**Interfaces:**
- Produces: `SettingsPage::Lol` (serde `"lol"`), between `Aircraft` and `Windows`. Lot E1 moves the enum to `windows/settings.rs` with this variant already in it.

- [ ] **Step 1: Write the failing test:** add `(SettingsPage::Lol, "lol")` to `page_names_match_the_strings_the_views_use`.
- [ ] **Step 2: Run** `tools/win/berth-win cargo test -p berth page_names` — FAIL.
- [ ] **Step 3: Implement** the variant and its `as_str` arm (rustdoc: « The League of Legends widget's queue. »).
- [ ] **Step 4: Run** `tools/win/berth-win cargo test -p berth windows`, clippy — PASS.
- [ ] **Step 5: Commit** `fix: let the League of Legends settings page be opened by name`.

### Task C4: Glide a resized tile and the tiles the sync moves

**Files:**
- Create: `apps/berth/src-tauri/src/windows/tween.rs`, `apps/berth/src-tauri/src/windows/pending.rs`, `apps/berth/src-tauri/src/windows/glide.rs`
- Modify: `crates/berth-core/src/motion/rect_tween.rs` (`RectTween::to`), `apps/berth/src-tauri/src/windows.rs` (`mod tween; mod pending; mod glide;`; the `Tiles` value becomes `OpenTile { handle: WindowHandle, surface: Surface, rect: Rect }`; `sync` plans moves), `apps/berth/src-tauri/src/app.rs` (`app.manage(TileMotion::default())` in `setup`, beside `app.manage(Tiles::default())` at `app.rs:168`), `apps/berth/src-tauri/src/commands/widgets.rs:45-50` (`widget_resize` asks for a glide inside the intent), `apps/berth/src-tauri/src/drag.rs:22-33` (`grab` stops a glide of that tile)

**Interfaces:**
- Consumes: lot A `berth_core::motion::{Tween, EASE_POP, lerp_rect, DUR_RESIZE_MS, MotionLevel}`, lot B `berth_core::motion::RectTween`, `crate::motion::level`, `crate::frames::{animate, stop}`.
- Produces:
  - `tween.rs` (pure): no tween type of its own (ruling B-F2): the tiles' glide builds on lot B's `berth_core::motion::RectTween` (`RectTween::new(from: Rect, to: Rect, tween: Tween)`, `at(elapsed_ms) -> Rect`: `from` for a negative time, exactly `to` once done or for a non-finite time, else `lerp_rect` along the tween with `w` and `h` at least 1; `done(elapsed_ms) -> bool`). `pub fn resize(from: Rect, to: Rect) -> RectTween` (`RectTween::new(from, to, Tween::new(DUR_RESIZE_MS, EASE_POP))`). C4 adds `pub fn to(&self) -> Rect` (the rectangle it ends on) to `RectTween` in `crates/berth-core/src/motion/rect_tween.rs`, with a test there, for `glide::target` · `pub fn born_start(center: (i32, i32), to: Rect) -> Rect` (30 % of `to`'s width and height, rounded, at least 1, centred on `center`) · `#[derive(Debug, Clone, Copy, PartialEq)] pub enum Move { Jump(InstanceId, Rect), Glide(InstanceId, Rect, Rect) }` and `pub fn plan_moves(open: &[(InstanceId, Rect)], wanted: &[(InstanceId, Rect)], glide: bool) -> Vec<Move>` (one entry per id in both lists whose rectangle differs: `Glide(id, open, wanted)` when `glide`, else `Jump(id, wanted)`; an id only in `wanted` is a new tile, not a move).
  - `pending.rs`: `#[derive(Default)] pub struct TileMotion(Mutex<Pending>)` with `pub fn expect_moves(&self)`, `pub fn take_moves(&self) -> bool` (resets), `pub fn expect_birth(&self, id: InstanceId, center: (i32, i32))`, `pub fn take_birth(&self, id: InstanceId) -> Option<(i32, i32)>`. Commands write it inside the `app::intent` closure (under the core lock, before the sync is posted, so the next sync sees it); `sync` reads it on the main thread.
  - `glide.rs` (main thread only, a thread-local map like `dock/slide.rs:25-29`): `pub enum End { Nothing, Landed }` · `pub fn start(app: &AppHandle, id: InstanceId, handle: WindowHandle, tween: RectTween, end: End)` (records the glide with its own start `Instant`, replacing one of `id`, then `frames::animate(app, "tile-glide", step)`; the step reads the shared map, so a replaced step changes nothing) · `pub fn stop(id: InstanceId)` · `pub fn position(id: InstanceId) -> Option<Rect>` · `pub fn target(id: InstanceId) -> Option<Rect>`. The step moves each tile with `berth_shell::place(handle, tween.at(now − start))`; on its last frame `windows::place(handle, to)` (the twice-call for `WM_DPICHANGED`, `windows.rs:150-158`), runs its `End` (`Landed` is Task C5's) and drops it; it returns `false` when the map is empty.
- Behaviour in `sync` (signature unchanged): `let level = crate::motion::level(app); let glide = app.state::<TileMotion>().take_moves() && level == MotionLevel::Full;` For each open tile: its current rectangle is `glide::position(id)` or the recorded `rect`; when the wanted rectangle equals `glide::target(id)`, it is left alone (Review Focus 2); otherwise `plan_moves` decides — `Glide` → `glide::start(…, tween::resize(from, to), End::Nothing)`, `Jump` → `glide::stop(id)` then `place(handle, rect)`. The wanted rectangle is recorded. `widget_resize` becomes `let motion = app.state::<TileMotion>(); app::intent(&app, |core| { core.resize(id, size)?; motion.expect_moves(); Ok(()) })`; a refused resize asks for nothing. `Core::resize` moves only the resized tile (`intents.rs:51-71`); « les voisines que la grille déplace » are whatever other tile the same sync re-shows elsewhere (`layout/resolve.rs` displaced and orphan tiles): the rule above glides them all, whatever moved them.

- [ ] **Step 1: Write the failing tests** (`tween.rs`, `pending.rs`; `cargo test -p berth`, Windows; `a_rect_tween_names_where_it_ends` in `rect_tween.rs`: `RectTween::new(a, b, …).to() == b`, `cargo test -p berth-core`):
  - `a_resize_lands_exactly_on_its_target_at_260_ms`: `from {0, 0, 142, 150}`, `to {0, 0, 298, 150}`, `resize(from, to)`: `at(260.0) == to`, `at(1000.0) == to`, `at(f64::NAN) == to`, `at(-5.0) == from`, `done(259.9) == false`, `done(260.0) == true`.
  - `a_resize_follows_ease_pop`: `at(130.0) == lerp_rect(from, to, EASE_POP.ease(0.5))`.
  - `ease_pop_overshoots_a_growing_tile`: some whole ms in `0..=260` has `at(ms).w > 298`.
  - `a_born_tile_starts_at_30_percent_on_the_card_centre`: `born_start((500, 400), Rect { x: 100, y: 100, w: 300, h: 200 }) == Rect { x: 455, y: 370, w: 90, h: 60 }`; `born_start((0, 0), Rect { x: 0, y: 0, w: 2, h: 2 })` has `w == 1` and `h == 1`.
  - `sizes_never_drop_below_one_pixel`: `RectTween::new` from `{0, 0, 1, 1}` to `{0, 0, 1, 1}` with `Tween::new(DUR_BORN_MS, EASE_BORN)` stays ≥ 1 wide and high at every whole ms.
  - `a_resize_glides_every_tile_whose_rectangle_changed`: open `[(1, A), (2, B), (3, C)]`, wanted `[(1, A2), (2, B2), (3, C)]`, `glide: true` → `[Glide(1, A, A2), Glide(2, B, B2)]`.
  - `without_a_resize_tiles_jump`: the same with `glide: false` → `[Jump(1, A2), Jump(2, B2)]`.
  - `a_new_tile_is_not_a_move`: wanted holds id 4, open does not → no entry for 4.
  - `take_moves_answers_once`: `expect_moves(); take_moves() == true; take_moves() == false`.
  - `a_birth_is_taken_by_its_id_only`: `expect_birth(InstanceId(5), (10, 20))`; `take_birth(InstanceId(4)) == None`; `take_birth(InstanceId(5)) == Some((10, 20))`; again `None`.
- [ ] **Step 2: Run** `tools/win/berth-win cargo test -p berth tween pending` and `cargo test -p berth-core rect_tween` — FAIL.
- [ ] **Step 3: Implement** `tween.rs`, `pending.rs`, `glide.rs`, the `sync` changes, `widget_resize`, and `drag::grab` (posts `glide::stop(id)` with `windows::later` before `follow_cursor`). `glide.rs`'s `//!` says it moves Berth's own tile windows only (spec « Ce que Berth peut et ne peut pas animer »).
- [ ] **Step 4: Run** `tools/win/berth-win cargo test -p berth`, clippy, `tools/check.sh` — PASS.
- [ ] **Step 5: Commit** `feat: glide a resized tile and the tiles the sync moves`.

### Task C5: A new tile flies in, a removed tile fades out, « Dupliquer »

**Files:**
- Create: `apps/berth/src-tauri/src/windows/birth.rs`, `apps/berth/src-tauri/src/windows/leaving.rs`, `apps/berth/src/views/widget/widget.css`, `apps/berth/src/views/widget/widget.css.test.ts`, `apps/berth/src-tauri/capabilities/tile.json`, `apps/berth/src-tauri/capabilities/tile-menu.json`
- Modify: `apps/berth/src-tauri/src/windows.rs` (`create_tile` takes a `Born`; `sync` creates born tiles and hands gone ones to `leaving`), `apps/berth/src-tauri/src/commands/widgets.rs` (`widget_duplicate`, `tile_drawn`), `apps/berth/src-tauri/src/main.rs`, `apps/berth/src-tauri/build.rs`, `apps/berth/src/lib/ipc.ts`, `apps/berth/src/App.tsx:19-21`, `apps/berth/src/views/widget/WidgetWindow.tsx`, `apps/berth/src/views/widget/WidgetWindow.test.tsx`

**Interfaces:**
- Consumes: C1 `Core::duplicate`, `Core::tile_frame`; C4 `TileMotion`, `glide::{start, End::Landed}`, `born_start`; lot B `RectTween`; lot A `Tween`, `EASE_BORN`, `DUR_BORN_MS`, `OUT_DEADLINE_MS`, `crate::motion::level`.
- Produces (Rust):
  - In `windows.rs`: `pub(crate) const TILE_LANDED_EVENT: &str = "berth://tile-landed";`, `pub(crate) const TILE_LEAVING_EVENT: &str = "berth://tile-leaving";` (emitted with `emit_to(tile_label(id), …, ())`); `enum Born { Plain, Fade, Flight(Rect) }`; `fn tile_url(id: InstanceId, born: &Born, theme: Option<&str>) -> String` → `index.html?view=widget&id=<id>` + `&born=fade` / `&born=flight` + `surface::theme_query(theme)`.
  - In `sync`, for a new tile: `match (pending.take_birth(id), level) { (Some(c), MotionLevel::Full) => Born::Flight(born_start(c, rect)), (Some(_), MotionLevel::Reduced) => Born::Fade, _ => Born::Plain }`. `Flight`: `create_tile` places the window on the start rectangle and does not show it, then `birth::wait(app, id, handle, start, rect)`.
  - `birth.rs`: `pub const FLIGHT_WAIT_MS: u64 = 400;` · `pub fn wait(app: &AppHandle, id: InstanceId, handle: WindowHandle, from: Rect, to: Rect)` (records it; a timer thread posts `land_now(id)` after `FLIGHT_WAIT_MS`) · `pub fn drawn(app: &AppHandle, id: InstanceId)` (if waiting: `berth_shell::show(handle)`, `berth_shell::set_layer` as `create_tile` does, `glide::start(…, RectTween::new(from, to, Tween::new(DUR_BORN_MS, EASE_BORN)), End::Landed)`) · `pub fn forget(id: InstanceId)` · `fn land_now(app, id)` (if still waiting: `windows::place(handle, to)`, show, emit `TILE_LANDED_EVENT`). `End::Landed` emits `TILE_LANDED_EVENT` once the glide arrives.
  - `leaving.rs`: `pub fn leave_delay(level: MotionLevel) -> Option<Duration>` (`Full`, `Reduced` → `Some(Duration::from_millis(OUT_DEADLINE_MS.into()))`, `None` → `None`) · `pub fn leave(app: &AppHandle, id: InstanceId, level: MotionLevel)` (stops a glide and a wait of `id`; with a delay: emit `TILE_LEAVING_EVENT`, then a timer posts the window's `destroy()`; without: `destroy()` now). `sync` removes the id from `Tiles` at once, so no restack or drag reaches a leaving tile.
  - Commands: `widget_duplicate(app, id: InstanceId) -> Result<InstanceId, Refusal>` → `app::intent(&app, |core| { let from = core.tile_frame(id).ok_or(Refusal::UnknownInstance)?.window; let new = core.duplicate(id)?; motion.expect_birth(new, (from.x + from.w / 2, from.y + from.h / 2)); Ok(new) })` (the copy flies from the original, as `Main.dc.html:343` does) · `tile_drawn(app, id: InstanceId)` → posts `birth::drawn`.
  - `tile.json`: `"windows": ["tile-*"]`, permissions `["allow-tile-drawn"]`. `tile-menu.json`: `"windows": ["menu"]`, permissions `["allow-widget-duplicate"]` (C6 and C7 add to it).
- Produces (TS): `intents.duplicate: (id: number) => invoke<number>("widget_duplicate", { id })`, `intents.tileDrawn: (id: number) => invoke<void>("tile_drawn", { id })`. In `WidgetWindow.tsx`: `export const TILE_LANDED_EVENT = "berth://tile-landed"`, `export const TILE_LEAVING_EVENT = "berth://tile-leaving"`, `export type Born = "fade" | "flight"`, `export function bornFromParams(params: URLSearchParams): Born | null`, and `WidgetWindow({ id, born }: { id: number; born?: Born | null | undefined })`. The frame `div` carries `data-born="fade"` from the first paint when `born === "fade"`, `data-born="halo"` after `TILE_LANDED_EVENT`, `data-leaving=""` after `TILE_LEAVING_EVENT`; the card container (`place` div) gets `className="berth-tile-place"`. With `born === "flight"` the view calls `intents.tileDrawn(id)` once both listeners are in place (the `listening` pattern of `MenuWindow.tsx:71-86`).
- CSS (`widget.css`, imported by `WidgetWindow.tsx`; mockup `Main.dc.html:28,31,33-34`):
  - `[data-born="fade"] .berth-tile-place { animation: berth-fade-in var(--dur-fade) ease-out both; }`
  - `[data-born="halo"] .berth-tile::after` — `content: ""; position: absolute; inset: 0; border-radius: inherit; pointer-events: none; animation: tile-halo var(--dur-halo) ease-out both;` with `@keyframes tile-halo { from { box-shadow: inset 0 0 0 2px var(--at-coral), inset 0 0 24px color-mix(in oklab, var(--at-coral) 40%, transparent); opacity: 1 } to { opacity: 0 } }`. The mockup's ring spreads 16 px outside the card (`Main.dc.html:31`); a tile window has at most 6/2/6/10 px around the card when opaque and none under glass (`crates/berth-core/src/layout/grid.rs:15,23-29`), so the halo is drawn inside the card.
  - `:root[data-motion="full"] [data-leaving] .berth-tile-place { animation: tile-leave 140ms ease-in both; transform-origin: 50% 50%; }` with `@keyframes tile-leave { to { opacity: 0; transform: scale(.96) } }`; `:root[data-motion="reduced"] [data-leaving] .berth-tile-place { animation: berth-fade-out var(--dur-fade) ease-in both; }`; `:root[data-motion="none"]` sets `animation: none` on the three.

- [ ] **Step 1: Write the failing tests.**
  - Rust (Windows): `a_flying_tile_says_so_in_its_url` (`tile_url(InstanceId(3), &Born::Flight(r), None) == "index.html?view=widget&id=3&born=flight"`; `&Born::Fade` → `…&born=fade`; `&Born::Plain` → `"index.html?view=widget&id=3"`; theme `Some("dark")` appends `&theme=dark`); `a_removed_tile_fades_for_160_ms_unless_motion_is_off` (`leave_delay(MotionLevel::Full) == Some(Duration::from_millis(160))`, same for `Reduced`, `None` → `None`).
  - Vitest `WidgetWindow.test.tsx` (listeners captured as in `MenuWindow.test.tsx`):
    - `a flying tile says it is drawn once it listens`: `born="flight"` → `["tile_drawn", { id: 3 }]` once, after both listeners resolve; without `born`, no `tile_drawn`.
    - `landing lights the accent halo`: firing `TILE_LANDED_EVENT` → the frame has `data-born="halo"`.
    - `a tile born under reduced motion fades in`: `born="fade"` → `data-born="fade"` on the first render.
    - `a leaving tile fades out`: firing `TILE_LEAVING_EVENT` → `data-leaving` present.
    - `bornFromParams reads fade and flight only`: `born=fade` → `"fade"`, `born=flight` → `"flight"`, `born=x` and none → `null`.
  - `widget.css.test.ts` (the sheet through `?inline`, as `ContextMenu.test.tsx:16`): the `full` leaving rule names `140ms` and the keyframes `scale(.96)`; the `reduced` leaving rule names `var(--dur-fade)` and no `scale(`; the halo rule names `var(--dur-halo)` and its keyframes `inset` and `var(--at-coral)`; a `[data-motion="none"]` rule sets `animation: none`.
- [ ] **Step 2: Run** `tools/win/berth-win cargo test -p berth windows` and `pnpm --filter @berth/app exec vitest run src/views/widget` — FAIL.
- [ ] **Step 3: Implement.** Register `widget_duplicate` and `tile_drawn` (handler, `generate_handler!`, `build.rs`, the capabilities above). `App.tsx`: `<WidgetWindow id={Number(params.get("id"))} born={bornFromParams(params)} />`. `create_tile` keeps its rule « hidden until it is a desktop tile at its place » (`windows.rs:156`) and, for `Flight`, stays hidden after it.
- [ ] **Step 4: Run** `tools/win/berth-win cargo test -p berth` (with `every_registered_command_is_allowed_and_granted`), `pnpm --filter @berth/app test`, `pnpm -r exec tsc --noEmit`, `pnpm exec eslint .`, `tools/check.sh` — PASS.
- [ ] **Step 5: Commit** `feat: fly a new tile in and fade a removed one out`.

### Task C6: The gallery rises from the dock

**Files:**
- Create: `apps/berth/src-tauri/src/gallery.rs` (module root: state, open, show, close, add), `apps/berth/src-tauri/src/gallery/place.rs` (pure), `apps/berth/src-tauri/src/gallery/window.rs` (create), `apps/berth/src-tauri/src/commands/gallery.rs`, `apps/berth/src-tauri/capabilities/gallery.json`, `apps/berth/src/views/gallery/GalleryWindow.tsx`, `apps/berth/src/views/gallery/Gallery.tsx`, `apps/berth/src/views/gallery/gallery.css`, `apps/berth/src/views/gallery/GalleryWindow.test.tsx`, `apps/berth/src/views/gallery/gallery.css.test.ts`
- Modify: `apps/berth/src-tauri/src/main.rs` (`mod gallery;`, handlers), `apps/berth/src-tauri/src/app.rs` (`app.manage(GalleryState::default())`), `apps/berth/src-tauri/build.rs`, `apps/berth/src-tauri/src/popup.rs` (`follow_all` dresses `gallery::LABEL` too), `apps/berth/src-tauri/src/commands/mod.rs` (`pub mod gallery;`), capabilities `tile-menu.json` (+ `allow-open-widget-gallery`), `panel.json` (+ `allow-open-widget-gallery`), `settings.json` (+ `allow-open-widget-gallery`), `apps/berth/src/App.tsx` (route `view=gallery`), `apps/berth/src/lib/ipc.ts`, `apps/berth/src/views/bar/menus/BerthMenu.tsx` (+ `monitor` prop, new row), `apps/berth/src/views/panel/content.tsx:95` (passes `monitor={opening.monitor}`), `apps/berth/src/views/panel/PanelMenus.test.tsx`, `apps/berth/src/views/settings/pages/Widgets.tsx:7,36` (drops `AddWidget`), `apps/berth/src/views/settings/pages/Widgets.test.tsx:71-90` (drops `add buttons send widget_add; …`), `apps/berth/src/views/settings/pages/pages.css` (drops `.berth-add-row`, `.berth-add-sizes`)
- Delete: `apps/berth/src/views/settings/pages/AddWidget.tsx`

**Interfaces:**
- Consumes: C1 `Core::add_on`, `Core::gallery_anchor`, `Core::tile_frame`; C4 `TileMotion::expect_birth`; C5 the flight; `menu::{margin, CardSize}`; lot A `popup::{shown, leave}`, `usePopupMotion("rise", …)`.
- Produces (Rust):
  - `#[derive(Debug, Clone, PartialEq, Eq, Deserialize)] #[serde(tag = "kind", rename_all = "camelCase")] pub enum GalleryAt { Tile { id: InstanceId }, Monitor { id: MonitorId } }` — the tile's screen, or a bar's screen; no `at` means the screen under the centre of the calling window (`berth_shell::monitor_at`), which is how Réglages asks.
  - `pub const LABEL: &str = "gallery";` window `index.html?view=gallery&count=<n>` + theme query; built like the menu window (`menu.rs:76-104`: transparent, no decorations, no shadow, always on top, skip taskbar, created hidden; shown focused; losing the focus to another program → `popup::leave`), dressed by `popup::follow`.
  - `pub const GALLERY_EVENT: &str = "berth://gallery";` payload `{ "count": n }` (a new opening on an existing window).
  - `gallery/place.rs`: `pub const DOCK_GAP: f64 = 16.0;` (gallery bottom 812, dock top 828, `Main.dc.html:148,190`) · `pub fn gallery_rect(anchor: &GalleryAnchor, card: CardSize, glass: bool) -> (i32, i32, i32, i32)` — window = card + `menu::margin(glass)` at `anchor.dpi_scale`; the card's bottom at `anchor.bottom − round(16 × dpi)`; the card centred on `anchor.center_x`; the window kept inside `anchor.work` (`max` last, as `menu/place.rs:75-78`) · `#[derive(Debug, Clone, Copy, PartialEq, Deserialize)] pub struct CardRect { pub x: f64, pub y: f64, pub width: f64, pub height: f64 }` · `pub fn card_center(window_origin: (i32, i32), card: CardRect, dpi: f64) -> (i32, i32)` = `(origin.0 + round((x + width / 2) × dpi), origin.1 + round((y + height / 2) × dpi))`.
  - Commands (`commands/gallery.rs`): `open_widget_gallery(app, window: tauri::WebviewWindow, at: Option<GalleryAt>) -> Result<(), Refusal>` (`Tile` not shown → `UnknownInstance`; resolves the monitor, then posts `gallery::open(app, monitor)`, which records the foreground window as `menu::open` does and bumps `count`) · `show_gallery(app, count: u32, card: CardSize)` (latest count only: `gallery_rect`, place, show, focus, then `popup::shown(app, LABEL, Some(count), (anchor.center_x, anchor.bottom), rect)`) · `close_gallery(app)` (`popup::leave(app, LABEL)`, then gives the foreground back to the recorded window as `menu::close` does) · `gallery_add(app, kind: String, card: CardRect) -> Result<InstanceId, Refusal>` (`WidgetKind::parse` → `BadKind`; centre = `card_center(gallery window outer position, card, its monitor's dpi)`; `app::intent(&app, |core| { let id = core.add_on(kind, Size::Small, &monitor)?; motion.expect_birth(id, centre); Ok(id) })`; on success posts `close_gallery`).
  - `gallery.json`: `"windows": ["gallery"]`, permissions `core:event:allow-listen`, `core:event:allow-unlisten`, `allow-get-snapshot`, `allow-popup-glass`, `allow-popup-out-done`, `allow-show-gallery`, `allow-close-gallery`, `allow-gallery-add`.
- Produces (TS, `ipc.ts`): `export type GalleryAt = { kind: "tile"; id: number } | { kind: "monitor"; id: string }`; `export interface CardRect { x: number; y: number; width: number; height: number }`; `openWidgetGallery: (at?: GalleryAt) => invoke<void>("open_widget_gallery", at ? { at } : {})`; `showGallery: (count: number, card: CardSize) => invoke<void>("show_gallery", { count, card })`; `closeGallery: () => invoke<void>("close_gallery")`; `galleryAdd: (kind: WidgetKind, card: CardRect) => invoke<number>("gallery_add", { kind, card })`. **Lot E calls `intents.openWidgetGallery()` from Réglages › Widgets** (granted to `settings` here).
- View (`Main.dc.html:148-160`): `.berth-gallery` card 660 px wide, padding `16px 18px`, radius 18, gap 12, on the popup glass like every `.berth-panel`; header row with « Ajouter un widget » (14 px, 600) and « Il se place sur la première case libre » (12 px, `--at-ink2`); a grid of 4 columns, gap 12, one card per `registry` manifest (radius 14, `--at-pane`, 1 px `--at-line`, padding 12, min-height 136, gap 6): `manifest.name` (13 px, 600), `manifest.description` (12 px, `--at-ink2`, `flex: 1`), button « Ajouter » (30 px, radius 8, `--at-coral` on `--at-coral-ink`, 12 px 600). A refused add (`noRoom`) writes « Pas de place sur cet écran » under that card's description (`role="status"`) and keeps the gallery open. The first « Ajouter » takes the focus at each opening; Escape → `closeGallery`. `GalleryWindow` uses `usePopupMotion("rise", cardRef)`, spreads `frameProps` on its frame, calls `reset()` on a new opening and `showGallery` once `listening`. CSS overrides of lot A's rise for this card only: under `[data-motion="full"]`, phase `in` → `animation-duration: var(--dur-rise)` (spec: 260 ms; lot A's rise uses `--dur-pop`), `transform-origin: 50% 100%`; phase `out` → `animation-duration: 160ms` (spec: « ferme la galerie (160 ms) », within lot A's 160 ms deadline). `reduced` and `none` are lot A's.
- Berth bar menu: « Ajouter un widget… » right after « Réglages de Berth… » (spec: « nouvelle entrée après les Réglages »), `openThenClose("open_widget_gallery", () => intents.openWidgetGallery({ kind: "monitor", id: monitor }))` (`BerthMenu.tsx:48-55`).

- [ ] **Step 1: Write the failing tests.**
  - Rust (`gallery/place.rs`, Windows): `the_gallery_stands_16_px_above_the_dock_centred_on_it` (anchor `center_x 960, bottom 1012, work {0, 0, 1920, 1080}, dpi 1.0`, card 660 × 350: `glass: false` → `(622, 646, 676, 378)`; `glass: true` → `(630, 646, 660, 350)`); `at_125_percent_the_gap_scales` (dpi 1.25, card 660 × 350, glass → `(548, 554, 825, 438)`: width `round(825)`, card bottom `1012 − 20 = 992`, height `round(437.5) = 438`); `a_gallery_near_the_left_edge_stays_on_the_screen` (`center_x 100`, glass → x `0`); `the_card_centre_is_in_screen_pixels` (`card_center((1000, 500), CardRect { x: 18.0, y: 50.0, width: 147.0, height: 136.0 }, 1.25) == (1114, 648)`); `gallery_at_reads_its_two_forms` (`{"kind":"tile","id":3}` → `Tile { id: InstanceId(3) }`; `{"kind":"monitor","id":"DISPLAY1"}` → `Monitor { id: MonitorId("DISPLAY1".into()) }`).
  - Vitest `GalleryWindow.test.tsx`: `lists one card per widget with its name, description and Ajouter` (8 cards, names in registry order, 8 « Ajouter » buttons); `shows itself once it listens, with the card's size` (`["show_gallery", { count: 0, card: { width, height } }]` after the listeners); `Ajouter sends gallery_add with the kind and the card's rectangle` (`["gallery_add", { kind: "weather", card: { x, y, width, height } }]` from that card's `getBoundingClientRect`); `a refusal shows « Pas de place sur cet écran » on that card and keeps the gallery` (no `close_gallery`); `Escape closes the gallery` (`close_gallery`); `a new opening event redraws and shows again with its count`.
  - `gallery.css.test.ts`: a `[data-motion="full"]` rule for `.berth-gallery` in phase `in` names `var(--dur-rise)` and `50% 100%`; in phase `out` it names `160ms`; no rule under `[data-motion="reduced"]` contains `scale(`.
  - `PanelMenus.test.tsx`: `Berth menu lists Rechercher with Alt Espace, and no window switcher` → items `["À propos de Berth", "Réglages de Berth…", "Ajouter un widget…", "RechercherAlt Espace", "Ouvrir la Corbeille", "Vider la Corbeille…", "VerrouillerWin L", "Mettre en veille", "Redémarrer…", "Éteindre…", "Quitter Berth"]`; the update test's `slice(0, 4)` becomes `slice(0, 5)` with « Ajouter un widget… » third; new `Ajouter un widget… opens the gallery on the bar's screen before closing` (`["open_widget_gallery", { at: { kind: "monitor", id: <the opening's monitor> } }]`, then the panel closes, with the order assertion of `Réglages and Rechercher open before the panel gives the foreground back`).
  - `Widgets.test.tsx`: `the page has no add buttons any more` (`queryByRole("group", { name: "Horloge" })` is `null`; no button « Petite »).
  - `ipc` shape (beside the existing `invoke` mock tests of `ipc.ts`): `openWidgetGallery()` → `["open_widget_gallery", {}]`; `openWidgetGallery({ kind: "tile", id: 7 })` → `["open_widget_gallery", { at: { kind: "tile", id: 7 } }]`.
- [ ] **Step 2: Run** `tools/win/berth-win cargo test -p berth gallery` and `pnpm --filter @berth/app exec vitest run src/views/gallery src/views/panel src/views/settings src/lib` — FAIL.
- [ ] **Step 3: Implement.** Commands registered (`generate_handler!`, `build.rs`) and granted as listed. `content.tsx` passes the monitor. Delete `AddWidget.tsx`; `tools/render/settings.cjs:85` keeps its harmless `widget_add` mock. Until lot E, Réglages › Widgets has no add button: the tile menu and the Berth menu reach the gallery.
- [ ] **Step 4: Run** `tools/win/berth-win cargo test -p berth`, `pnpm --filter @berth/app test`, tsc, eslint, `pnpm format:check`, `tools/check.sh` — PASS.
- [ ] **Step 5: Commit** `feat: add widgets from a gallery that rises from the dock`.

### Task C7: The tile menu, rebuilt around the widget

**Files:**
- Create: `apps/berth/src/views/menu/sizes.ts`, `apps/berth/src/views/menu/MenuHeader.tsx`, `apps/berth/src/views/menu/SizeSegment.tsx`, `apps/berth/src/views/menu/MenuSwitch.tsx`, `apps/berth/src/views/menu/OwnSection.tsx`, `apps/berth/src/views/menu/ownEntries.ts`, `apps/berth/src/views/menu/ownEntries.test.ts`
- Rewrite: `apps/berth/src/views/menu/ContextMenu.tsx`, `apps/berth/src/views/menu/ContextMenu.test.tsx`, the tile rules of `apps/berth/src/views/menu/menu.css` (`:69-118`; the dock menu's rules stay)
- Modify: `apps/berth/src/views/menu/MenuWindow.tsx:30-36` (`menuOf` passes `snapshot`), `apps/berth/src/views/menu/MenuWindow.test.tsx:104` (`tile menu still shows its six rows` → `the tile menu draws its header, sizes and rows`), `apps/berth/src-tauri/capabilities/tile-menu.json` (+ `allow-set-lol-queue`; `allow-set-bar-widgets`, `allow-media-command`, `allow-open-settings`, `allow-widget-resize`, `allow-widget-remove`, `allow-set-locked` already reach `menu` through `default.json`)

**Interfaces:**
- Consumes: C2 manifest fields, `MenuEntry`, `MenuIntent`, `SIZE_LABELS`; C5 `intents.duplicate`; C6 `intents.openWidgetGallery`; existing `intents.resize`, `setLocked`, `remove`, `mediaCommand`, `setLolQueue`, `setBarWidgets`, `openSettings`, `closeMenu`; `rows.ts` `send`, `close`, `next`.
- Produces:
  - `sizes.ts`: `export const NO_ROOM = "Pas de place sur cet écran"`; `export function offeredSizes(kind: WidgetKind, current: WidgetSize): WidgetSize[]` (the manifest's sizes in `small, wide, large` order; an unknown kind offers only `current`). Shared with the pill (C8).
  - `MenuHeader({ glyph, name, line }: { glyph?: string | undefined; name: string; line: string })` — `role="none"`, padding `8px 8px 10px`, gap 10: a 32 × 32 chip (radius 9, `--at-raise`) with a 16 px SVG (`viewBox="0 0 24 24"`, `fill="none"`, `stroke="currentColor"`, `stroke-width="1.8"`, round caps and joins, `aria-hidden`), then the name (13 px, 600) over the line (12 px, `--at-ink2`). **Lot D renders it in the bar widget menu.**
  - `MenuSwitch({ on }: { on: boolean })` — `aria-hidden`; 32 × 18 track, radius 9, 14 px white knob at `left` 2 (off) / 16 (on), on = `--at-coral`, off = R5's off track; knob `transition: left 180ms var(--ease-pop)` only under `[data-motion="full"]`.
  - `ownEntries.ts`: `export function ownEntries(manifest: WidgetManifest, snapshot: Snapshot): MenuEntry[]` — `manifest.menu?.(snapshot) ?? []`, then, when `manifest.Bar` exists, `{ type: "toggle", label: "Afficher dans la barre", on, run: { intent: "setBarWidgets", kinds } }` with `on = barWidgets.includes(kind)`; `kinds` = `barWidgets` without `kind` when on, else `[...barWidgets, kind]` (spec: « ajouté en dernier ») · `export function runMenuIntent(run: MenuIntent): Promise<unknown>` — `mediaCommand` → `intents.mediaCommand(action)`; `setLolQueue` → `intents.setLolQueue(queue)`; `openSettings` → `intents.openSettings(page)` (**the one call lot E changes to `{ highlight: true }`**); `setBarWidgets` → `intents.setBarWidgets(kinds)`.
  - `ContextMenu({ tile, snapshot }: { tile: TileView; snapshot: Snapshot })`.
- Menu, top to bottom (`Widgets.dc.html:46-72`, `Main.dc.html:164-176`): the card `.berth-menu.berth-tile-menu` has `width: max-content; min-width: 268px; max-width: 280px`, padding 6, gap 2; tile-menu rows are 34 px (`.berth-tile-menu .berth-mi { height: 34px }`), radius 8; glass and entrance as every `.berth-menu` (R2, lot A).
  1. `MenuHeader` with `manifest.glyph`, `manifest.name`, `manifest.source(snapshot)`; an unknown kind: no glyph, name = the kind, line « Widget indisponible ».
  2. `SizeSegment`: `role="group"` named « Taille », one `menuitemradio` per `offeredSizes` labelled with `SIZE_LABELS`, `aria-checked` on the tile's size, `aria-disabled` + `title={NO_ROOM}` when not in `canGrow`, roving `tabIndex` (as `ContextMenu.tsx:29-32` today); segment `display: flex; gap: 2px; padding: 3px; margin: 0 4px 6px; border-radius: 10px; background: var(--at-well)`; buttons `flex: 1`, 30 px, radius 8, 12 px 600, checked filled `--at-coral` with `--at-coral-ink`. A choice sends `widget_resize` (only when it differs) and closes.
  3. `OwnSection` (class `berth-own`), only with entries: `margin: 0 4px 2px; padding: 4px; border-radius: 10px; background: color-mix(in oklab, var(--at-coral) 8%, transparent); border: 1px solid color-mix(in oklab, var(--at-coral) 20%, transparent)`. `action` → `menuitem` with the hint right-aligned (12 px, `--at-ink2`), `aria-disabled` when `disabled`; sends through `runMenuIntent` and closes (an `openSettings` run is sent first and the menu closes when it resolves, as `BerthMenu.tsx:48-55`, so the settings window comes forward). `toggle` → `menuitemcheckbox` `aria-checked={on}` with `MenuSwitch`; sends, stays open. `choice` → a 38 px row (`role="none"`): the label left, then `role="group"` named after the label with one `menuitemradio` per option (26 px, padding `0 12px`, radius 7, 12 px 600, checked filled accent), inside a 3 px `--at-well` track of radius 9; sends, stays open.
  4. « Réglages de {manifest.name}… » only with `settingsPage`: `runMenuIntent({ intent: "openSettings", page: settingsPage })`, open then close.
  5. « Dupliquer »: `intents.duplicate(tile.id)`, then close (a refusal is logged by `send`).
  6. « Ajouter un widget… »: `intents.openWidgetGallery({ kind: "tile", id: tile.id })`, open then close.
  7. `berth-rule`; « Verrouiller la disposition »: `menuitemcheckbox` `aria-checked={locked}` with `MenuSwitch`; sends `set_locked(!locked)`; stays open. The label no longer flips to « Déverrouiller la disposition ».
  8. `berth-rule`; « Retirer ce widget »: `menuitem` with `data-tone="danger"` (`.berth-mi[data-tone="danger"] { color: var(--danger-text); }`, kept under hover), `aria-disabled={locked}`; sends `widget_remove` and closes.
  No « Quitter Berth », no « Réglages… ».
- Keyboard: ↑/↓ walk every enabled `menuitem`, every `menuitemcheckbox` and each segment's roving `menuitemradio[tabindex="0"]`; ←/→ move only within the focused radio's own `[role="group"]` (and update that group's roving stop); Enter/Space activate; Escape closes. The focus starts on the size segment.

- [ ] **Step 1: Write the failing tests.**
  - `ownEntries.test.ts`: `a widget with a bar view gets « Afficher dans la barre » last` (system with `barWidgets: ["music"]` → last entry a toggle, off, `kinds: ["music", "system"]`; with `["system", "music"]` → on, `kinds: ["music"]`); `a widget without a bar view gets no bar toggle` (weather); `music keeps its three rows before the toggle`; `runMenuIntent sends each intent with the command's own arguments` (`["media_command", { action: "next" }]`, `["set_lol_queue", { queue: "flex" }]`, `["open_settings", { page: "aircraft" }]`, `["set_bar_widgets", { kinds: ["music"] }]`).
  - `ContextMenu.test.tsx` (fixture snapshot with overrides; real `manifestFor`):
    1. `the header shows the widget's icon, name and source line`: weather with Bruxelles → text « Météo » and « Bruxelles · Open-Meteo »; the header's `path` has `d` equal to `manifestFor("weather")!.glyph`.
    2. `the sizes read 1×1, 2×1, 2×2 and the current one is checked`.
    3. `a size without room is disabled and says « Pas de place sur cet écran »` (and sends nothing).
    4. `only the declared sizes are offered`: system → `["1×1", "2×1"]`.
    5. `choosing a size sends widget_resize, then closes`: `["widget_resize", { id: 7, size: "wide" }]` then `close_menu`.
    6. `the weather section changes the city`: menuitem « Changer de ville… » shows « Bruxelles »; click → `["open_settings", { page: "weather" }]`, then `close_menu` once it resolves.
    7. `the music section follows the player`: playing → menuitems « Pause », « Piste suivante », « Piste précédente » and checkbox « Afficher dans la barre »; « Pause » → `["media_command", { action: "playPause" }]`; not playing → « Lecture »; `media: null` → the three `aria-disabled="true"` and silent.
    8. `the League section switches the queue in the row`: group « File » with radios « Solo » / « Flex »; « Flex » → `["set_lol_queue", { queue: "flex" }]` and no `close_menu`.
    9. `« Afficher dans la barre » toggles the kind, added last, and the menu stays`: system with `["music"]` → `["set_bar_widgets", { kinds: ["music", "system"] }]`, no `close_menu`.
    10. `the accent-washed section appears only for a widget that has one`: weather has `.berth-own`; clock and calendar have none and no row starting « Réglages de ».
    11. `« Réglages de Avions… » opens the aircraft page`: `["open_settings", { page: "aircraft" }]`.
    12. `Dupliquer sends widget_duplicate with the tile id, then closes`.
    13. `Ajouter un widget… opens the gallery on the tile's screen before closing`: `["open_widget_gallery", { at: { kind: "tile", id: 7 } }]` before `close_menu`.
    14. `the lock is a checkbox with a switch`: `menuitemcheckbox` « Verrouiller la disposition », `aria-checked` follows `locked`; click → `["set_locked", { locked: true }]`, no `close_menu`; no text « Déverrouiller ».
    15. `Retirer ce widget is a danger row, disabled while locked`: `data-tone="danger"`; locked → `aria-disabled="true"`, no `widget_remove`.
    16. `no « Quitter Berth » and no « Réglages… »`.
    17. `↑ ↓ walk the rows, ← → stay inside a segment, Escape closes`: a League tile; ↓ from the size segment reaches the « File » group's stop; → on the last size stays in « Taille »; Escape → `close_menu`.
    18. `an unknown kind shows its kind and only its current size`.
    19. CSS (`menu.css?inline`): `.berth-tile-menu` has `min-width: 268px` and `max-width: 280px`; `.berth-own` has `color-mix(in oklab, var(--at-coral) 8%, transparent)` and `20%`; `.berth-mi[data-tone="danger"]` uses `var(--danger-text)`; no `272px` remains.
  - `MenuWindow.test.tsx`: `the tile menu draws its header, sizes and rows` (the fixture's clock tile: header « Horloge » / « Heure de ce PC », menuitems `["Dupliquer", "Ajouter un widget…", "Retirer ce widget"]`, one `menuitemcheckbox`).
- [ ] **Step 2: Run** `pnpm --filter @berth/app exec vitest run src/views/menu` — FAIL.
- [ ] **Step 3: Implement.** Drop the « Petite / Large / Grande » segment and its width comment (`menu.css:69-77`). `ContextMenu.tsx` composes the parts and stays under 200 lines.
- [ ] **Step 4: Run** `pnpm --filter @berth/app test`, tsc, eslint, `pnpm format:check`, `tools/win/berth-win cargo test -p berth allow_list` — PASS.
- [ ] **Step 5: Commit** `feat: rebuild the tile menu around the widget`.

### Task C8: The size pill on hover

**Files:**
- Create: `apps/berth/src-tauri/src/pill.rs` (module root: state, timer, pointer reports, show, hide, follow), `apps/berth/src-tauri/src/pill/hover.rs` (pure), `apps/berth/src-tauri/src/pill/place.rs` (pure), `apps/berth/src-tauri/src/pill/window.rs`, `apps/berth/src-tauri/src/commands/pill.rs`, `apps/berth/src-tauri/capabilities/pill.json`, `apps/berth/src/views/pill/SizePillWindow.tsx`, `apps/berth/src/views/pill/pill.css`, `apps/berth/src/views/pill/SizePillWindow.test.tsx`
- Modify: `apps/berth/src-tauri/src/main.rs`, `apps/berth/src-tauri/build.rs`, `apps/berth/src-tauri/src/app.rs` (`app.manage(PillState::default())`), `apps/berth/src-tauri/src/popup.rs` (`follow_all` dresses `pill::LABEL`), `apps/berth/src-tauri/src/windows/glide.rs` (each frame calls `pill::follow(app, id)`), `apps/berth/src-tauri/src/windows/leaving.rs` (`pill::forget_tile(app, id)`), `apps/berth/src-tauri/src/drag.rs` (`grab` posts `pill::dismiss`), `apps/berth/src-tauri/src/menu.rs:53-64` (`open` on a `Tile` target calls `pill::dismiss`), `apps/berth/src-tauri/src/commands/widgets.rs:51-58` (`set_locked(true)` posts `pill::dismiss`), `apps/berth/src-tauri/capabilities/tile.json` (+ `allow-size-pill-hover`), `apps/berth/src/App.tsx` (route `view=pill`), `apps/berth/src/lib/ipc.ts`, `apps/berth/src/views/widget/WidgetWindow.tsx` (+ test)

**Interfaces:**
- Consumes: C1 `Core::tile_frame`; C7 `NO_ROOM`, `offeredSizes`; C2 `SIZE_LABELS`; `menu::CardSize`; existing `widget_resize`.
- Produces (Rust):
  - `pill/hover.rs`: `pub const SHOW_DELAY_MS: u64 = 300;` `pub const LEAVE_GRACE_MS: u64 = 250;` · `#[derive(Debug, Default)] pub struct Hover { … }` · `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum Act { Show(InstanceId), Hide, Nothing }` · `pub fn tile(&mut self, id: InstanceId, over: bool, now_ms: u64)` (a leave for a tile the pointer is not over is ignored: two reports may cross) · `pub fn pill(&mut self, over: bool, now_ms: u64)` · `pub fn dismiss(&mut self) -> bool` (forgets the hover; true when the pill was shown) · `pub fn deadline(&self) -> Option<u64>` · `pub fn tick(&mut self, now_ms: u64, locked: bool) -> Act` · `pub fn shown(&self) -> Option<InstanceId>`.
  - `pill/place.rs`: `pub const OVERHANG: f64 = 14.0;` (`Main.dc.html:73`, `bottom: -14px`) · `pub fn pill_rect(tile: Rect, card: CardSize, dpi: f64) -> (i32, i32, i32, i32)` — `w = round(card.width × dpi)`, `h = round(card.height × dpi)`, `x = tile.x + (tile.w − w) / 2` (integer division), `y = tile.y + tile.h + round(14 × dpi) − h`. The pill is chrome like the menus: it follows the screen's scale, not the widget scale.
  - `pill/window.rs`: `pub const LABEL: &str = "pill";` built like `preview/window.rs:25-55` (owner `bar::owner`, transparent, no decorations, no shadow, not resizable, always on top, skip taskbar, `focused(false)`, `visible(false)`, then `berth_shell::set_no_activate(handle, true)` and `popup::follow`); URL `index.html?view=pill&id=<id>&count=<n>` + theme query; never `set_focus`.
  - `pill.rs`: `pub const PILL_EVENT: &str = "berth://size-pill";` payload `{ id, count }` · `#[derive(Default)] pub struct PillState(Mutex<…>)` (the `Hover`, the opening count, the last card) · `pub fn tile_hover(app, id, over)`, `pub fn pill_pointer(app, over)` (record with the ms since a module `Instant`, then re-arm the timer) · `pub fn dismiss(app)` (hide now) · `pub fn show(app, id, count, card)` (only when `shown() == Some(id)` and `count` is the latest: `pill_rect(frame.tile, card, frame.dpi_scale)` from `core.tile_frame(id)`, `windows::place`, `berth_shell::show`) · `pub fn follow(app, id)` (re-places a shown pill of `id` from the glide's current rectangle, shrunk by the same margin as `tile_frame`) · `pub fn forget_tile(app, id)`. Timer: one `size-pill` thread, started on first use, receives new deadlines through an `mpsc::Sender<u64>`, waits with `recv_timeout` until the earliest, then posts `tick` to the main thread; `tick` reads `core.settings().locked` (lock released before any window call); `Act::Show(id)` creates the window the first time, else emits `PILL_EVENT`; `Act::Hide` → `berth_shell::hide`.
  - Commands (`commands/pill.rs`): `size_pill_hover(app, id: InstanceId, over: bool)`, `size_pill_pointer(app, over: bool)`, `show_size_pill(app, id: InstanceId, count: u32, card: CardSize)`.
  - `pill.json`: `"windows": ["pill"]`, permissions `core:event:allow-listen`, `core:event:allow-unlisten`, `allow-get-snapshot`, `allow-popup-glass`, `allow-widget-resize`, `allow-show-size-pill`, `allow-size-pill-pointer`.
- Produces (TS): `intents.sizePillHover: (id: number, over: boolean) => invoke<void>("size_pill_hover", { id, over })`, `intents.sizePillPointer: (over: boolean) => invoke<void>("size_pill_pointer", { over })`, `intents.showSizePill: (id: number, count: number, card: CardSize) => invoke<void>("show_size_pill", { id, count, card })`; `export const PILL_EVENT = "berth://size-pill"`; `SizePillWindow({ id, count }: { id: number; count: number })`. The tile frame sends `sizePillHover(id, true)` on `pointerenter` and `sizePillHover(id, false)` on `pointerleave`.
- View (`Main.dc.html:73-77`): `.berth-pill` card at (0, 0): `display: flex; gap: 2px; padding: 3px; box-sizing: border-box; border: 1px solid var(--at-line2); border-radius: 10px; background: var(--at-raise)`; one `button` per offered size, 40 × 24, radius 7, 11 px 600, text `SIZE_LABELS[size]`, `aria-label` « Taille 1×1 » (etc.), `aria-pressed` on the tile's size (filled `--at-coral` / `--at-coral-ink`), `aria-disabled="true"` and `title="Pas de place sur cet écran"` without room, `tabIndex={-1}`, `onMouseDown` → `preventDefault()`. Three sizes measure 132 px (6 + 3 × 40 + 2 × 2 + 2), the mockup's width. A click on another size with room sends `widget_resize`; the pill stays. Under `data-glass="on"`: the tiles' fill, radius `var(--glass-radius)`. Entrance at each opening (the card remounts with `key={count}`): under `full` → `pill-in 150ms ease-out both` from `opacity: 0; transform: translateY(4px)`; under `reduced` → `berth-fade-in 150ms ease-out both`; under `none` → none. Pointer enter/leave on the card → `sizePillPointer(true / false)`. It shows itself (`showSizePill`) once its listener stands, with the measured card.

- [ ] **Step 1: Write the failing tests.**
  - Rust `pill/hover.rs` (Windows, pure):
    - `the_pill_shows_300_ms_after_the_pointer_enters_a_tile`: `tile(1, true, 1000)`; `deadline() == Some(1300)`; `tick(1299, false) == Nothing`; `tick(1300, false) == Show(1)`; `shown() == Some(1)`.
    - `leaving_before_300_ms_shows_nothing`: `tile(1, true, 0)`; `tile(1, false, 200)`; `deadline() == None`; `tick(300, false) == Nothing`.
    - `the_pill_hides_250_ms_after_leaving_tile_and_pill`: shown on 1; `tile(1, false, 2000)`; `deadline() == Some(2250)`; `tick(2249, false) == Nothing`; `tick(2250, false) == Hide`.
    - `moving_from_the_tile_onto_the_pill_keeps_it`: shown on 1; `tile(1, false, 2000)`; `pill(true, 2100)`; `tick(2250, false) == Nothing`; `pill(false, 2400)`; `tick(2650, false) == Hide`.
    - `moving_to_another_tile_hides_then_shows_there`: shown on 1; `tile(1, false, 0)`; `tile(2, true, 50)`; `tick(250, false) == Hide`; `tick(350, false) == Show(2)`.
    - `a_locked_layout_never_shows_the_pill`: `tile(1, true, 0)`; `tick(300, true) == Nothing`; `shown() == None`.
    - `dismiss_hides_and_needs_a_new_entry`: shown on 1; `dismiss() == true`; `tick(10_000, false) == Nothing`; `tile(1, true, 20_000)`; `tick(20_300, false) == Show(1)`.
    - `a_late_leave_from_another_tile_is_ignored`: `tile(2, true, 0)`; `tile(1, false, 10)`; `tick(300, false) == Show(2)`.
  - Rust `pill/place.rs`: `the_pill_straddles_the_tile_s_bottom_edge` (`tile {100, 100, 142, 150}`, card 132 × 32, dpi 1.0 → `(105, 232, 132, 32)`); `at_150_percent_the_overhang_scales` (`tile {0, 0, 213, 225}`, card 132 × 32, dpi 1.5 → `(7, 198, 198, 48)`).
  - Vitest `SizePillWindow.test.tsx`: `offers the widget's sizes as 1×1, 2×1, 2×2 with the current one pressed`; `a size without room is disabled with « Pas de place sur cet écran » and sends nothing`; `a click resizes and the pill stays` (`["widget_resize", { id: 3, size: "large" }]`, no other command); `shows itself once it listens, with its card's size` (`["show_size_pill", { id: 3, count: 0, card: { width, height } }]`); `a new opening event redraws for that tile and count`; `the pointer on the pill is reported` (`["size_pill_pointer", { over: true }]`, then `{ over: false }`); `its buttons never take the focus` (each `tabindex="-1"`; `fireEvent.mouseDown` returns `false`, i.e. default prevented); CSS text: `.berth-pill` has `border-radius: 10px` and `var(--at-raise)`; the `full` entrance names `150ms` and `translateY(4px)`; no `[data-motion="reduced"]` rule contains `translateY`.
  - Vitest `WidgetWindow.test.tsx`: `the pointer entering and leaving the tile is reported for the pill` (`["size_pill_hover", { id: 3, over: true }]`, then `over: false`).
- [ ] **Step 2: Run** `tools/win/berth-win cargo test -p berth pill` and `pnpm --filter @berth/app exec vitest run src/views/pill src/views/widget` — FAIL.
- [ ] **Step 3: Implement.** `pill.rs`'s `//!` says: a window of its own because it overhangs the tile (spec lot C point 1); never activated (spec « À éviter absolument »); the keyboard keeps the right-click menu. Registrations as listed.
- [ ] **Step 4: Run** `tools/win/berth-win cargo test -p berth`, clippy, `pnpm --filter @berth/app test`, tsc, eslint, `pnpm format:check`, `tools/check.sh` — PASS.
- [ ] **Step 5: Commit** `feat: show the tile sizes in a pill on hover`.

### Task C9: Docs and ADR

**Files:**
- Create: `docs/adr/0018-widget-menus-and-size-pill.md` (if 0018 is taken when this task runs, take the next free number and use it in every file of this task)
- Modify: `apps/berth/README.md` (windows `pill`, `gallery`; commands `widget_duplicate`, `tile_drawn`, `open_widget_gallery`, `show_gallery`, `close_gallery`, `gallery_add`, `size_pill_hover`, `size_pill_pointer`, `show_size_pill`; tile glides, births and removals in `windows/`), `AGENTS.md` (the next ADR number; the repo map's « React views » line gains pill and gallery), `apps/berth/AGENTS.md` (capabilities `tile.json`, `tile-menu.json`, `gallery.json`, `pill.json`), `crates/berth-core/README.md` (`add_on`, `duplicate`, `tile_frame`, `gallery_anchor`). `CHANGELOG.md` is not edited (`pnpm release-version` writes it).

- [ ] **Step 1:** ADR (context, decision, consequences). Decision: the pill is a separate `WS_EX_NOACTIVATE` window shown without activation; tile motion moves the tile windows frame by frame while the view draws the final size at once; a born tile waits for its view up to 400 ms; a removed tile fades 140 ms and its window is destroyed at 160 ms; the halo is drawn inside the card (no room outside a tile window); own menu entries name existing intents only; toggles and the League choice keep the menu open, actions close it. Consequences: a glass tile shows its blur rectangle during a shrink and a removal fade (lot A's ADR 0004 measurement applies); WebView2 resizes at every frame of a resize or a flight, judged on the bench.
- [ ] **Step 2:** `pnpm format:check`, `pnpm exec typedoc`, `cargo doc -p berth-core --no-deps` — PASS.
- [ ] **Step 3: Commit** `docs: record the widget menus, the size pill and the tile motion`.

### Task C10: Bench (controller only)

- [ ] Warn the owner, then a debug build on the bench (`tools/win/berth-win tauri build --debug`, `run`), Motion « Comme Windows » with Windows' animations on, Transparence 0 and 50, both themes:
  1. Hover a tile: the pill appears after about 300 ms, half outside the bottom edge; Notepad in front keeps its caret while the pointer hovers a visible part of a tile (Review Focus 1); moving onto the pill keeps it; leaving hides it after about 250 ms; locked: no pill; during a drag: no pill.
  2. Resize from the pill and from the menu: the tile glides 260 ms with a slight overshoot; frame smoothness at 100 % and 150 % widget scale.
  3. Gallery from the tile menu and the Berth menu, on the primary and on a second screen: it rises above that screen's dock; « Ajouter » flies the tile from the card to its cell, then the halo; under « Réduites » it fades in; under « Aucune » it appears.
  4. « Dupliquer », « Retirer ce widget » (fade), the own sections of Météo, Avions, League of Legends, Musique, Système, Réseau, « Afficher dans la barre », « Réglages de League of Legends… ».
- [ ] Record the results in the motion recette file lot A creates (`docs/recette/`), section « Lot C », with the owner's words; anything the bench rejects goes back to the owner before a fix.

---

## Self-review

- **Spec coverage.** C.1 pill (300 ms delay, 250 ms grace, centred, 14 px overhang, `--at-raise`, 1 px line, radius 10, offered sizes, accent fill, no-room title, 150 ms entrance rising 4 px, hidden when locked and while dragging, own no-activate window, keyboard on the menu) → C8 (+ C7 `sizes.ts`, C2 `SIZE_LABELS`). C.2 resize: tile and moved tiles glide 260 ms ease-pop, the view at the new size at once, a jump under reduced/none → C4. C.3 menu (268–280 px, glass, lot A entrance, header with source line, 1×1/2×1/2×2 segment with arrows and no-room state, accent-washed own section 8 %/20 %, « Réglages de {nom}… » only with a page, « Dupliquer » same kind and size on the tile's screen, « Ajouter un widget… » → gallery, lock `menuitemcheckbox` with switch, danger « Retirer ce widget » disabled when locked, no « Quitter Berth », no « Réglages… ») → C7 (+ C1, C5, C6). C.4 own entries per widget, existing intents only, and the app's « Afficher dans la barre » added last → C2, C7; the city card's highlight is lot E's, reached through `runMenuIntent` → `openSettings(page)` (C3 makes `lol` reachable). C.5 gallery (rises from the dock of the asking screen, 260 ms ease-pop `translateY(12px) scale(.96)`, title, help line, a card per kind with name, description and accent « Ajouter »; opened from the tile menu, the Berth menu after Réglages, and Réglages › Widgets through lot E; closes in 160 ms; 1×1 on the first free cell of that screen; flight 420 ms ease-born from 30 % at the card centre, then a 700 ms halo; fade under reduced; at once under none; AddWidget removed) → C1, C5, C6. C.6 removal fades 140 ms with `scale(.96)`, then the window is destroyed → C5.
- **Placeholders.** None; the only conditional rules are lot A's landed names (Base and dependencies) and the ADR number (C9), each with what to do.
- **Type consistency.** `MenuHeader({ glyph, name, line })`, `glyph`, `settingsPage`, `data-tone="danger"` match lot D; `openWidgetGallery`/`open_widget_gallery`/`allow-open-widget-gallery`, `SIZE_LABELS`, the `AddWidget.tsx` deletion match lot E; the tiles glide on lot B's `RectTween` (ruling B-F2), not a second rectangle tween; `CardSize` is the menu's; `TileMotion` is written only inside `app::intent` closures and read only by `windows::sync`.
- **Deviations from the mockups, decided here:** the halo is inside the card; the pill does not scale with the widget scale; the gallery's exit uses lot A's `berth-sink-out` keyframes (4 px) at 160 ms instead of the mockup's 16 px; the music « Espace » hint (`Widgets.dc.html:113`) is left out, since Space activates the focused row; the copy made by « Dupliquer » flies from the original, as `Main.dc.html:343` does.
