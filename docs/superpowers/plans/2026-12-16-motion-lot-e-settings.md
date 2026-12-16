# Berth mouvement — Lot E, la nouvelle vue des Réglages — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Rebuild the settings window around a live HTML preview of the screen (spec lot E §§ 1–6): a title bar with a centred search, a 480 px left column with the clickable preview, the help line and the list of parts with live summaries, the pages as cards of rows that slide in, the Widgets and Fenêtres page changes, and the widget pages with a breadcrumb and a 1.2 s accent ring when a widget menu opens them.

**Architecture:** Rust keeps owning the window and only learns two things: the window is 1200 × 800 (clamped to the work area), and `open_settings` carries a `highlight` flag next to the page (`SettingsJump`), sent to an open window as the `berth://settings-page` payload and to a new one in its address. Everything else is the view: pure, tested functions for the parts (labels, icons, keywords, search), their summaries and the preview geometry; thin components that render them from the snapshot; CSS keyed off `data-motion`, `data-surface` and `data-glass` like the rest of Berth. No new setting, no snapshot change.

**Tech Stack:** React 19 + TypeScript, CSS, Vitest (jsdom), Rust (app crate `berth`, Tauri 2) through `tools/win/berth-win`.

**Spec:** `docs/superpowers/specs/2026-12-16-motion-menus-settings-design.md`, lot E. **Mockups:** `docs/mockups/motion-menus/Reglages.dc.html` (layout, preview, part list, page cards, Fenêtres snap preview), `docs/mockups/motion-menus/Widgets.dc.html` (widget pages: breadcrumb line 73, highlight `.hl` line 20). The Reglages mockup's Appearance card (« Surfaces » Opaque / Translucide / Verre liquide, « Intensité du verre », six swatches) is **superseded** by the owner's revision: the Appearance page keeps the content R1/R4 gave it (one « Transparence » slider 0–100, five presets + Windows + free picker); this lot only restyles it.

> **Overlap with lot C.** Lot C's Task C3 also adds `SettingsPage::Lol`. If lot C landed first, E1 keeps that variant and only moves it; its test row stays.

## Base and dependencies

- Execute from the head of `feat/customization` once R6 is committed (or `main` after it merged), with lots C and D merged, as the spec's lot table says (E depends on R4, R6, C, D; A gives the tokens). The worktree this plan was written in (`docs/motion-menus-settings`, 2cceeba) predates R2 (f4dec65): R2 already dressed the settings window (`useRootSurface`, `useGlass(POPUP_GLASS_EVENT, …)`, `data-glass` on `.berth-settings`, glass rules in `settings.css`). Line numbers below are this worktree's; re-read the file before editing.
- **Assumed names from parallel plans** (their plan files did not exist when this one was written; if they exist when you start, use their names and adjust the steps that mention them):
  - Lot A tokens in `apps/berth/src/styles/tokens.css`: `--ease-out-soft` (`cubic-bezier(.2,.8,.2,1)`), `--ease-pop`, `--dur-fade` (150 ms), `--dur-resize` (260 ms). This plan always writes them with the spec's value as fallback (`var(--dur-resize, 260ms)`), so it works before or after lot A. Do not use `--dur-pop` for 260 ms: lot A turns it into 200 ms.
  - Lot C gallery: `intents.openWidgetGallery()` → command `open_widget_gallery` (no argument; Rust opens it from the dock of the screen the settings window is on), permission `allow-open-widget-gallery`. Lot C's widget menus open settings with `intents.openSettings(page, { highlight: true })`, which this lot defines (Tasks E1–E2). Size labels `1×1`, `2×1`, `2×2`: if lot C exports them (e.g. `SIZE_LABELS` in `packages/widgets/src/sizes.ts`), import them in Task E7 instead of the local constant.
  - Lot D: `pages/BarWidgetsGroup.tsx` without arrows, plus the line « L'ordre se change dans la barre : clic sur un widget, puis Modifier la barre… ». This lot only restyles the Top bar page.
  - R6: `views/settings/Sidebar.tsx` has the « Configuration » disclosure (`aria-expanded`, closed by default, open on `weather`/`aircraft`/`lol`). Task E5 replaces `Sidebar.tsx` with `PartList.tsx` and carries those behaviours and their tests over.

## Global Constraints

- Rust owns state; views render the snapshot and send intents through `apps/berth/src/lib/ipc.ts`. Search query, disclosure state and the highlight timer are local UI state (allowed by `apps/berth/AGENTS.md`); nothing goes to `localStorage`.
- Page content and texts do not change except where the spec says (Top bar from lot D, Widgets, Fenêtres, the widget pages' breadcrumb). UI strings French and verbatim from the spec: « Réglages », « Chercher un réglage (dock, couleur, démarrage…) », « Cliquez une partie de l'écran pour la régler. L'aperçu suit chaque changement. », « Aucun réglage ne correspond. », « Ajouter un widget… », « Réglages › Widgets › {nom} ».
- Motion: movement only under `[data-motion="full"]`, fades only under `full` and `reduced`, nothing under `none`; CSS never reads `prefers-reduced-motion` (pinned by `apps/berth/src/lib/motion.css.test.ts`).
- Glass: under `:root[data-surface="translucent"] .berth-settings[data-glass="on"]` the new title bar, left column and cards are washes over the tiles' fill, never a solid `--at-card` slab (R2, ADR 0004).
- A new command or permission: handler in `commands/*.rs`, `main.rs` `generate_handler!`, `build.rs` allow-list, the narrowest capability; `commands/allow_list.rs` test passes.
- English code and docs, TSDoc on every export, `@param`/`@returns`; files split around 300 lines. Prettier `printWidth` 150.
- Conventional Commits without scope (`feat:`, `fix:`, `docs:`), each ending with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
- Never start the app, never take screenshots, never push. Linux runs: `pnpm -r exec tsc --noEmit`, `pnpm --filter @berth/app test`, `pnpm exec eslint .`, `pnpm format:check`. Windows runs: `tools/win/berth-win cargo test -p berth`, `tools/win/berth-win cargo clippy --workspace --all-targets -- -D warnings`. One heavy suite at a time. Do not claim a Windows test ran unless it ran through `berth-win`.
- **Full gate** (end of every task): the four Linux commands above, plus the two Windows commands when the task touched Rust.

## Review Focus

1. Typing in the search opens the first hit at each keystroke but the focus never leaves the field; Escape empties it and does not close or hide the window (Task E5).
2. A highlight lights only the targeted card, ends by 1.2 s, replays when the same page is asked twice, and shows nothing under `none` (Task E9).
3. Keyboard and screen readers use the part list; the preview zones are `aria-hidden` and `tabIndex={-1}`; a part row's accessible name is its label alone, the summary is its description (Tasks E4, E5).
4. On a 1366 × 768 screen at 125 % (work area about 1093 × 590 logical) the window fits inside the work area and the left column scrolls (Task E1, E5).
5. The `berth://settings-page` payload changed from a string to `{ page, highlight }`: every Rust caller sends a `SettingsJump`, the view ignores anything else, `open_settings("lol")` no longer fails (Tasks E1, E2).
6. Under Transparence > 0, both themes, the left column, title bar and cards stay see-through like R2's sidebar and groups (Tasks E5, E6).

## File map

| File | Task | What |
|---|---|---|
| `apps/berth/src-tauri/src/windows/settings.rs` (new) | E1 | the settings window: `SettingsPage` (+ `Lol`), `SettingsJump`, opening, address, size; moved out of `windows.rs` |
| `apps/berth/src-tauri/src/windows.rs`, `windows/tests.rs`, `commands/mod.rs`, `app.rs`, `main.rs`, `capabilities/settings.json` | E1 | re-exports, callers, `highlight` argument, `core:window:allow-minimize` |
| `apps/berth/src/lib/ipc.ts` (+ test) | E2, E7 | `openSettings(page?, options?)`; `openWidgetGallery` only if lot C did not add it |
| `apps/berth/src/views/settings/jump.ts` (new, + test) | E2 | `isSettingsPage`, `parseSettingsJump`, `useTargetHighlight`, `HIGHLIGHT_MS` |
| `apps/berth/src/App.tsx` | E2 | `highlight` from the address |
| `apps/berth/src/views/settings/parts.ts` (new, + test) | E3 | `PARTS`, `normalize`, `searchParts`, `isConfiguration` |
| `apps/berth/src/views/settings/summaries.ts` (new, + test) | E3 | `partSummary`, `shownBarKinds` |
| `apps/berth/src/views/settings/preview/geometry.ts` (new, + test) | E4 | `previewGeometry` |
| `apps/berth/src/views/settings/preview/ScreenPreview.tsx`, `preview.css` (new, + tests) | E4 | the drawing and its zones |
| `apps/berth/src/views/settings/TitleBar.tsx`, `PartList.tsx`, `PageView.tsx` (new), `PartList.test.tsx` (new) | E5 | the shell |
| `apps/berth/src/views/settings/SettingsWindow.tsx`, `SettingsWindow.test.tsx`, `settings.css`, `settings.css.test.ts` (new) | E5, E6, E9 | layout, pane entrance, highlight |
| `apps/berth/src/views/settings/Sidebar.tsx` | E5 | deleted |
| `apps/berth/src/views/settings/Page.tsx`, `controls/Group.tsx`, `controls/controls.css` | E6, E9 | cards of rows, `crumb`, `target` |
| `apps/berth/src/views/settings/pages/Widgets.tsx` (+ test), `AddWidget.tsx` (deleted), `pages.css` | E7 | placed tiles, gallery button |
| `apps/berth/src/views/settings/pages/SnapPreview.tsx` (new), `Windows.tsx` (+ test) | E8 | snap preview |
| `apps/berth/src/views/settings/pages/Weather.tsx`, `Aircraft.tsx`, `Lol.tsx` (+ tests) | E9 | breadcrumb, target card |
| `tools/render/settings.cjs`, `apps/berth/README.md`, `apps/berth/AGENTS.md` | E10 | render size, docs |

---

### Task E1: Open settings with a highlight, on every page, at the mockup size (Rust)

**Files:**
- Create: `apps/berth/src-tauri/src/windows/settings.rs` — move here from `windows.rs` the settings section: `SETTINGS_LABEL` (line 24), `SETTINGS_PAGE_EVENT` (27), `SettingsPage` (52–91), `SettingsOpening`, `settings_opening`, `open_settings`, `create_settings`, `close_settings`, `open_settings_later` (209–296). `//!` doc on the module.
- Modify: `apps/berth/src-tauri/src/windows.rs` (`mod settings;` and `pub use settings::{close_settings, open_settings, open_settings_later, SettingsJump, SettingsPage};` plus `pub(crate) use settings::SETTINGS_LABEL;` — `front.rs:16` imports it), `windows/tests.rs` (the settings tests move to `settings.rs`'s `#[cfg(test)] mod tests`; delete `windows/tests.rs` and its `mod tests;` if nothing else is left in it), `commands/mod.rs:62-66`, `app.rs:211`, `main.rs:72`, `capabilities/settings.json` (+ `"core:window:allow-minimize"`, and say so in its `description`).
- Unchanged: `startup.rs` (`settings_at_start` still returns `Option<SettingsPage>`; `app.rs` converts with `.into()`).

**Interfaces (produces):**

```rust
/// A page of the settings window.            (serde lowercase, as today)
pub enum SettingsPage { #[default] Appearance, TopBar, Dock, Widgets, Weather, Aircraft, Lol, Windows, General, About }

/// Where the settings window goes, and whether the page's target card is lit (a widget menu's « Réglages de X… »).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsJump { pub page: SettingsPage, pub highlight: bool }
impl From<SettingsPage> for SettingsJump { /* highlight: false */ }

enum SettingsOpening { Create(SettingsJump), Show(Option<SettingsJump>) }
fn settings_opening(exists: bool, jump: Option<SettingsJump>) -> SettingsOpening;
/// The query of a new window's address after `view=settings&`: `page=<page>`, plus `&highlight=1` when lit.
fn settings_query(jump: SettingsJump) -> String;
/// The window's logical size: the mockup's 1200 × 800, shrunk to the work area minus 48 px each way.
fn settings_size(work_width: f64, work_height: f64) -> (f64, f64);
pub fn open_settings(app: &AppHandle, jump: Option<SettingsJump>);
pub fn open_settings_later(app: &AppHandle, jump: Option<SettingsJump>);

// commands/mod.rs
#[tauri::command]
pub async fn open_settings(app: AppHandle, page: Option<SettingsPage>, highlight: Option<bool>);
// → windows::open_settings_later(&app, page.map(|page| SettingsJump { page, highlight: highlight.unwrap_or(false) }))
```

The event `berth://settings-page` now carries the `SettingsJump` (`{"page":"weather","highlight":true}`). A new window's address is `index.html?view=settings&{settings_query(jump)}{theme_query}`.

- [ ] **Step 1: Write the failing tests** in `settings.rs`'s test module (moved ones keep their names):
  - `page_names_match_the_strings_the_views_use`: add `(SettingsPage::Lol, "lol")` and `(SettingsPage::About, "about")` to the table; same three asserts (`as_str`, `to_string`, `from_str`).
  - `a_new_window_starts_on_the_requested_page`: `settings_opening(false, Some(SettingsPage::Widgets.into()))` == `Create(SettingsJump { page: Widgets, highlight: false })`.
  - `a_new_window_without_a_page_starts_on_appearance`: `settings_opening(false, None)` == `Create(SettingsJump::default())` and `SettingsJump::default().page == Appearance`.
  - `an_open_window_switches_to_the_requested_page_and_keeps_the_highlight`: `settings_opening(true, Some(SettingsJump { page: Weather, highlight: true }))` == `Show(Some(SettingsJump { page: Weather, highlight: true }))`.
  - `an_open_window_without_a_page_keeps_its_page`: unchanged.
  - `a_jump_reaches_the_view_as_page_and_highlight`: `serde_json::to_string(&SettingsJump { page: SettingsPage::Weather, highlight: true }).unwrap()` == `r#"{"page":"weather","highlight":true}"#`.
  - `the_address_carries_the_page_and_only_a_wanted_highlight`: `settings_query(SettingsJump { page: Lol, highlight: true })` == `"page=lol&highlight=1"`; `settings_query(SettingsPage::Appearance.into())` == `"page=appearance"`.
  - `the_window_is_the_mockup_size_on_a_large_screen`: `settings_size(1920.0, 1032.0)` == `(1200.0, 800.0)`.
  - `the_window_shrinks_to_a_small_work_area`: `settings_size(1093.0, 590.0)` == `(1045.0, 542.0)`.
- [ ] **Step 2: Run** `tools/win/berth-win cargo test -p berth settings` — FAIL (no `Lol`, no `SettingsJump`, no `settings_query`, no `settings_size`).
- [ ] **Step 3: Implement.** `settings_size` = `(1200f64.min(work_width - 48.0), 800f64.min(work_height - 48.0))`. In `create_settings`, read the primary monitor from `berth_shell::monitors()` (`primary == true`), its logical work size is `(work.2 as f64 / dpi_scale, work.3 as f64 / dpi_scale)` (`dpi_scale` is 1.0 at 96 DPI, `crates/berth-shell/src/monitors.rs:33`); without one use `(1200.0, 800.0)`; pass the result to `.inner_size(w, h)` (replacing `780.0, 500.0`). `Show` emits the whole jump (not only the page) when it has one; `unminimize`/`show`/`set_focus` unchanged. `app.rs:211` → `windows::open_settings(app.handle(), Some(page.into()))`; `main.rs:72` unchanged (`None`). Update the rustdoc of the command (« on `page` when given, its target card lit when `highlight` »).
- [ ] **Step 4: Run** `tools/win/berth-win cargo test -p berth settings` and `tools/win/berth-win cargo test -p berth allow_list` — PASS; `tools/win/berth-win cargo clippy --workspace --all-targets -- -D warnings` clean.
- [ ] **Step 5: Full gate** (the view still passes: `ipc.ts` sends `{ page }` as before). **Commit** `feat: open settings on any page with a highlight, at the mockup size`.

### Task E2: The view reads the jump

**Files:**
- Create: `apps/berth/src/views/settings/jump.ts`, `apps/berth/src/views/settings/jump.test.tsx` (`// @vitest-environment jsdom`, for the hook)
- Modify: `apps/berth/src/lib/ipc.ts:231-235`, `apps/berth/src/lib/ipc.test.ts:91`, `apps/berth/src/views/settings/SettingsWindow.tsx` (listener, `highlight` prop; `isSettingsPage`/`PAGES` move to `jump.ts`), `apps/berth/src/App.tsx:9,39-41`, `SettingsWindow.test.tsx` (« an open window switches… »)

**Interfaces (produces):**

```ts
// lib/ipc.ts
/** What comes with a settings page: `highlight` lights the page's target card (a widget menu's « Réglages de X… »). */
export interface SettingsOpenOptions { highlight?: boolean }
openSettings: (page?: SettingsPage, options?: SettingsOpenOptions) =>
  invoke<void>("open_settings", options?.highlight ? { page, highlight: true } : { page }),

// views/settings/jump.ts
export const HIGHLIGHT_MS = 1200;
export interface SettingsJump { page: SettingsPage; highlight: boolean }
export function isSettingsPage(value: unknown): value is SettingsPage;     // moved, same list incl. "lol"
export function parseSettingsJump(payload: unknown): SettingsJump | null;  // exactly { page: SettingsPage, highlight: boolean }
/** Whether the target card is lit now, a key that changes at each lighting (to replay the ring), and `light`. */
export function useTargetHighlight(initial: boolean): { lit: boolean; key: number; light: () => void };

// SettingsWindow
export function SettingsWindow({ page, highlight }: { page: SettingsPage; highlight?: boolean | undefined });
// App.tsx: <SettingsWindow page={…} highlight={params.get("highlight") === "1"} />
```

`useTargetHighlight`: `lit` starts at `initial`; `light()` sets `lit` and increments `key`; an effect keyed on `key` (and `lit`) clears `lit` after `HIGHLIGHT_MS` and clears its timer on cleanup.

- [ ] **Step 1: Failing tests.**
  - `ipc.test.ts`: keep `[() => intents.openSettings("dock"), "open_settings", { page: "dock" }]`; add `[() => intents.openSettings("weather", { highlight: true }), "open_settings", { page: "weather", highlight: true }]` and `[() => intents.openSettings("lol", { highlight: false }), "open_settings", { page: "lol" }]`.
  - `jump.test.tsx` `parseSettingsJump reads only the payload Rust sends`: `{ page: "weather", highlight: true }` → same object; `{ page: "lol", highlight: false }` → same; `"widgets"` → `null`; `{ page: "nowhere", highlight: true }` → `null`; `{ page: "dock" }` → `null`; `null` → `null`.
  - `jump.test.tsx` `a lit highlight goes out after 1.2 s and can be lit again` (fake timers, `renderHook`): `useTargetHighlight(true)` → `lit` true; advance 1199 ms → true; 1 ms → false; `act(light)` → `lit` true and `key` grew by 1; advance 1200 ms → false. `useTargetHighlight(false)` → `lit` false.
  - `SettingsWindow.test.tsx`: rename « an open window switches to the page Rust sends, and ignores anything else » to keep its intent with the new payload: `{ page: "widgets", highlight: false }` → heading « Widgets »; then `"about"` (old string) and `{ page: "nowhere", highlight: false }` → heading stays « Widgets ».
- [ ] **Step 2: Run** `pnpm --filter @berth/app exec vitest run src/lib/ipc.test.ts src/views/settings` — FAIL.
- [ ] **Step 3: Implement.** The settings listener calls `parseSettingsJump`; on a jump it sets the page and, when `highlight`, calls `light()`. `lit`/`key` are only stored here; Task E9 renders them.
- [ ] **Step 4: Run** the same — PASS.
- [ ] **Step 5: Full gate. Commit** `feat: read the page and its highlight in the settings view`.

### Task E3: Parts, search and summaries (pure)

**Files:**
- Create: `apps/berth/src/views/settings/parts.ts`, `parts.test.ts`, `summaries.ts`, `summaries.test.ts`

**Interfaces (produces):**

```ts
// parts.ts
/** One entry of the part list: page, label, the 24 × 24 icon path, search keywords, and whether it is a widget's configuration (folded under Widgets). */
export interface Part { page: SettingsPage; label: string; icon: string; keywords: string; configuration?: true }
export const PARTS: readonly Part[];
export function isConfiguration(page: SettingsPage): boolean;      // weather | aircraft | lol
export function normalize(text: string): string;                   // lower case, NFD, diacritics removed (/\p{Diacritic}/gu)
/** The pages whose label + keywords contain every word of `query` (normalized), in PARTS order; every page for a blank query. */
export function searchParts(query: string): SettingsPage[];

// summaries.ts
/** The settings' bar widgets that have a bar view, in bar order. */
export function shownBarKinds(chosen: readonly string[]): string[];   // filters by barManifests() kinds
/** The state line shown at the right of a main part's row; "" for the configuration pages. */
export function partSummary(page: SettingsPage, snapshot: Snapshot): string;
```

`PARTS`, in this order, labels and icons exactly as today's `Sidebar.tsx:5-30` `ENTRIES`, keywords (French, lower case):

| page | label | keywords |
|---|---|---|
| appearance | Apparence | `thème couleur accent principale transparence verre opaque translucide animations mouvement clair sombre` |
| topbar | Barre du haut | `barre haut hauteur taille centre` |
| dock | Dock | `dock taille espacement loupe masquer écrans gestionnaire fichiers explorateur icônes` |
| widgets | Widgets | `widgets tuiles taille verrouiller disposition ajouter galerie bureau` |
| weather (configuration) | Météo | `météo ville prévision open-meteo` |
| aircraft (configuration) | Avions | `avions vols rayon maison coordonnées adsb clé` |
| lol (configuration) | League of Legends | `league legends lol rang file classée solo flex` |
| windows | Fenêtres | `fenêtres marge raccourcis aimantation placement plein écran ctrl alt` |
| general | Général | `général démarrage lancer recherche alt espace quitter` |
| about | À propos | `à propos version mise à jour` |

Summary formats (the spec's examples, completed; `%` and `px` after a normal space, as `Range` shows them):

| page | rule | example |
|---|---|---|
| appearance | `{Auto|Clair|Sombre} · ` + (`glassPct === 0` ? `Opaque` : `Transparence {glassPct} %`) | « Sombre · Transparence 40 % » |
| topbar | `{barPct} % · ` + n = `shownBarKinds(barWidgets).length`: 0 `aucun widget`, 1 `1 widget`, else `{n} widgets` | « 100 % · 2 widgets » |
| dock | `{dockPct} %` + (`dockHide === "always"` ? ` · masqué` : ``) | « 100 % · masqué » |
| widgets | n = `snapshot.tiles.length`: 0 `aucun sur le bureau`; else `{n} sur le bureau` + (locked ? (n === 1 ? ` · verrouillé` : ` · verrouillés`) : ``) | « 4 sur le bureau · verrouillés » |
| windows | `marge {windowGap} px` | « marge 10 px » |
| general | autostart ? `au démarrage` : `manuel` | « au démarrage » |
| about | `snapshot.appVersion` | « 0.1.0 » |
| weather, aircraft, lol | `""` | |

- [ ] **Step 1: Failing tests.**
  - `parts.test.ts`:
    - `normalize folds case and accents`: `normalize("Météo À propos")` === `"meteo a propos"`.
    - `a blank query lists every page in order`: `searchParts("")` and `searchParts("   ")` === `["appearance","topbar","dock","widgets","weather","aircraft","lol","windows","general","about"]`.
    - `search finds parts by label and keywords, with or without accents` (table): `"dock"` → `["dock"]`; `"couleur"` → `["appearance"]`; `"démarrage"` and `"demarrage"` → `["general"]`; `"meteo"` → `["weather"]`; `"ville"` → `["weather"]`; `"taille"` → `["topbar","dock","widgets"]`; `"widgets"` → `["widgets"]`; `"MARGE"` → `["windows"]`; `"dock taille"` → `["dock"]`; `"xyz"` → `[]`.
    - `the configuration pages are the three widgets`: `PARTS.filter(p => p.configuration).map(p => p.page)` === `["weather","aircraft","lol"]`, and `isConfiguration` agrees for all ten pages.
  - `summaries.test.ts` (fixture `snapshot` from `./testing`, overriding with spreads):
    - `the fixture's summaries`: appearance `"Auto · Opaque"`, topbar `"100 % · 2 widgets"`, dock `"100 %"`, widgets `"5 sur le bureau"`, windows `"marge 10 px"`, general `"au démarrage"`, about `"0.1.0"`, weather/aircraft/lol `""`.
    - `appearance names the theme and the transparency`: `{ theme: "dark", glassPct: 40 }` → `"Sombre · Transparence 40 %"`; `{ theme: "light", glassPct: 100 }` → `"Clair · Transparence 100 %"`.
    - `the top bar counts only the widgets it can show`: `barWidgets: ["music"]` → `"100 % · 1 widget"`; `[]` → `"100 % · aucun widget"`; `["music","nope"]` → `"100 % · 1 widget"`; `barPct: 125` → `"125 % · 2 widgets"`.
    - `the dock says masqué only when it always hides`: `always` → `"100 % · masqué"`; `touching` → `"100 %"`.
    - `widgets count the tiles and say when they are locked`: locked → `"5 sur le bureau · verrouillés"`; one tile + locked → `"1 sur le bureau · verrouillé"`; no tile + locked → `"aucun sur le bureau"`.
    - `windows and general`: `windowGap: 0` → `"marge 0 px"`; `autostart: false` → `"manuel"`.
- [ ] **Step 2: Run** `pnpm --filter @berth/app exec vitest run src/views/settings/parts.test.ts src/views/settings/summaries.test.ts` — FAIL.
- [ ] **Step 3: Implement** (no React in these files).
- [ ] **Step 4: Run** — PASS.
- [ ] **Step 5: Full gate. Commit** `feat: summarise and search the parts of the settings`.

### Task E4: The screen preview

**Files:**
- Create: `apps/berth/src/views/settings/preview/geometry.ts`, `geometry.test.ts`, `ScreenPreview.tsx`, `ScreenPreview.test.tsx`, `preview.css`, `preview.css.test.ts`

**Interfaces (produces):**

```ts
// geometry.ts — preview pixels, origin top left of the 440 × 266 drawing (Reglages.dc.html renderVals)
export const PREVIEW = { width: 440, height: 266 } as const;
export interface Rect { x: number; y: number; w: number; h: number }
export type Zone = "appearance" | "topbar" | "dock" | "widgets" | "windows";
export interface PreviewGeometry {
  barH: number;
  chips: { kind: string; w: number; accent: boolean }[];
  tiles: Rect[];                 // always four
  win: Rect;
  dock: { icon: number; gap: number; h: number; bottom: number; hidden: boolean };
  zones: Record<Zone, Rect>;
}
export function previewGeometry(settings: SettingsView, barKinds: readonly string[]): PreviewGeometry;
/** The zone that shows `page` as chosen: its own, Widgets for a widget's configuration, none for Général and À propos. */
export function zoneOf(page: SettingsPage): Zone | null;

// ScreenPreview.tsx
export function ScreenPreview(props: { settings: SettingsView; page: SettingsPage; onSelect: (page: SettingsPage) => void }): JSX.Element;
```

Geometry (all `Math.round` as written):
- `bar = round(9 × barPct / 100)`, `barH = bar + 6`; `chips = barKinds.map(k => ({ kind: k, w: k === "music" ? 34 : 22, accent: k === "music" }))`.
- `tw = round(34 × widgetPct / 100)`; tiles from `[[0,0,1,1],[1,0,2,1],[0,1,2,2],[2,1,1,1]]` as `[c, r, cw, ch]` → `{ x: 8 + c(tw+4), y: barH + 2 + r(tw+4), w: cw·tw + (cw−1)·4, h: ch·tw + (ch−1)·4 }`.
- `win = { x: 170, y: barH + 24, w: 200, h: 128 }`.
- `icon = round(12 × dockPct / 100)`, `gap = round(dockGap / 4)`, `h = icon + 8`, `hidden = dockHide === "always"`, `bottom = hidden ? −round(h / 2) : 6` (spec: « à moitié sorti s'il se cache »).
- zones: `topbar {2, 1, 436, barH}`; `appearance {4, barH + 2, 432, 214}`; `widgets {4, barH − 2, 3·tw + 20, 3·tw + 20}`; `windows {170 − windowGap/2 − 2, win.y − 4, 200 + windowGap + 4, 136}`; `dock {130, 266 − 2 − (h + 10), 180, h + 10}`.

Drawing (`ScreenPreview`, root `<div className="berth-pv" aria-hidden="true" data-glass={settings.glassPct > 0 ? "on" : undefined}>`, every size as inline `style` from the geometry): the wall (`--set-wall`, Task E8 defines it in `settings.css`; here use it), the bar `.berth-pv-bar` (accent mark 7 × 4, a 26 × 3 `--at-ink2` line, the chips, a 30 × 3 line on the right), four `.berth-pv-tile`, the window `.berth-pv-win` (`--at-pane`, `--at-line2` border, 10 px `--at-card` title strip, shadow `0 8px 18px -8px #0009`), the dock `.berth-pv-dock` (`data-hidden` when hidden, centred, `padding: 4px 6px`, radius 8, six icons: `var(--at-coral)`, `#e0a64a`, `#5b8def`, `#3a3632`, `#f2c94c`, `#8a847c`). Surfaces (bar, tiles, dock): `var(--at-card)` with a `--at-line2` border; under `.berth-pv[data-glass="on"]` `var(--translucent-fill)` (the tiles' own fill at this slider, `styles/berth.css:122-125`) and a `1px solid rgb(255 255 255 / 25%)` rim. Then the zones, in this DOM order (stacking): appearance, windows, widgets, topbar, dock — each `<button type="button" tabIndex={-1} className="berth-pv-zone" data-part={zone} data-current={zoneOf(page) === zone ? "" : undefined} onClick={() => onSelect(zone)}>` (radius 8, 2 px transparent border).

`preview.css`: `.berth-pv` 440 × 266, radius 12, `overflow: hidden`, border `--at-line2`. `.berth-pv-zone:hover, .berth-pv-zone[data-current]` → `border-color: var(--at-coral); background: color-mix(in oklab, var(--at-coral) 12%, transparent)` (spec: the placement preview's frame and fill). Transitions: `[data-motion="full"] .berth-pv *` → `left, top, width, height, bottom, gap, background-color, border-color, opacity` over `var(--dur-resize, 260ms) var(--ease-pop, cubic-bezier(.34, 1.3, .64, 1))`; `[data-motion="reduced"] .berth-pv *` → `background-color, border-color, opacity` over `var(--dur-fade, 150ms) ease-out`; nothing for `none`.

- [ ] **Step 1: Failing tests.**
  - `geometry.test.ts` (`settingsWith` from `../testing`):
    - `the fixture's screen`: `barH` 15; `tiles` `[{8,17,34,34},{46,17,72,34},{8,55,72,72},{84,55,34,34}]`; `win` `{170,39,200,128}`; `dock` `{icon:12,gap:3,h:20,bottom:6,hidden:false}`; zones `topbar {2,1,436,15}`, `appearance {4,17,432,214}`, `widgets {4,13,122,122}`, `windows {163,35,214,136}`, `dock {130,234,180,30}`.
    - `sizes follow the bar, tiles and dock`: `barPct 150, widgetPct 150` → `barH` 20, `tiles[1]` `{63,22,106,51}`; `dockPct 75, dockGap 24` → `icon 9, gap 6, h 17`.
    - `a dock that always hides is half out`: `dockHide "always"` → `hidden true, bottom −10` (h 20); with `dockPct 75` (h 17) → `bottom −9`.
    - `the window zone follows the margin`: `windowGap 0` → `{168,35,204,136}`; `windowGap 24` → `{156,35,228,136}`.
    - `chips`: `previewGeometry(settingsWith(), ["music","network"]).chips` → `[{kind:"music",w:34,accent:true},{kind:"network",w:22,accent:false}]`.
    - `zoneOf`: appearance→appearance, topbar→topbar, dock→dock, widgets/weather/aircraft/lol→widgets, windows→windows, general/about→null.
  - `ScreenPreview.test.tsx` (jsdom):
    - `the drawing follows the settings`: `settingsWith({ barPct: 150, widgetPct: 150 })` → `.berth-pv-bar` `style.height` `"20px"`, four `.berth-pv-tile`, the first `style.width` `"51px"`; `dockHide "always"` → `.berth-pv-dock` `data-hidden="true"`; `glassPct 40` → `.berth-pv` `data-glass="on"`, `glassPct 0` → none; fixture → two chips.
    - `a zone opens its part`: clicking each `[data-part]` calls `onSelect` with appearance, windows, widgets, topbar, dock.
    - `the chosen part's zone is framed`: page `weather` → only `[data-part="widgets"]` has `data-current`; page `general` → none has.
    - `the preview is out of the tab order and hidden from assistive tech`: root `aria-hidden="true"`; every zone `tabIndex === -1`; `screen.queryAllByRole("button")` is empty.
  - `preview.css.test.ts` (`?inline`): the hover/current rule contains `border-color: var(--at-coral)` and `color-mix(in oklab, var(--at-coral) 12%, transparent)`; every rule with `transition` naming `left|top|width|height|bottom|gap` has `[data-motion="full"]` in its selector; the full transition reads `--dur-resize` and `--ease-pop`; no `prefers-reduced-motion`; `[data-glass="on"]` rules use `var(--translucent-fill)` and `rgb(255 255 255 / 25%)`.
- [ ] **Step 2: Run** `pnpm --filter @berth/app exec vitest run src/views/settings/preview` — FAIL.
- [ ] **Step 3: Implement.** Import `preview.css` from `ScreenPreview.tsx`.
- [ ] **Step 4: Run** — PASS.
- [ ] **Step 5: Full gate. Commit** `feat: draw the screen preview of the settings from the snapshot`.

### Task E5: The new shell — title bar, search, left column, part list, page pane

**Files:**
- Create: `apps/berth/src/views/settings/TitleBar.tsx`, `PartList.tsx`, `PartList.test.tsx`, `PageView.tsx` (the page switch now in `SettingsWindow.tsx:72-86`, moved as is), `settings.css.test.ts`
- Modify: `apps/berth/src/views/settings/SettingsWindow.tsx`, `settings.css`, `SettingsWindow.test.tsx`
- Delete: `apps/berth/src/views/settings/Sidebar.tsx` (R6's disclosure tests move to `PartList.test.tsx`)

**Interfaces (produces):**

```ts
// TitleBar.tsx
/** The 48 px title bar: logo and « Réglages », the centred 380 px search, minimise and close. Only the brand and the empty middle cells drag the window. */
export function TitleBar(props: { query: string; onQuery: (query: string) => void }): JSX.Element;
// PartList.tsx
/** The parts of Berth: 52 px rows with an icon chip, label and live summary; « Configuration » folded under Widgets; while searching, only the hits. */
export function PartList(props: { page: SettingsPage; query: string; snapshot: Snapshot | undefined; onSelect: (page: SettingsPage) => void }): JSX.Element;
// PageView.tsx
export function PageView(props: { page: SettingsPage; snapshot: Snapshot | undefined }): JSX.Element | null;
```

Layout (Reglages.dc.html lines 23-66): `.berth-settings` is a grid `grid-template-rows: 48px minmax(0, 1fr)`, `grid-template-columns: 480px minmax(0, 1fr)`, radius 14, background `--at-pane`, border `--at-line2` (R2's glass rules stay). Inside: `TitleBar` (spans both columns), `<div className="berth-set-left">` (padding 20, gap 16, flex column, `--at-side`, right border `--at-line`, `overflow-y: auto` for small work areas) holding `ScreenPreview`, `<p className="berth-set-help">` (12 px, `--at-ink2`, `margin-top: -8px`) with « Cliquez une partie de l'écran pour la régler. L'aperçu suit chaque changement. », and `PartList`; then `<main className="berth-set-main">` (padding `28px 32px`, `overflow-y: auto`) holding `<div className="berth-set-pane" key={page}>` (flex column, gap 18) with `PageView`.

TitleBar: `<header className="berth-set-title">` grid `1fr 380px 1fr`, `--at-side`, bottom border `--at-line`. Left cell `data-tauri-drag-region` with `Logo size={18}` and « Réglages » (14 px, 600). Centre `<label className="berth-set-search">` (380 × 32, radius 9, `--at-well`, border `--at-line`, padding `0 12px`, gap 8) with the 14 px magnifier (`circle cx 11 cy 11 r 7`, `M20 20l-3.5-3.5`) and `<input type="search" aria-label="Chercher un réglage" placeholder="Chercher un réglage (dock, couleur, démarrage…)">` (13 px, no border, transparent). Right cell: a flex-1 `data-tauri-drag-region` spacer, then two 46 × 48 buttons: « Réduire les réglages » (`getCurrentWindow().minimize()` from `@tauri-apps/api/window`, failure logged like `send`) with the `M2 6h8` glyph, and « Fermer les réglages » (`send("close_settings", intents.closeSettings())`, the cross that lived in `SettingsWindow.tsx:65-74`, `M2.5 2.5l7 7M9.5 2.5l-7 7` 12 × 12 glyph). The search input and both buttons are **siblings** of the drag cells, never inside one: `settings.css:23-26` gives every child of a drag region `pointer-events: none`.

Search behaviour (in `SettingsWindow`): `query` state; on each change, `const hits = searchParts(query)`; when the query is not blank and `hits[0]` exists, `setPage(hits[0])`. Escape in the field (`onKeyDown`): `preventDefault`, `onQuery("")`; the page stays. The focus is never moved.

PartList: `<nav aria-label="Parties de Berth">`. A main row is `<button type="button" className="berth-part" aria-current={…} aria-labelledby={labelId} aria-describedby={summaryId}>` with `<span className="berth-part-chip">` (30 × 30, radius 8, `--at-raise`; current: `--at-coral` background and `--at-coral-ink` stroke) holding the 16 px icon, `<span id={labelId} className="berth-part-label">` (14 px, 600, flex 1) and `<span id={summaryId} className="berth-part-sum">` (12 px, `--at-ink2`, nowrap) with `partSummary(page, snapshot)` (empty while there is no snapshot). Rows 52 px high, gap 12, padding `0 12px`, radius 10, gap 4 between rows; hover and current background `--at-raise`. A configuration page counts as current for its own sub-row only.
- Query blank: after the Widgets row, `<button className="berth-part-group" aria-expanded={open}>` « Configuration » with a chevron (rotates 90° when open, transition `transform var(--dur-fade, 150ms)` under `full` only), then when open the three `berth-part-sub` rows (36 px, `padding-left: 54px`, 13 px label, 14 px icon, no chip, no summary). `open` starts as `isConfiguration(page)` and turns on whenever `page` becomes a configuration page (R6).
- Query not blank: no disclosure; the main rows whose page is in `hits`, plus the Widgets row when any configuration page is a hit, each hit configuration page as a sub-row under it; nothing else. No hit: `<p className="berth-part-none">Aucun réglage ne correspond.</p>` (13 px, `--at-ink2`, padding `8px 12px`).

Pane entrance (`settings.css`):

```css
[data-motion="full"] .berth-set-pane { animation: berth-pane-in 220ms var(--ease-out-soft, cubic-bezier(0.2, 0.8, 0.2, 1)) both; }
@keyframes berth-pane-in { from { opacity: 0; transform: translateX(10px); } }
[data-motion="reduced"] .berth-set-pane { animation: berth-pane-fade var(--dur-fade, 150ms) ease-out both; }
@keyframes berth-pane-fade { from { opacity: 0; } }
```

Glass (append next to R2's rules): under `:root[data-surface="translucent"] .berth-settings[data-glass="on"]`, `.berth-set-title` and `.berth-set-left` get `color-mix(in oklab, var(--at-ink) 4%, transparent)` (R2's sidebar wash) and `.berth-set-search` `color-mix(in oklab, var(--at-ink) 6%, transparent)`. Remove the old `.berth-set-side`, `.berth-set-brand`, `.berth-nv*`, `.berth-set-close` rules (and R6's disclosure rules for the sidebar).

- [ ] **Step 1: Failing tests.**
  - `PartList.test.tsx` (fixture snapshot):
    - `lists the seven parts in the mockup order, Configuration folded under Widgets`: `within(nav).getAllByRole("button")` accessible names (use `getAllByRole` then `.getAttribute("aria-labelledby")` → text, or query by name) === `["Apparence","Barre du haut","Dock","Widgets","Configuration","Fenêtres","Général","À propos"]`; Configuration `aria-expanded="false"`.
    - `each row shows its live summary`: `within(getByRole("button", { name: "Barre du haut" })).getByText("100 % · 2 widgets")`; Apparence `"Auto · Opaque"`; À propos `"0.1.0"`; a row's `aria-describedby` points at its summary.
    - `only the current part is marked`: page `dock` → only « Dock » has `aria-current="page"`.
    - `Configuration opens and closes, and is open on a widget's page`: page `appearance` → click « Configuration » → `aria-expanded="true"` and « Météo », « Avions », « League of Legends » appear; click again → gone. Page `weather` → open, « Météo » `aria-current="page"`. Rerender from `appearance` to `lol` → open.
    - `a query shows only the hits`: query `"meteo"` → buttons `["Widgets","Météo"]`, no « Configuration »; query `"dock"` → `["Dock"]`; query `"xyz"` → no button, text « Aucun réglage ne correspond. ».
    - `clicking a row selects its page`: click « Fenêtres » → `onSelect("windows")`.
  - `SettingsWindow.test.tsx` (replace the two sidebar tests; keep the others):
    - `the part list switches pages and marks the current one`: same loop as today over the seven labels, by accessible name, `current()` rewritten to read `aria-labelledby` text instead of `textContent`.
    - `a preview zone opens its page`: click `[data-part="dock"]` → heading « Dock ».
    - `typing in the search opens the first hit and keeps the focus`: focus the searchbox, change to `"couleur"` → heading « Apparence »; `"demarrage"` → « Général »; `document.activeElement` is the searchbox.
    - `Escape empties the search and keeps the page`: `"dock"` → « Dock »; keyDown Escape → value `""`, heading « Dock », all seven parts listed, `callsTo("close_settings")` empty.
    - `a search without hit says so and keeps the page`: `"xyz"` → « Aucun réglage ne correspond. », heading unchanged.
    - `the search sits in the title bar, outside any drag region`: searchbox placeholder === `"Chercher un réglage (dock, couleur, démarrage…)"`, `closest("[data-tauri-drag-region]")` is `null`, `closest(".berth-set-title")` is not; same for both window buttons.
    - `the help line is under the preview`: text « Cliquez une partie de l'écran pour la régler. L'aperçu suit chaque changement. » is the next sibling of `.berth-pv`.
    - `the minimise button minimises the window`: `vi.mock("@tauri-apps/api/window", …)` with a `minimize` spy; click « Réduire les réglages » → called once.
    - `a page change remounts the pane so it enters again`: keep the `.berth-set-pane` node, click « Dock » → the new `.berth-set-pane` is a different node.
    - « every control is reachable by keyboard and labelled »: add `"searchbox"` to the role list; otherwise unchanged.
  - `settings.css.test.ts` (`?inline` of `settings.css`): `[data-motion="full"] .berth-set-pane` has `220ms` and `--ease-out-soft`; `berth-pane-in` keyframes contain `opacity: 0` and `translateX(10px)`; `[data-motion="reduced"] .berth-set-pane` reads `--dur-fade` and `berth-pane-fade` has no `transform`; no `[data-motion="none"] .berth-set-pane` rule; no `prefers-reduced-motion`; `.berth-part {` has `height: 52px`; `.berth-part-chip {` has `width: 30px` and `height: 30px`; the current chip uses `var(--at-coral)`; `.berth-set-search {` has `width: 380px`; `.berth-set-left {` has `overflow-y: auto`; grid columns `480px minmax(0, 1fr)`.
- [ ] **Step 2: Run** `pnpm --filter @berth/app exec vitest run src/views/settings` — FAIL.
- [ ] **Step 3: Implement.** `SettingsWindow` keeps its root hooks (R2), the `useGlass` call and `data-glass`; it renders `TitleBar`, the left column and the pane. Update the component's TSDoc (1200 × 800 card, radius 14; layout). Delete `Sidebar.tsx`.
- [ ] **Step 4: Run** the same plus `pnpm --filter @berth/app exec vitest run src/lib/motion.css.test.ts` — PASS.
- [ ] **Step 5: Full gate. Commit** `feat: lay the settings out around a preview of the screen`.

### Task E6: Pages as cards of rows

**Files:**
- Modify: `apps/berth/src/views/settings/Page.tsx`, `controls/Group.tsx`, `settings.css` (`.berth-set-head`, `.berth-set-body`, `.berth-group`, `.berth-row`), `controls/controls.css` (`.berth-switch-row` padding), `pages/pages.css` (`.berth-keys` padding), `settings.css.test.ts`

**Interfaces (produces):**

```ts
/** A settings page: an optional breadcrumb, its title and subtitle (which drag the window), then its content. */
export function Page(props: { title: string; subtitle: string; crumb?: string; children: ReactNode }): JSX.Element;
/** A card of settings rows; `target` marks the card a widget menu lights (Task E9). */
export function Group(props: { children: ReactNode; target?: boolean }): JSX.Element;   // data-target="" when target
```

CSS (Reglages.dc.html card rows): `.berth-set-head` (keeps `data-tauri-drag-region`, as `apps/berth/AGENTS.md` asks) flex column gap 4, no own padding (the main column pads); `h1` 26 px, line-height 1.15, 600; subtitle 14 px `--at-ink2`; `.berth-crumb` 12 px `--at-ink2`, margin 0. `.berth-set-body` loses its own scroll and padding (`.berth-set-main` scrolls) and keeps `gap: 18px`. `.berth-group`: radius 12, `background: var(--at-card)`, `border: 1px solid var(--at-line)`; `.berth-row + .berth-row` border `--at-line`; `.berth-row`, `.berth-switch-row`: `padding: 14px 16px`; `.berth-row-label` 14 px; `.berth-keys` `padding: 6px 16px`. Under `:root[data-surface="translucent"] .berth-settings[data-glass="on"] .berth-group` → `background: var(--set-group)` (R2's wash; the opaque card is `--at-card`). `Range` and `Switch` keep their own layout (R5 switch, stacked slider rows).

- [ ] **Step 1: Failing tests.** `settings.css.test.ts`: `/\.berth-group\s*\{[^}]*background: var\(--at-card\)/`, `border: 1px solid var(--at-line)`, `border-radius: 12px`; `.berth-row {` `padding: 14px 16px`; the glass rule above with `var(--set-group)`; `.berth-set-head h1` `font-size: 26px`. `Page`: in `About.test.tsx` add `the title has no breadcrumb outside widget pages` (`container.querySelector(".berth-crumb")` null). Group: in a new `controls/Group.test.tsx` `a target card is marked` (`<Group target>` → `data-target=""`; `<Group>` → no attribute).
- [ ] **Step 2: Run** `pnpm --filter @berth/app exec vitest run src/views/settings` — FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** — PASS; every existing page test (Appearance, TopBar, Dock, Widgets, Weather, Aircraft, Lol, Windows, General, About) unchanged and green.
- [ ] **Step 5: Full gate. Commit** `feat: set the settings pages in cards of rows`.

### Task E7: Widgets page — placed tiles and the gallery

**Files:**
- Modify: `apps/berth/src/views/settings/pages/Widgets.tsx`, `pages/Widgets.test.tsx`, `pages/pages.css` (drop `.berth-add-row`, `.berth-add-sizes`, `.berth-no-room`; add `.berth-placed`, `.berth-accent-button`), `PageView.tsx` (pass `tiles`), `apps/berth/src/lib/ipc.ts` + `capabilities/settings.json` + `build.rs` only if lot C did not already give the settings window `openWidgetGallery` / `allow-open-widget-gallery`
- Delete: `apps/berth/src/views/settings/pages/AddWidget.tsx` (if lot C has not)

**Interfaces:**
- Consumes: lot C `intents.openWidgetGallery()` (assumed name, see Base).
- Produces: `export function Widgets(props: { settings: SettingsView; tiles: readonly TileView[] })`; `export const SIZE_LABELS: Readonly<Record<WidgetSize, string>> = { small: "1×1", wide: "2×1", large: "2×2" }` in `Widgets.tsx` unless lot C exports it.

Page: the « Taille » `Range` group and the lock `Switch` group stay as they are. Then a third `Group` with one `berth-row`: `<span className="berth-row-label">Sur le bureau</span>`, a `<ul className="berth-placed">` (2 columns, gap 8, each `<li>` flex between, padding `10px 12px`, radius 9, `--at-well`, 13 px; name from `registry.find(m => m.kind === tile.kind)?.name ?? tile.kind`, size `SIZE_LABELS[tile.size]` in `--at-ink2`), or `<p className="berth-caption">Aucun widget sur le bureau.</p>` when empty; then `<button type="button" className="berth-accent-button">Ajouter un widget…</button>` (34 px, padding `0 14px`, radius 9, `--at-coral` / `--at-coral-ink`, 13 px 600, `align-self: flex-start`, margin-top 10) → `send("open_widget_gallery", intents.openWidgetGallery())`.

- [ ] **Step 1: Failing tests** in `Widgets.test.tsx` (pass `tiles={snapshot.tiles}` everywhere; delete « add buttons send widget_add; a refusal shows the no-room message »):
  - `the tiles on the desktop are listed with their size`: `within(list).getAllByRole("listitem").map(li => li.textContent)` === `["Horloge1×1","Calendrier1×1","Météo2×1","Musique2×1","Calendrier2×1"]`.
  - `no tile on the desktop says so`: `tiles={[]}` → « Aucun widget sur le bureau. », no list.
  - `« Ajouter un widget… » opens the gallery`: click → `callsTo("open_widget_gallery")` has length 1; `callsTo("widget_add")` empty; no « Petite » button.
- [ ] **Step 2: Run** `pnpm --filter @berth/app exec vitest run src/views/settings/pages/Widgets.test.tsx` — FAIL.
- [ ] **Step 3: Implement**; remove the `widgets-gallery` shot from `tools/render/settings.cjs` (its `scroll` branch reads `.berth-add-row`).
- [ ] **Step 4: Run** — PASS; if Rust changed, `tools/win/berth-win cargo test -p berth allow_list`.
- [ ] **Step 5: Full gate. Commit** `feat: list the placed tiles and open the gallery from settings`.

### Task E8: Fenêtres — the snap preview in the accent

**Files:**
- Create: `apps/berth/src/views/settings/pages/SnapPreview.tsx`
- Modify: `pages/Windows.tsx` (a second row in the margin `Group`), `pages/Windows.test.tsx`, `pages/pages.css`, `settings.css` (`--set-wall`, shared with the screen preview)

**Interfaces (produces):**

```ts
/** Where the frame sits in the 92 px drawing for a window margin of `gap` px: `inset` from the left, top and bottom, `middle` short of the centre. */
export function snapInset(gap: number): { inset: number; middle: number };   // { inset: 6 + gap / 2, middle: gap / 2 }
/** « Aperçu d'aimantation »: the left half as the placement preview draws it (2 px accent frame, 12 % fill), following the margin. */
export function SnapPreview({ gap }: { gap: number }): JSX.Element;
```

Row (Reglages.dc.html lines 115-117): `<div className="berth-row">` with `<span className="berth-row-label">Aperçu d'aimantation</span>`, `<div className="berth-snap" aria-hidden="true">` (relative, 92 px high, radius 10, `overflow: hidden`, `background: var(--set-wall)`, margin-top 10) holding `.berth-snap-frame` (absolute; `left`, `top`, `bottom` = `inset` px, `right: calc(50% + {middle}px)`; radius 8; `border: 2px solid var(--at-coral)`; `background: color-mix(in oklab, var(--at-coral) 12%, transparent)`) and `.berth-snap-win` (absolute, `left: 58%`, top 22, 120 × 56, radius 6, `--at-pane`, border `--at-line2`), then `<span className="berth-row-desc">Cadre et fond transparent dans la couleur principale.</span>`. Frame transitions on `left, top, bottom, right` only under `[data-motion="full"]`, `var(--dur-resize, 260ms) var(--ease-pop, …)`. `--set-wall` in `settings.css`: dark `radial-gradient(400px 260px at 80% 10%, #4a2a22 0%, transparent 70%), #1a1714`; light `radial-gradient(400px 260px at 80% 10%, #f2c7b6 0%, transparent 70%), #e8ded2` (mockup `wall`). The preview follows `settings.windowGap`, the committed value. The shortcuts list and the captions of the page stay.

- [ ] **Step 1: Failing tests** in `Windows.test.tsx`: `snapInset(10)` → `{ inset: 11, middle: 5 }`, `snapInset(0)` → `{ inset: 6, middle: 0 }`; `the snap preview follows the margin`: `windowGap 10` → `.berth-snap-frame` style `left "11px"`, `top "11px"`, `bottom "11px"`, `right "calc(50% + 5px)"`; rerender with 24 → `left "18px"`, `right "calc(50% + 12px)"`; the drawing is `aria-hidden="true"`; the caption is present. CSS (in `settings.css.test.ts`, importing `pages/pages.css?inline` too): `.berth-snap-frame {` has `2px solid var(--at-coral)` and `color-mix(in oklab, var(--at-coral) 12%, transparent)`; its transition rule is under `[data-motion="full"]`.
- [ ] **Step 2: Run** `pnpm --filter @berth/app exec vitest run src/views/settings` — FAIL.
- [ ] **Step 3: Implement**; switch `preview.css` to `var(--set-wall)` if Task E4 inlined the gradients.
- [ ] **Step 4: Run** — PASS.
- [ ] **Step 5: Full gate. Commit** `feat: draw the snap preview in the accent on the windows page`.

### Task E9: Widget pages — breadcrumb and the lit card

**Files:**
- Modify: `pages/Weather.tsx`, `pages/Aircraft.tsx`, `pages/Lol.tsx` (+ their tests), `SettingsWindow.tsx` (pane `data-highlight`, key), `SettingsWindow.test.tsx`, `controls/controls.css` or `settings.css` (target rules), `settings.css.test.ts`
- Modify if lot C is merged: its widget menu entries that call `intents.openSettings("weather" | "aircraft" | "lol")` (find them with `grep -rn 'openSettings("\(weather\|aircraft\|lol\)"' apps/berth/src`) and their tests.

**Interfaces:** Consumes `useTargetHighlight` (E2), `Page.crumb` and `Group.target` (E6).

- Weather: `crumb="Réglages › Widgets › Météo"`, the city `Group target`.
- Aircraft: `crumb="Réglages › Widgets › Avions"`; the three groups become **one** `Group target` (switch « Même lieu que la météo », the house field when shown, « Rayon », the key field), as Widgets.dc.html line 87 draws it; texts unchanged; the caption stays under it.
- Lol: `crumb="Réglages › Widgets › League of Legends"`, the queue `Group target`.
- `SettingsWindow`: `const { lit, key, light } = useTargetHighlight(highlight === true)`; the pane is `<div className="berth-set-pane" key={`${page}:${key}`} data-highlight={lit ? "on" : undefined}>` (a second request for the same page replays both the entrance and the ring).
- CSS:

```css
.berth-group[data-target] { position: relative; }
.berth-group[data-target]::after { content: ""; position: absolute; inset: -1px; border-radius: inherit; pointer-events: none; opacity: 0; }
[data-motion="full"] [data-highlight="on"] .berth-group[data-target]::after { box-shadow: 0 0 0 3px var(--at-coral); animation: berth-target-out 1.2s ease-out forwards; }
[data-motion="reduced"] [data-highlight="on"] .berth-group[data-target]::after { background: color-mix(in oklab, var(--at-coral) 16%, transparent); animation: berth-target-out 1.2s ease-out forwards; }
@keyframes berth-target-out { from { opacity: 1; } to { opacity: 0; } }
```

  Nothing under `none` (spec names `full` and `reduced` only; `none` is instant).

- [ ] **Step 1: Failing tests.**
  - `Weather.test.tsx`, `Aircraft.test.tsx`, `Lol.test.tsx`: `the page says where it sits`: `.berth-crumb` text === `"Réglages › Widgets › Météo"` / `"… › Avions"` / `"… › League of Legends"`; exactly one `[data-target]`; Weather's contains the city field; Lol's contains the « File classée » group; Aircraft: one `.berth-group` contains the « Même lieu que la météo » switch, the « Rayon » slider and the « Clé adsb.lol » field.
  - `SettingsWindow.test.tsx` (`vi.useFakeTimers({ shouldAdvanceTime: true })` in these tests):
    - `a jump with a highlight lights the target card for 1.2 s`: start on appearance; send `{ page: "weather", highlight: true }` → heading « Météo », `.berth-set-pane[data-highlight="on"] [data-target]` exists; advance 1200 ms → no `[data-highlight]`.
    - `asking again replays the ring`: after it went out, the same payload again → lit again on a new `.berth-set-pane` node.
    - `a jump without a highlight lights nothing`: `{ page: "lol", highlight: false }` → no `[data-highlight]`.
    - `a window opened with a highlight lights at once`: `render(<SettingsWindow page="lol" highlight />)` → lit.
  - `settings.css.test.ts`: the full rule has `0 0 0 3px var(--at-coral)` and `1.2s`; the reduced rule has `color-mix(in oklab, var(--at-coral) 16%, transparent)` and no `box-shadow`; no `[data-motion="none"]` target rule.
  - Lot C's menu tests (if merged): « Réglages de Météo… » and « Changer de ville… » → `["open_settings", { page: "weather", highlight: true }]`; « Régler le lieu et le rayon… » and « Réglages de Avions… » (lot C's exact label) → `aircraft`; « Réglages de League of Legends… » → `lol`.
- [ ] **Step 2: Run** `pnpm --filter @berth/app exec vitest run src/views` — FAIL.
- [ ] **Step 3: Implement.** If lot C is not merged yet, leave its menus alone and say in the commit body that lot C must pass `{ highlight: true }`.
- [ ] **Step 4: Run** — PASS.
- [ ] **Step 5: Full gate. Commit** `feat: light the card a widget menu opens in settings`.

### Task E10: Docs, render tool, and the bench (controller)

**Files:**
- Modify: `tools/render/settings.cjs` (viewport 1200 × 800; `waitForSelector(".berth-set-head h1")` stays; add shots `{ name: "search", page: "appearance", query: "dock" }` and `{ name: "search-none", page: "appearance", query: "xyz" }` that `page.fill('input[type="search"]', shot.query)`), `apps/berth/README.md:10` (the « Settings window » bullet: 1200 × 800 clamped to the primary work area minus 48 px, radius 14; title bar with the search, minimise (`core:window:allow-minimize`) and close; the left column's preview and part list; `open_settings(page?, highlight?)`, the event payload `{ page, highlight }`, `&highlight=1` in a new window's address; the pages listed with Widgets' placed tiles and gallery button and Fenêtres' snap preview; LoL page reachable from Rust), `apps/berth/AGENTS.md` (« The settings title and page titles carry `data-tauri-drag-region` » → « The title bar's brand and empty cells and the page titles carry `data-tauri-drag-region`; the search field and window buttons never sit inside one »).

- [ ] **Step 1:** Edit the three files; `node --check tools/render/settings.cjs`.
- [ ] **Step 2: Full gate** (Linux + Windows). **Commit** `docs: describe the new settings view`.
- [ ] **Step 3 (controller, not the implementer):** `pnpm --filter @berth/app build`, `node tools/render/settings.cjs <out> dark` and `light`; compare with `Reglages.dc.html` and `Widgets.dc.html`. Debug build on the bench when the owner is away: open settings from the Berth menu; click each preview zone; change the bar, dock, tiles, margin and Transparence (0, 40, 100) and watch the preview and summaries follow; search « couleur », « meteo », « xyz », Escape; minimise, then reopen from the Berth menu (restored by `unminimize`); « Changer de ville… » from a Météo tile (ring under Complet, wash under Réduites, nothing under Aucune); « Ajouter un widget… »; a 1366 × 768 or 125 % screen if one is at hand. Note results in `docs/recette/` and tell the owner what to check.

---

## Self-review

- **Spec coverage.** § 1 layout → E5 (title bar, 380 px search, 480 px column, page at right) and E1 (window size). § 2 preview (bar from `barPct` with chips, four tiles from `widgetPct`, a window, dock from `dockPct`/`dockGap`, half out when hidden, theme/accent/Transparence with the 25 % rim, five zones with the placement frame and fill, 260 ms ease-pop) → E4. § 3 list (seven parts, 52 px, accent chip, summaries, Configuration under Widgets) → E3, E5. § 4 search → E3, E5. § 5 pages in cards, 220 ms entrance, Widgets and Fenêtres changes → E5, E6, E7, E8 (Top bar is lot D's content, restyled by E6). § 6 widget pages, breadcrumb, ring 1.2 s / wash → E2, E9, with the opening path in E1.
- **Placeholders.** None left as TBD; three names are assumptions from lots A/C (tokens, `openWidgetGallery`, size labels), stated in « Base and dependencies » with what to do if they differ.
- **Type consistency.** `SettingsJump` is the same shape in Rust (`page`, `highlight`, camelCase) and TS; `SettingsPage` gains `Lol` in Rust to match `ipc.ts:27`; `Zone` ⊂ `SettingsPage`; `PartList`/`ScreenPreview` call `onSelect(page: SettingsPage)`; `Widgets` takes `tiles: readonly TileView[]` from `Snapshot.tiles`.
- **Decisions an owner may revisit** (not in the spec's words): summary at Transparence 0 reads « Opaque »; 0 tiles « aucun sur le bureau »; the dock is « masqué » only under « Toujours »; reduced pages fade in 150 ms (`--dur-fade`) rather than 220 ms; no highlight under « Aucune »; Aircraft's three groups become one card (mockup); the « Sur le bureau » description card of Widgets.dc.html (line 107) is not added, since the spec keeps the widget pages' content; sliders keep their stacked `Range` layout; the window gets a minimise button, which needs `core:window:allow-minimize` on the settings capability.
