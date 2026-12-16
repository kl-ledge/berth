# Motion lot D — Les widgets de la barre — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A click on a bar widget opens its own menu under it; « Modifier la barre… » opens a drawer under the bar, and while it is open the bar's widgets become chips that are dragged to reorder, × to remove, + (in the drawer) to add; the Top bar settings page loses its ← → arrows.

**Architecture:** Two new panel targets in berth-core (`BarWidget { widget }`, `BarEdit`), drawn by the existing panel window (`views/panel`), opened with the existing `open_panel` / `close_panel` commands. The bar knows it is in edit mode from the snapshot it already reads: `bar.panel` is `{ monitor: <this bar>, target: { kind: "barEdit" } }`. No new snapshot field, no settings change, no new command. Rust only learns where the drawer goes (centred under the strip, `drawer_rect`). The reorder arithmetic is a pure TS module; the bar keeps the dragged order in local UI state and sends one `set_bar_widgets` on release.

**Tech Stack:** Rust (berth-core, Tauri 2 app crate `berth`), React 19 + TypeScript, CSS, vitest (jsdom), cargo through `tools/win/berth-win` for the app crate.

**Spec:** `docs/superpowers/specs/2026-12-16-motion-menus-settings-design.md`, « Lot D — Les widgets de la barre », « Niveaux de mouvement », « Durées et courbes », « À éviter absolument ». Mockup: `docs/mockups/motion-menus/Barre.dc.html` (values below are copied from it).

**Base and dependencies:**

- Starts from `feat/customization` after R6 of `docs/superpowers/plans/2026-12-16-customization-revision.md` (or `main` after its merge). Assumed done: panels wear the tiles' glass (R2), `button.bb[aria-expanded="true"]` and menu rows show the accent wash (R3), the shared `SwitchButton` (`controls/Switch.tsx`) is readable and `BarWidgetsGroup` renders it with `label={`${manifest.name} dans la barre`}` (R5, landed at a70f5c2).
- **Lot A** (`docs/superpowers/plans/2026-12-16-motion-lot-a-surfaces.md`) gives the motion tokens and the panel entrance/exit protocol. Assumed names (spec table): `--ease-pop`, `--ease-born`, `--dur-ghost` (160 ms), `--dur-rise` (260 ms), `--dur-fade` (150 ms), `--dur-out` (120 ms). The BarWidget menu is a `.berth-panel` and gets lot A's entrance and exit with no work here; the drawer only overrides the entrance (Task D5).
- **Lot C** (`docs/superpowers/plans/2026-12-16-motion-lot-c-widgets.md`) gives the shared menu header and the manifest fields. Assumed names: component `MenuHeader({ glyph, name, line })` in `apps/berth/src/views/menu/MenuHeader.tsx`; `WidgetManifest.glyph: string` (SVG path, 24 × 24 viewBox, stroked, as in the mockups); `WidgetManifest.settingsPage?: "weather" | "aircraft" | "lol"`; a danger row on menu items. **Before Task D3, read lot C's plan and the code it landed, and use its names wherever they differ from these;** this plan's tests then query the same DOM (role, name, text), which does not depend on the names.
- Lot E later redraws the settings page; Task D8 only removes the arrows and adds the line.

## Global Constraints

- Rust owns state; views render the snapshot and send intents. The dragged order lives in the bar's React state only during a drag (allowed: local UI that Rust does not own, like a search box before its debounced intent). **One** `set_bar_widgets` per release, never one per pointer move; none when the order did not change.
- The click acts at once, the animation dresses it (spec « À éviter »): × sends `set_bar_widgets` immediately and the leaving chip shrinks from local state; + sends immediately.
- Motion levels (`data-motion` on the root, `lib/motion.ts`), for everything this lot draws:

  | | `full` | `reduced` | `none` |
  |---|---|---|---|
  | Menu, drawer: entrance / exit | lot A (drawer: `translateY(-10px) scale(.97)` → none, 260 ms ease-pop) | lot A (fade 150 ms) | instant |
  | Dragged chip | follows the pointer, `scale(1.04)`, shadow | follows the pointer, shadow, no scale | same as `reduced` |
  | Other chips making room | slide 220 ms `--ease-pop` | jump | jump |
  | Ghost of the target slot | fade + `scale(.9)` → 1 in 160 ms ease-out, moves 220 ms ease-pop | fade 150 ms, jumps | instant |
  | Chip removed (×) | `opacity 0, scale(.6)` in 160 ms ease-in | fade out 150 ms | gone at once |
  | Chip added (+) | `opacity 0, scale(.6)` → 70 % `scale(1.06)` → none, 380 ms `--ease-born` | fade in 150 ms | appears at once |

  Following the pointer is direct manipulation, not an animation: it stays under every level.
- `PanelTarget` JSON is tagged by `kind`, so the bar widget's own kind cannot also be called `kind`: the variant is `BarWidget { widget: WidgetKind }`, `{"kind":"barWidget","widget":"music"}` on the wire (the spec's `BarWidget { kind }`, renamed for the tag).
- `unsafe`/Win32 only in berth-shell (none needed here); berth-core has no Windows/Tauri. A permission added to a capability must name a command already in `build.rs`; `commands/allow_list.rs` stays green.
- French UI strings verbatim from the spec and the mockup, English code, TSDoc/rustdoc on every export, files around 300 lines.
- Conventional Commits without scope; every commit message ends with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
- Snapshot: the fixture's `bar.panel` is `null`, so adding enum variants does not change `crates/berth-core/tests/fixtures/snapshot.json`. Task D1 runs the fixture test to prove it; if it fails, re-bless (`WSLENV=BERTH_BLESS BERTH_BLESS=1 tools/win/berth-win cargo test -p berth-core --test snapshot_fixture`, copy back, review the diff).
- Never start the app, never take screenshots, never push. Windows runs only through `tools/win/berth-win`; one heavy suite at a time.

**Gate (every task's last step before its commit):** Linux: `cargo test -p berth-core`, `cargo clippy -p berth-core --all-targets -- -D warnings`, `pnpm -r exec tsc --noEmit`, `pnpm -r test`, `pnpm exec eslint .`, `pnpm format:check`, `pnpm exec typedoc`. Windows (tasks touching `apps/berth/src-tauri`): `tools/win/berth-win cargo test -p berth`, `tools/win/berth-win cargo clippy --workspace --all-targets -- -D warnings`. Task D9 runs `tools/check.sh`.

## Review Focus

1. Edit mode comes from `bar.panel` only: the bar of monitor A shows chips while the drawer hangs from bar A, not bar B; the chips go back to buttons when the drawer closes for any reason (Terminé, Escape, press elsewhere on the strip, another window in front, another bar button, a fold) — tested in Task D7 (`another bar's editor leaves this bar as it is`) and by the existing close paths of `panel.rs`.
2. A drag sends exactly one `set_bar_widgets`, on release, and none for a drop in place or a `pointercancel` — tested in Task D7.
3. Pressing a chip, its ×, or the dashed zone does not close the drawer (`data-keeps-popup`), and a press elsewhere on the strip does — tested in Task D7.
4. Removing `Copy` from `PanelTarget` compiles everywhere and keeps every existing panel test as it was — Task D1, Windows `cargo test -p berth`.
5. The drawer stays inside a portrait 150 % secondary screen's work area — tested in Task D2 (`drawer_rect`).
6. Bar widget buttons still shrink before the tray does (`.bb` is `flex: none`; the widget button overrides it) — tested in Task D4 (CSS text).

---

### Task D1: Two new panel targets

**Files:**
- Modify: `crates/berth-core/src/bar/panel.rs` (enum, tests)
- Modify: `apps/berth/src-tauri/src/panel.rs` (lines 73-92, 280: clones), `apps/berth/src-tauri/src/panel/opening.rs` (`Open::opening` line 53, `toggles` 139-146, `Walk` derive 177, tests)
- Modify: `packages/widgets/src/snapshot.ts` (`PanelTarget`, line 226), `packages/widgets/src/barGuards.ts` (`PANEL_KINDS` and `isPanelTarget`, lines 63-69)
- Modify: `apps/berth/src/views/panel/opening.ts` (`KINDS` line 18 and `isPanelTarget` line 25)
- Modify: `apps/berth/src/views/bar/useBarPanel.ts` (`sameTarget`, lines 39-42)
- Modify: `apps/berth/src/views/panel/content.tsx` (`panelOf` switch: two placeholder cases returning `GONE` until D4/D5, so the switch stays exhaustive)
- Test: `crates/berth-core/src/bar/panel.rs`, `apps/berth/src-tauri/src/panel/opening.rs` tests, `apps/berth/src/lib/snapshot.test.ts` (`isSnapshot checks the open bar panel`), `apps/berth/src/views/panel/opening.test.ts`, `apps/berth/src/views/bar/useBarPanel.test.ts` (new, pure `sameTarget`)

**Interfaces:**
- Produces (Rust, `berth_core::bar`):
  ```rust
  #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)] // no longer Copy
  #[serde(tag = "kind", rename_all = "camelCase")]
  pub enum PanelTarget {
      BerthMenu, AppMenu { index: usize }, WindowMenu, Help, Tray, Control, Clock,
      /// The menu of one widget of the bar's middle.
      BarWidget { /** The widget's kind. */ widget: WidgetKind },
      /// The drawer of « Modifier la barre… ».
      BarEdit,
  }
  ```
- Produces (app crate): `pub fn toggles(current: Option<&Open>, monitor: &MonitorId, target: &PanelTarget, shown: bool) -> bool`; `Walk` derives `Clone, PartialEq, Eq, Serialize` (no `Copy`).
- Produces (TS, `@berth/widgets` `snapshot.ts`):
  ```ts
  | { kind: "barWidget"; /** The widget's kind. */ widget: WidgetKind }
  | { kind: "barEdit" }
  ```
  `sameTarget(a, b)` also compares `widget` for two `barWidget` targets.

- [ ] **Step 1: Failing tests.**
  - Rust `a_panel_target_round_trips_in_json` gains `(PanelTarget::BarWidget { widget: WidgetKind::from_static("music") }, r#"{"kind":"barWidget","widget":"music"}"#)` and `(PanelTarget::BarEdit, r#"{"kind":"barEdit"}"#)`.
  - Rust `opening.rs`: new `a_bar_widget_menu_asked_again_closes_but_another_widget_replaces_it`: open `BarWidget{music}` on `a`; `toggles(current, &mid("a"), &BarWidget{music}, true)` is `true`; with `BarWidget{system}` is `false`; with `BarEdit` is `false`. Existing `toggles` calls take `&PanelTarget::…`.
  - Vitest `snapshot.test.ts`: the accepted targets list gains `{ kind: "barWidget", widget: "music" }` and `{ kind: "barEdit" }`; the refused list gains `{ monitor: "a", target: { kind: "barWidget" } }` and `{ monitor: "a", target: { kind: "barWidget", widget: 3 } }`.
  - Vitest `opening.test.ts`: `isPanelOpening` accepts an opening whose target is `{ kind: "barEdit" }` and one with `{ kind: "barWidget", widget: "system" }`, refuses `{ kind: "barWidget" }`.
  - Vitest `useBarPanel.test.ts`: `sameTarget({kind:"barWidget",widget:"music"}, {kind:"barWidget",widget:"music"})` true, with `"system"` false, `sameTarget({kind:"barEdit"}, {kind:"barEdit"})` true, `sameTarget(null, {kind:"barEdit"})` false.
- [ ] **Step 2: Run** `cargo test -p berth-core bar::panel` and `pnpm --filter @berth/app exec vitest run src/lib/snapshot.test.ts src/views/panel/opening.test.ts src/views/bar/useBarPanel.test.ts` — FAIL.
- [ ] **Step 3: Implement.** Drop `Copy` from `PanelTarget`; in `panel::open` pass `&target` to `toggles`, `target.clone()` to `panels.open`, and keep `target` for `BarPanelView`; `Open::opening` clones; `walk` clones `o.target`. TS guards: `barEdit` joins the plain kinds; `barWidget` requires `typeof widget === "string"`. `panelOf` gets `case "barWidget": case "barEdit": return GONE;` (replaced in D4/D5). `LeftMenus`' walk already ignores a target it does not list.
- [ ] **Step 4: Run** the Step 2 commands, `cargo test -p berth-core --test snapshot_fixture` (must pass with no bless), then the gate including `tools/win/berth-win cargo test -p berth panel` — PASS.
- [ ] **Step 5: Commit** `feat: name the bar widget menu and the bar editor as panel targets`.

### Task D2: The drawer hangs centred under the bar

**Files:**
- Modify: `apps/berth/src-tauri/src/panel/place.rs` (new `drawer_rect`, tests), `apps/berth/src-tauri/src/panel.rs` (`show`, lines 144-152)
- Modify: `apps/berth/src-tauri/capabilities/panel.json` (add `"allow-open-panel"`, `"allow-set-bar-widgets"`; update its `description` to name the bar widget menu and the bar editor)

**Interfaces:**
- Produces: `pub fn drawer_rect(strip: (i32, i32, i32, i32), card: CardSize, glass: bool, monitor: &Monitor) -> Rect` — the card centred on the strip's width, its top `DRAWER_GAP` = 14 logical px under the strip (mockup: bar 34, drawer top 48), the menus' shadow margin around it ([`margin`]), clamped to `monitor.work` like `panel_rect`.
- `show` uses `drawer_rect(strip.rect, card.clamped(), popup::glass_on(LABEL), monitor)` when `open.target == PanelTarget::BarEdit`, `panel_rect` otherwise; the drawer's `anchor_x` is ignored.

- [ ] **Step 1: Failing tests** in `place.rs` (fixtures `primary()` and `portrait()` already there):
  - `the_drawer_hangs_centred_14_px_under_the_strip_at_125_percent`: strip `(0, 0, 3840, 40)`, card 640 × 300, no glass → `(1510, 58, 820, 410)` (card 800 px wide centred at 1520, minus 10 px margin; 14 × 1.25 = 17.5 → 18 px under the strip; 656 × 1.25 = 820, 328 × 1.25 = 410).
  - `under_glass_the_drawer_is_the_card_alone`: same, glass → `(1520, 58, 800, 375)`.
  - `the_drawer_stays_inside_a_portrait_screen_at_150_percent`: strip `(-2160, 0, 2160, 48)` on `portrait()`, card 640 × 300, no glass → `(-1572, 69, 984, 492)`, and `x >= -2160`, `x + w <= 0`.
  - `a_drawer_wider_than_the_screen_keeps_its_left_edge_inside`: card 4000 wide on `primary()` → `x == 0`.
- [ ] **Step 2: Run** `tools/win/berth-win cargo test -p berth drawer` — FAIL.
- [ ] **Step 3: Implement** `drawer_rect` and the branch in `show`; add the two permissions (both commands are already in `build.rs`).
- [ ] **Step 4: Run** the same, `tools/win/berth-win cargo test -p berth allow_list`, then the gate — PASS.
- [ ] **Step 5: Commit** `feat: hang the bar editor centred under its bar`.

### Task D3: A short line for each bar widget

The header of the bar widget menu and the drawer's cards show « la description courte »; the manifests' `description` is a full sentence, and the mockup uses a shorter line. Lot C's `source` line (« Lecteur en cours ») is not it either.

**Files:**
- Modify: `packages/widgets/src/types.ts` (`WidgetManifest.barHint`), `music/manifest.ts`, `system/manifest.ts`, `network/manifest.ts`, `aircraft/manifest.ts`
- Modify: `packages/widgets/src/registry.test.tsx` (contract), `packages/widgets/AGENTS.md` (manifest fields line), `docs/widgets.md` (fields table, after `barHidden`)

**Interfaces:**
- Produces: `barHint?: string` on `WidgetManifest` — « One short line for the bar's widget menu and the bar editor; required with `Bar`. »
- Values (Barre.dc.html, `kinds()`): music « Ce qui joue, masqué sinon », system « Processeur et mémoire », network « Débit montant et descendant », aircraft « Les avions qui passent au-dessus ».

- [ ] **Step 1: Failing tests** in the `contract of %s` block: `a widget with a bar view has a short bar line` (`manifest.Bar === undefined || (typeof manifest.barHint === "string" && manifest.barHint.length > 0 && manifest.barHint.length <= 40)`); and `the bar lines read as in the mockup` (the four values above, by kind).
- [ ] **Step 2: Run** `pnpm --filter @berth/widgets test` — FAIL.
- [ ] **Step 3: Implement**; document the field (TSDoc, AGENTS.md, docs/widgets.md). If lot C already added an equivalent short field, use it instead and drop this task's field; keep the tests on the four values.
- [ ] **Step 4: Run** the gate — PASS.
- [ ] **Step 5: Commit** `feat: give each bar widget a short line`.

### Task D4: The bar widget's menu

**Files:**
- Create: `apps/berth/src/views/bar/menus/BarWidgetMenu.tsx`
- Modify: `apps/berth/src/views/bar/menus/Popup.tsx` (`MenuItem` gains `danger`, unless lot C already gave the menu rows one), `apps/berth/src/views/menu/menu.css` (`.berth-mi[data-tone="danger"] { color: var(--danger-text); }`, kept under hover)
- Modify: `apps/berth/src/views/panel/content.tsx` (`case "barWidget"`)
- Modify: `apps/berth/src/views/bar/BarWidgets.tsx` (each shown widget wrapped in a menu button), `apps/berth/src/views/bar/BarWindow.tsx` (pass `panel` to `BarWidgets`), `apps/berth/src/views/bar/bar.css` (`.berth-bar-widget`)
- Modify: `apps/berth/src/views/bar/testing.tsx` (`fake.barWidgets: string[]`, default `[]`, read by `snapshotOf`; `resetFake` resets it)
- Test: `apps/berth/src/views/panel/PanelBarWidget.test.tsx` (new), `apps/berth/src/views/bar/BarWidgets.test.tsx`, `apps/berth/src/views/bar/classes.test.ts` (CSS text)

**Interfaces:**
- Consumes: lot C `MenuHeader`, `manifest.glyph`, `manifest.settingsPage`; D3 `barHint`; D1 targets.
- Produces: `BarWidgetMenu(props: MenuFrame & { widget: string; chosen: readonly string[]; monitor: string; focusFirst: boolean })` — `Popup` labelled with the widget's name, width 260 (mockup), containing in order: `MenuHeader` (glyph, name, `barHint`), `MenuRule`, « Réglages du widget… » only when `settingsPage` is set, « Modifier la barre… », `MenuRule`, « Retirer de la barre » with `danger`.
  - « Réglages du widget… »: `send("open_settings", intents.openSettings(page).finally(onClose))` (open then close, as `BerthMenu` does for Réglages: the foreground passes to the settings window).
  - « Modifier la barre… »: `send("open_panel", intents.openPanel(monitor, { kind: "barEdit" }, 0, focusFirst))` — Rust replaces the menu with the drawer in the same window, keeping the window to give the foreground back to.
  - « Retirer de la barre »: `onClose()`, then `send("set_bar_widgets", intents.setBarWidgets(toggled(chosen, widget, false)))` (`toggled` from `views/settings/pages/barWidgets.ts`; move it to `apps/berth/src/lib/barWidgets.ts` if importing a settings module from the bar reads wrong — then update the settings imports in the same commit).
- `panelOf`: `case "barWidget"` returns `GONE` when `target.widget` is not in `snapshot.settings.barWidgets` or has no `Bar` view; else `{ node: <BarWidgetMenu key={key} … />, instant: true }`.
- `BarWidgets` (normal mode): each shown widget is `<button type="button" className="bb berth-bar-widget" aria-haspopup="menu" aria-expanded={sameTarget(panel.open, target)} aria-label={manifest.name}>` around its `Bar` view; click → `panel.toggle(target, button.getBoundingClientRect().left, event.detail === 0)`; ↓ → `panel.show(target, left, true)`, as `Clock` does. The rules between widgets stay.
- CSS: `.bb.berth-bar-widget { flex: 0 1 auto; min-width: 0; overflow: hidden; }` (`.bb` is `flex: none`, which would stop the widgets giving way before the tray, bar.css:74-96).

- [ ] **Step 1: Failing tests.**
  - `PanelBarWidget.test.tsx` (pattern of `PanelMenus.test.tsx`; `fake.barWidgets = ["music", "aircraft"]`):
    - `the aircraft menu shows its header, its settings, Modifier la barre and Retirer, and no left or right`: items equal `["Réglages du widget…", "Modifier la barre…", "Retirer de la barre"]`; the menu's text contains « Avions » and « Les avions qui passent au-dessus »; no item matches `/gauche|droite/i`; two `[role="separator"]`.
    - `a widget without a settings page has no Réglages du widget`: `{ kind: "barWidget", widget: "music" }` → items `["Modifier la barre…", "Retirer de la barre"]`.
    - `Retirer de la barre is the danger row and removes the widget`: its `data-tone` is `"danger"`; clicking sends `close_panel` `{ choice: "dismiss", count }` then `set_bar_widgets` `{ kinds: ["music"] }`, in that order.
    - `Modifier la barre opens the bar editor on the same bar`: sends `open_panel` `{ monitor: MONITOR, target: { kind: "barEdit" }, anchorX: 0, focusFirst: false }` and no `close_panel`.
    - `Réglages du widget opens its page, then closes`: sends `open_settings` `{ page: "aircraft" }`, then `close_panel` after it resolves.
    - `a widget no longer in the bar closes its menu`: `fake.barWidgets = ["music"]`, target `aircraft` → `close_panel` `{ choice: "dismiss" }`, no menu.
  - `BarWidgets.test.tsx` (existing tests switch from `getAllByRole("group")` to the buttons inside the group):
    - `each bar widget is a menu button named after its widget`: names `["Réseau", "Musique", "Système"]`, each `aria-haspopup="menu"`, `aria-expanded="false"`.
    - `a click opens its menu under it`: stub the Système button's rect left at 412 → `open_panel` `{ monitor: MONITOR, target: { kind: "barWidget", widget: "system" }, anchorX: 412, focusFirst: false }`.
    - `the open widget's button is pressed`: `fake.bar = withPanel({ kind: "barWidget", widget: "system" })` → Système `aria-expanded="true"`, the others `"false"`.
    - `a click on the pressed button closes its menu`: then `close_panel` `{ choice: "dismiss" }`.
  - `classes.test.ts`: bar.css has a `.bb.berth-bar-widget` rule with `flex: 0 1 auto` and `min-width: 0`.
- [ ] **Step 2: Run** `pnpm --filter @berth/app exec vitest run src/views/panel src/views/bar` — FAIL.
- [ ] **Step 3: Implement.** The header comes from lot C (`MenuHeader`); if its props differ, adapt the call, not the test.
- [ ] **Step 4: Run** the same, then the gate — PASS.
- [ ] **Step 5: Commit** `feat: open a menu from each widget of the bar`.

### Task D5: The « Modifier la barre » drawer

**Files:**
- Create: `apps/berth/src/views/bar/edit/BarEditDrawer.tsx`, `apps/berth/src/views/bar/edit/edit.css`
- Modify: `apps/berth/src/views/panel/content.tsx` (`case "barEdit"`)
- Test: `apps/berth/src/views/panel/PanelBarEdit.test.tsx` (new), `apps/berth/src/views/bar/edit/edit.css.test.ts` (new, CSS text)

**Interfaces:**
- Produces: `BarEditDrawer(props: { chosen: readonly string[]; focusFirst: boolean; onClose: () => void })` — a non-modal `role="dialog"` named « Modifier la barre », card classes `berth-panel berth-drawer`, width 640:
  - top row: « Modifier la barre » (14 px, 600) over « Glissez un widget dans la barre pour le déplacer, × pour le retirer. » (12 px, `--at-ink2`); on the right « Terminé » (32 px high, padding 0 16, radius 8, background `--at-coral`, ink `--at-coral-ink`, 13 px 600) → `onClose()`;
  - a 2-column grid (gap 10) of one card per `barManifests()` kind not in `chosen`, registry order: `<button aria-label={`Ajouter ${name}`}>` 56 px high, padding 0 14, radius 12, border 1 px `--at-line`, background `--at-pane`, hover border `--at-coral`; icon tile 32 × 32 radius 9 on `--at-raise` (the manifest's glyph, 16 px), name 13 px 600, `barHint` 12 px `--at-ink2`, « + » 18 px 600 in `--at-coral`, `aria-hidden`. Click → `send("set_bar_widgets", intents.setBarWidgets(toggled(chosen, kind, true)))`; the drawer stays open.
  - none left: « Tous les widgets sont déjà dans la barre. » (13 px, `--at-ink2`, padding 8 0).
  - card padding 16 18, radius 16, gap 12 (mockup).
  - keyboard: the root takes the focus on mount, the first button with `focusFirst`; Escape → `onClose()`; Tab cycles inside (`cycleTab` from `views/bar/panelDialog.ts`).
- `panelOf`: `case "barEdit"` → `{ node: <BarEditDrawer key={key} chosen={snapshot.settings.barWidgets} focusFirst={focusFirst} onClose={actions.dismiss} />, instant: true }`. The window follows the card's height as cards come and go (the existing `ResizeObserver` in `PanelWindow`).
- CSS (`edit.css`, imported by the drawer): under `[data-motion="full"]` the drawer's entrance keyframes are `translateY(-10px) scale(.97)` → none over `var(--dur-rise)` `var(--ease-pop)`, `transform-origin: 50% 0`, plugged into lot A's panel entrance rule (same selector shape lot A uses for `.berth-panel`; only the keyframes and duration change); `reduced`/`none` follow lot A unchanged.

- [ ] **Step 1: Failing tests.**
  - `PanelBarEdit.test.tsx` (`renderPanel({ kind: "barEdit" })`, `fake.barWidgets = ["music", "system"]`):
    - `the drawer shows its title, its help and Terminé`: dialog « Modifier la barre »; text « Glissez un widget dans la barre pour le déplacer, × pour le retirer. »; button « Terminé ».
    - `one card per bar widget not in the bar, in registry order`: buttons `["Ajouter Réseau", "Ajouter Avions"]`; the Réseau card contains « Débit montant et descendant ».
    - `+ appends the widget and keeps the drawer open`: click « Ajouter Réseau » → `set_bar_widgets` `{ kinds: ["music", "system", "network"] }`, no `close_panel`.
    - `every widget in the bar: the empty line`: `fake.barWidgets = ["music", "system", "network", "aircraft"]` → « Tous les widgets sont déjà dans la barre. », no « Ajouter » button.
    - `Terminé and Escape close the drawer`: each sends `close_panel` `{ choice: "dismiss", count }`.
    - `the drawer card is 640 px wide`: the `.berth-drawer` card's inline `style.width` is `640px` (set as `Popup` sets its width; jsdom loads no CSS).
  - `edit.css.test.ts` (reads the sheet from disk as `views/bar/classes.test.ts` does, `node:fs` through a dynamic import): the file has a `[data-motion="full"]` rule for `.berth-drawer` naming `var(--dur-rise)` and `var(--ease-pop)`, and keyframes containing `translateY(-10px) scale(.97)`.
- [ ] **Step 2: Run** `pnpm --filter @berth/app exec vitest run src/views/panel/PanelBarEdit.test.tsx src/views/bar/edit` — FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** the same, then the gate — PASS.
- [ ] **Step 5: Commit** `feat: add the bar editor drawer`.

### Task D6: Reorder arithmetic (pure)

**Files:**
- Create: `apps/berth/src/views/bar/edit/reorder.ts`, `apps/berth/src/views/bar/edit/reorder.test.ts`

**Interfaces (all in viewport px, as `getBoundingClientRect` and `clientX` give them):**
- `export interface Slot { kind: string; left: number; width: number }`
- `export function slots(order: readonly string[], widths: Readonly<Record<string, number>>, start: number, gap: number): Slot[]` — the chips laid side by side from `start`, `gap` apart (a kind without a width is skipped).
- `export function dropIndex(others: readonly Slot[], centre: number): number` — the first index whose slot centre is greater than `centre` (strict), else `others.length` (mockup `onMove`).
- `export function reordered(order: readonly string[], kind: string, index: number): string[]` — `kind` taken out and put back at `index` among the others; a copy unchanged when `kind` is absent.
- `export function previewOrder(order, widths, start, gap, kind, left): string[]` — one pointer step: `others = slots(order, …).filter(s => s.kind !== kind)`, `reordered(order, kind, dropIndex(others, left + widths[kind] / 2))` (mockup: the others' centres in the current preview layout, the dragged chip included).
- `export function clampLeft(left: number, width: number, zone: { left: number; right: number }): number`.
- `export function shifts(before: Readonly<Record<string, number>>, after: Readonly<Record<string, number>>): Record<string, number>` — `before[k] - after[k]` for kinds in both whose left moved (the FLIP offsets).
- `export function withLeaving(order: readonly string[], leaving: readonly { kind: string; index: number }[]): string[]` — leaving kinds absent from `order` put back at their former index (clamped to the end), so that a removed chip shrinks in place; a kind still in `order` is not doubled.
- `export function sameOrder(a: readonly string[], b: readonly string[]): boolean`.

- [ ] **Step 1: Failing tests** (widths music 210, system 150, gap 8, start 0 — the mockup's values):
  - `slots lay the chips side by side`: `slots(["music","system"], W, 0, 8)` → `[{music,0,210},{system,218,150}]`.
  - `a chip dragged short of its neighbour's centre keeps its place`: `previewOrder(["music","system"], W, 0, 8, "music", 100)` → `["music","system"]` (centre 205 < 293).
  - `past the neighbour's centre it takes its place`: left 200 → `["system","music"]` (centre 305 ≥ 293).
  - `and back past the centre it returns`: from `["system","music"]`, left −40 → `["music","system"]` (centre 65 < 75).
  - `dropIndex is strict at a centre`: `dropIndex([{a,0,100}], 50)` → 1; `49.9` → 0; empty list → 0.
  - `reordered moves to an index among the others`: `reordered(["music","system","network"], "network", 0)` → `["network","music","system"]`; `("music", 2)` → `["system","network","music"]`; `("clock", 0)` → unchanged copy.
  - `clampLeft keeps the chip inside the zone`: `(-20, 100, {0, 300})` → 0; `(250, 100, {0,300})` → 200; `(50, …)` → 50.
  - `shifts reports only moved chips`: `({a:0,b:218},{a:158,b:0})` → `{a:-158,b:218}`; equal lefts → `{}`.
  - `withLeaving puts a removed chip back where it was, once`: `(["system"], [{kind:"music",index:0}])` → `["music","system"]`; `(["music","system"], [{kind:"music",index:0}])` → `["music","system"]`; index 9 → appended.
  - `sameOrder` true for equal lists, false for another order or length.
- [ ] **Step 2: Run** `pnpm --filter @berth/app exec vitest run src/views/bar/edit/reorder.test.ts` — FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** the same, then the gate — PASS.
- [ ] **Step 5: Commit** `feat: compute the bar widgets' order from the pointer`.

### Task D7: The bar in edit mode

**Files:**
- Create: `apps/berth/src/views/bar/edit/BarChips.tsx` (the zone and its chips), `apps/berth/src/views/bar/edit/useChipDrag.ts` (pointer handling), `apps/berth/src/views/bar/edit/useSlide.ts` (FLIP of the other chips, `full` only)
- Modify: `apps/berth/src/views/bar/BarWidgets.tsx` (render `BarChips` when `panel.open?.kind === "barEdit"`), `apps/berth/src/views/bar/BarWindow.tsx` (`data-widgets="on"` also while editing, so the empty zone is centred), `apps/berth/src/views/bar/edit/edit.css` (chips, zone, ghost, keyframes)
- Test: `apps/berth/src/views/bar/edit/BarChips.test.tsx` (new), `apps/berth/src/views/bar/edit/edit.css.test.ts`; `apps/berth/src/views/bar/classes.test.ts` already requires every `berth-` class written in the bar's views (`berth-chip`, `berth-chip-x`, `berth-chip-ghost`, `berth-drawer`, `berth-bar-widget`) to exist in a sheet

**Interfaces:**
- Edit mode: `editing = panel.open?.kind === "barEdit"` — `panel.open` is already `null` unless the open panel hangs from this bar (`useBarPanel`). This is the decision: **the snapshot's `bar.panel` is enough**; Rust sets it in `panel::open` and clears it in `closed`, which every close path (Terminé, Escape, press outside, foreground change, fold, replacement) goes through.
- `BarChips(props: { snapshot: Snapshot; zoom: number })`:
  - zone: `<div className="berth-bar-widgets" data-editing="on" data-keeps-popup role="group" aria-label="Widgets de la barre">` — 30 px high, padding 0 12, gap 8, min-width 320, radius 10, `1px dashed color-mix(in oklab, var(--at-coral) 60%, transparent)`, `position: relative`, `overflow-x: clip; overflow-y: visible` (the × badges reach above the chips), rules hidden.
  - chips: every kind of `barWidgetsOf(settings.barWidgets)` (hidden ones included: music with nothing playing shows its name in `--at-ink2`), each `<div className="berth-chip" data-kind={kind}>` 24 px high, padding 0 10, radius 8, background `--at-card`, border 1 px `--at-line2`, `cursor: grab`, `touch-action: none`, holding the widget's `Bar` view (under its `WidgetBoundary`);
  - × badge: `<button type="button" className="berth-chip-x" aria-label={`Retirer ${name}`}>` 16 px round, `top: -4px; right: -6px` (inside the 32 px strip: the mockup's 18 px at −7 would be cut by the window's top edge), background `--at-raise`, border 1 px `--at-line2`, the mockup's 8 × 8 cross (stroke 1.3). Click → send `set_bar_widgets` with `toggled(chosen, kind, false)` at once, and add `{ kind, index }` to the local `leaving` list unless `data-motion="none"`; a leaving chip renders through `withLeaving`, `data-leaving`, no pointer events, and leaves the list on `animationend` or after 160 ms (`full`) / 150 ms (`reduced`).
  - born: a kind that appears while editing (after +) gets `data-born` for 380 ms (`full`) / 150 ms (`reduced`); none under `none`.
- `useChipDrag({ order, zoom, onDrop }): { preview: string[]; drag: { kind: string; dx: number; ghostLeft: number; width: number } | null; bind(kind): { onPointerDown; onPointerMove; onPointerUp; onPointerCancel } }`:
  - pointerdown (primary button, not on `.berth-chip-x`) records the chips' rects, the zone's rect, the grab offset, and captures the pointer; the drag starts past 4 px (as the tray's drags);
  - each move: `left = clampLeft(clientX - grab, width, zone)`, `preview = previewOrder(preview, widths, start, gap * zoom, kind, left)`, `dx = (left - slotLeft) / zoom` (CSS transforms inside the zoomed strip are in unzoomed px), `ghostLeft = (slotLeft - zone.left) / zoom`;
  - pointerup: `onDrop(preview)` once if `!sameOrder(preview, order)`, then reset; pointercancel: reset, nothing sent.
  - `onDrop` sends `set_bar_widgets` with `preview` followed by the kinds of `settings.barWidgets` that are not chips (unknown to this build), so none is lost.
- `useSlide(zone, preview, draggedKind)`: in a layout effect, measures each chip's left (the dragged one excluded), and under `data-motion="full"` animates `shifts(before, after)` with `element.animate([{ transform: translateX(d / zoom) }, { transform: "none" }], { duration: 220, easing: "cubic-bezier(.34,1.3,.64,1)" })` (the `--ease-pop` value; WAAPI takes no CSS variable); skipped when `animate` is missing (jsdom).
- Dragged chip: `data-dragging`, style `--dx`; CSS `transform: translateX(var(--dx))` and `box-shadow: 0 10px 24px -8px rgb(0 0 0 / 0.8)`, `z-index: 2`, `cursor: grabbing`; `[data-motion="full"]` adds `scale(1.04)`.
- Ghost: `<div className="berth-chip-ghost" style={{ left, width }} aria-hidden>` 24 px high, `border: 2px solid var(--at-coral)`, `background: color-mix(in oklab, var(--at-coral) 12%, transparent)`, radius 8, `box-sizing: border-box`, `pointer-events: none`, under the dragged chip; `full`: entrance `opacity 0, scale(.9)` over `var(--dur-ghost)` ease-out and `transition: left 220ms var(--ease-pop)`; `reduced`: fade over `var(--dur-fade)`; `none`: no animation.
- Keyframes (edit.css): `berth-chip-born` (0 % `opacity: 0; transform: scale(.6)`, 70 % `transform: scale(1.06)`, 100 % none; the mockup's `translateY(60px)` start is dropped: the bar window ends 32 px down), `berth-chip-gone` (to `opacity: 0; transform: scale(.6)`), `berth-chip-fade-in`, `berth-chip-fade-out`, `berth-chip-ghost-in`.

- [ ] **Step 1: Failing tests** (`BarChips.test.tsx`, through `renderBar()` with `fake.bar = withPanel({ kind: "barEdit" })`, `fake.barWidgets = ["music", "system"]`, chip rects stubbed: music 0..210, system 218..368, zone 0..400, at zoom 1):
  - `while the editor is open the widgets become chips in a dashed zone`: the group has `data-editing="on"` and `data-keeps-popup`; two `.berth-chip`, in order music, system; buttons « Retirer Musique », « Retirer Système »; no `aria-haspopup` inside the group; no `.berth-bar-rule` in it.
  - `music with nothing playing is a chip with its name`: media `null` → a chip containing « Musique ».
  - `another bar's editor leaves this bar as it is`: `withPanel` on another monitor → no `data-editing`, menu buttons back.
  - `the empty bar shows the zone alone`: `fake.barWidgets = []` → the zone is there, no chip, `.berth-bar` has `data-widgets="on"`.
  - `a press on a chip or its × does not close the editor, a press elsewhere on the strip does`: `pointerDown` on a chip → no `close_panel`; on the `.berth-bar` background → `close_panel` `{ choice: "dismiss" }`.
  - `× removes the widget at once`: click « Retirer Musique » → `set_bar_widgets` `{ kinds: ["system"] }` before any timer advances.
  - `dragging a chip past its neighbour's centre sends one new order on release`: `pointerDown(music, clientX 100)`, `pointerMove` to 150, 300, 310 → no `set_bar_widgets` yet; `pointerUp` → exactly one `set_bar_widgets` `{ kinds: ["system", "music"] }`.
  - `a drop in place sends nothing`: move to 120 then up → no call.
  - `a cancelled drag sends nothing and puts the chips back`: move to 300, `pointerCancel` → no call, chip order music, system.
  - `the dragged chip is lifted over the ghost of its slot`: during the drag, the music chip has `data-dragging` and one `.berth-chip-ghost` exists with `width: 210px`; after up, neither.
  - `an unknown kind in the settings survives a drag`: `fake.barWidgets = ["music", "system", "future-kind"]`, same drag → `{ kinds: ["system", "music", "future-kind"] }`.
  - `a widget added from the drawer arrives, under full only`: publish a snapshot with `["music", "system", "network"]` → the network chip has `data-born`; after 380 ms (fake timers) it has not; with `document.documentElement.dataset.motion = "none"`, no `data-born`.
  - `a removed chip shrinks in place, under full only`: click « Retirer Musique », publish `["system"]` → a `.berth-chip[data-leaving]` for music remains first; after 160 ms it is gone; under `none` it is gone at once.
  - `edit.css.test.ts`: the ghost rule has `2px solid var(--at-coral)` and `color-mix(in oklab, var(--at-coral) 12%, transparent)`; `scale(1.04)` appears only under `[data-motion="full"]`; `berth-chip-born` is used with `380ms` and `var(--ease-born)`; `berth-chip-gone` with `160ms`; `[data-motion="reduced"]` rules use `var(--dur-fade)` and no `scale(`.
- [ ] **Step 2: Run** `pnpm --filter @berth/app exec vitest run src/views/bar` — FAIL.
- [ ] **Step 3: Implement** in the three new files; `BarWidgets.tsx` stays under 300 lines by delegating edit mode to `BarChips`.
- [ ] **Step 4: Run** the same, then the gate — PASS.
- [ ] **Step 5: Commit** `feat: reorder, remove and add the bar's widgets in the bar itself`.

### Task D8: Réglages › Barre du haut without arrows

**Files:**
- Modify: `apps/berth/src/views/settings/pages/BarWidgetsGroup.tsx`, `apps/berth/src/views/settings/pages/barWidgets.ts` (delete `moved`), `apps/berth/src/views/settings/controls/controls.css` (delete the `.berth-bar-widget-actions` rules, lines 120-130, once unused)
- Test: `apps/berth/src/views/settings/pages/TopBar.test.tsx`, `apps/berth/src/views/settings/pages/barWidgets.test.ts`

**Interfaces:**
- `BarWidgetsGroup`: one shared `SwitchButton` per bar widget (as R5 left it), `rowsOf` order (chosen first, in bar order), `label={`${manifest.name} dans la barre`}` (R5's label, kept), the existing position line « Dans la barre, en position {n} sur {total} » or « Pas dans la barre », `onChange={(on) => update(toggled(chosen, kind, on))}`; under the group `<p className="berth-caption">L'ordre se change dans la barre : clic sur un widget, puis Modifier la barre…</p>`. Read `BarWidgetsGroup.tsx` at a70f5c2 first: only the ← → buttons and `moved` go; the rest of R5's row stays.

- [ ] **Step 1: Failing tests.**
  - `TopBar.test.tsx`: replace `the arrows move a widget one place and stop at the ends` with `no arrows: the order is changed in the bar` (no button named `/Placer .* plus à (gauche|droite)/`; text « L'ordre se change dans la barre : clic sur un widget, puis Modifier la barre… »). Update `switchOf` to the name `manifest.name` (`"Réseau"`…) and keep `one switch per widget…` (names `["Réseau", "Musique", "Système", "Avions"]`, position line) and `switching a widget on adds it at the end, off takes it out` (same `set_bar_widgets` calls).
  - `barWidgets.test.ts`: delete `moving swaps with the neighbour and stops at the ends`.
- [ ] **Step 2: Run** `pnpm --filter @berth/app exec vitest run src/views/settings` — FAIL.
- [ ] **Step 3: Implement**; delete `moved` (no other caller: `grep -rn "moved(" apps/berth/src`).
- [ ] **Step 4: Run** the same, then the gate — PASS.
- [ ] **Step 5: Commit** `feat: change the bar widgets' order in the bar, not in settings`.

### Task D9: Docs, full gate, bench (controller)

**Files:**
- Modify: `apps/berth/README.md` (the bar paragraph: widget buttons and their menu, the editor drawer, edit mode read from `bar.panel`, the drawer's placement), `crates/berth-core/README.md` (the « open panel » sentence names the bar widget menu and the bar editor), `apps/berth/src-tauri/src/panel.rs` module doc (list the two new panels)
- Modify: `docs/recette/` — the controller adds a « Lot D » section to the motion recette file lot A creates (or `docs/recette/motion-menus.md` if none exists yet)

- [ ] **Step 1:** Docs as listed; `pnpm exec typedoc` clean.
- [ ] **Step 2:** `tools/check.sh` green; record the counts in the commit body.
- [ ] **Step 3: Commit** `docs: describe the bar widget menu and the bar editor`.
- [ ] **Step 4 (controller, owner's go):** debug build on the bench, at Transparence 0 and 50, both themes, bar 100 % and 125 %, primary and portrait screen: click each bar widget (menu under it, pressed button, no Gauche/Droite); « Modifier la barre… » (drawer centred, 640 px, descends); drag a chip both ways (lift, ghost, slide, one write: check `settings.json` mtime changes once per drop); × and +; Terminé, Escape, click on the desktop, click another bar button; Animations Réduites and Aucune. Record « respecte / ne respecte pas » in the recette file; nothing pushed.

---

## Self-review

- Spec coverage: D.1 menu (header, conditional « Réglages du widget… », « Modifier la barre… », separator, danger « Retirer de la barre », no left/right, pressed state) → D3, D4; D.2 drawer (640 px, centred, 260 ms, title, help, Terminé, cards with +, empty line) → D2, D5; D.3 chips, dashed zone, lift 1.04 + shadow, accent ghost 2 px + 12 %, 220 ms ease-pop slide, one write on release, × 160 ms, + 380 ms ease-born, Terminé/Échap/clic ailleurs → D6, D7 (Terminé and Escape live in the drawer, which holds the keyboard; the bar is no-activate); D.4 settings → D8; motion levels → Global Constraints table, tested in D5 and D7 CSS-text tests.
- Every interface named in a later task is produced earlier: targets (D1) → menu/drawer (D4, D5) → bar (D7); `drawer_rect` (D2) before the drawer can be shown; `barHint` (D3) before D4/D5; `reorder.ts` (D6) before D7; `toggled` is existing code.
- Values checked against the mockup: menu width 260; drawer 640, padding 16 18, radius 16, gap 12, Terminé 32 px / 0 16 / radius 8; cards 56 px, radius 12, icon 32 radius 9, « + » 18 px; chip gap 8, radius 8, padding 0 10; zone padding 0 12, radius 10, dashed accent 60 %; ghost 2 px accent + 12 %; drag shadow `0 10px 24px -8px`; born/gone keyframes. Two deliberate changes, both for the 32 px bar window: chip 24 px (mockup 28 in a 34 px bar), × badge 16 px at −4/−6 (mockup 18 at −7), born without `translateY(60px)`.
- No step asks for an undecided value; the assumed names from lots A and C are listed under « Base and dependencies » and each task says what to do if they differ.
