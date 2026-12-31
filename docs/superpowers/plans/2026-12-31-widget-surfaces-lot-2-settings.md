# Widget Surfaces, Lot 2 (A Settings Page per Widget) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement your tasks. Steps use checkbox (`- [ ]`) syntax for tracking. The coordinator (Pim) gives each task through `ledge task`; do only the tasks given to you.

**Goal:** Each widget has its own page in the settings, with a live preview, and an installed widget can declare sliders, help lines, conditional settings and a note.

**Architecture:** `berth-core` reads manifest format 3, decides which settings are hidden and publishes it. The Widgets page becomes a list that opens one page per widget. An installed widget's preview runs in a host document of its own, nested in the settings window, so that one page still frames one widget only.

**Tech Stack:** Rust, Tauri 2, WebView2, React, Vitest. No new dependency.

**Spec:** `docs/superpowers/specs/2026-12-31-widget-surfaces-design.md`, § 3 and « Compatibilité ». Mockup, the reference for layout and copy: `docs/mockups/berth-widget-page.html`, « Réglages » screen.

## Global Constraints

- Start from a branch that has the free sizes (lot 1) and the transparency per part.
- In this lot: `number` with `slider`, `step`, `unit`; `help` and `when` on every setting; `note`; segments for two or three options.
- Not in this lot: `place`, `secret`, `account`, `info`, `optionsFrom`, `program`, `web` (lot 3), `bar` (lot 4). They are refused, never ignored.
- A widget of format 1 or 2 that uses none of the new fields works unchanged. Stored values are kept. `SETTINGS_VERSION` does not change.
- `frame-src` is never widened. A preview receives no gesture and no focus.
- `berth-core`: no Windows, no Tauri. `unsafe` and Win32 only in `berth-shell`. A command validates, calls, returns.
- French on screen, English in code. Commits: Conventional Commits, no scope, ending with the `Co-Authored-By` line your session gives you. No push, merge or release. No company name, host or e-mail.

## Review Focus

- A view in the preview calls `focus()` while the person types in a setting: the keys stay in the field (tasks 4, 5).
- A view in the preview freezes: the settings stay usable, the preview says so, and « Recharger » brings it back, on the page and on the widget's tiles (tasks 3, 4, 5).
- The widget is uninstalled, or its folder breaks, while its page is open: back to the list, or the error page (task 6).
- The settings window is closed on a widget's page: no preview keeps running behind (tasks 4, 5).
- A stored value that the new manifest no longer accepts, such as 50 when `max` becomes 30: the default shows, and the slider does not jump (tasks 1, 7).

## Corrections after review (they win over the tasks below)

- **Task 1, steps:** `step` is refused when `max - min` is not a multiple of it, with the tolerance used for `default`; otherwise the slider could never reach its end.
- **Task 2, types:** the TypeScript types and guards (`snapshot.ts`, `externalGuards.ts`) move here from task 6, so Vitest stays green at every commit.
- **Task 3, `external_stop_preview`:** it checks the id's form with `WidgetKind::parse` and refuses a widget built into Berth, nothing else. A widget in error or uninstalled is accepted: its frozen view must still be stopped. `only_of` and `some_in` already limit what is ended. `widget_add` keeps refusing a widget in error.
- **Task 3, `widget_add`:** Rust reads the settings window's screen when the command runs. Without a settings window it answers `NoRoom`; it never falls back to the main screen.
- **Task 3, tests:** the three-level frame test goes in `crates/berth-core/src/external/frames.rs`, where it also runs on Linux.
- **Task 4, leaving a preview:** a frame is removed only once its view answered or its process ended, as for a tile (`frameLife.ts`). Every way out goes through `nextLife` « drop »: back to the list, another widget, window hidden, widget in error, uninstalled. The frame stays mounted and hidden meanwhile, so the previews belong to `SettingsWindow`, not to the page. Leaving never stops a healthy process: that would end the widget's tiles. Each way out is tested with a view that does not answer.
- **Task 5:** freeze the view, leave the page within 2 s, and check that the **process** is gone. The focus attack also tries `window.focus()` and an `autofocus` field.
- **Task 7:** a stored value between two steps shows as it is, in the text; the thumb sits on the nearest step, and nothing is sent until the person moves it. Tested with 7 kept and a step of 5.

## What is refused, and what is said

The first problem found wins, in this order.

| Manifest | Line shown |
|---|---|
| `format` 4 or more | Ce widget demande une version plus récente de Berth. |
| `program`, `web` or `bar` at the root; type `place`, `secret`, `account` or `info`; `optionsFrom` | « x » demande une version plus récente de Berth. |
| `note`, `help`, `when`, `slider`, `step` or `unit` without `"format": 3` | widget.json : « x » demande « "format": 3 ». |
| a wrong `note` | widget.json : « note » n’est pas valide. |
| a wrong field in a setting | widget.json : réglage « rayon » : « max » n’est pas valide. |
| `settings` is not a list, or two settings share an `id` | widget.json : « settings » n’est pas valide. |

A setting whose own `id` is wrong is named by its place, from 1: `réglage « 2 »`. A required field that is absent is said to be not valid.

**Compatibility risk, to accept knowingly:** today unknown fields are ignored, so a format 1 or 2 widget that already holds `note`, `help` or `bar` without effect becomes refused. The spec asks for it (« refusé, avec le numéro à écrire »). Its tiles, place and values are kept and come back once the file is corrected.

## Who does what, and in which order

| Task | Owner | Needs |
|---|---|---|
| 1, 2, 3 | Dev-Rust | in that order |
| 4 | Dev-Vues | 3's interface |
| 5 | Dev-Rust | 3, 4; Pim runs the bench |
| 6 | Dev-Vues | 2, 3, 4 |
| 7 | Dev-Vues | 2, 6 |
| 8 | Dev-Vues | everything |

Task 5 decides whether an installed widget has a live preview. If it fails, task 6 draws its icon and name instead and nothing else changes. The integration branch is `feat/widget-pages`. The snapshot fixture changes in task 2, so Vitest is red there until task 6 lands.

---

### Task 1: Manifest format 3

**Files:**
- Modify: `crates/berth-core/src/external/{manifest.rs,values.rs}`, `external/manifest/tests.rs`, `external/values/tests.rs`

**Interfaces:**
- Produces:
  - `Manifest.note: Option<String>`
  - `SettingSpec.help: Option<String>`, `SettingSpec.when: Values` (empty when absent); both left out of the JSON when empty
  - `SettingKind::Number { default, min, max, slider: bool, step: Option<f64>, unit: Option<String> }`; `slider` left out when `false`
  - `ManifestError::NeedsFormat(&'static str)` and `ManifestError::BadSetting { setting: String, field: &'static str }`, with the lines above
  - `parse_settings(value: &Value) -> Result<Vec<SettingSpec>, ManifestError>`
  - `hidden(specs: &[SettingSpec], values: &Values) -> Vec<String>`: ids of the settings whose `when` does not hold, in order

- [ ] **Step 1: Write the failing tests:**
  - every line of the table above, word for word; each of the six new fields at format none, 1 and 2, then accepted at 3; `place` at formats 1 to 3 says « place » and not `"format": 3`;
  - the examples of `docs/external-widgets.md` and `tools/win-test/{calm,hostile}/widget.json` still parse, to the same `Manifest` as before;
  - `slider` needs `min` and `max` with `min < max`, and is refused on another type than `number`; `step` must be above 0; with `slider`, `default` must be on a step from `min` (0.3 with `min` 0 and `step` 0.1 is); without `step`, a slider's step is 1;
  - `unit`: 1 to 8 characters; `help`: 1 to 200; `note`: 1 to 300; blank or longer is refused;
  - `when`: a non-empty object; each key is another setting **declared before**, each value one that setting accepts. An unknown key, itself, a later one or a refused value names `when`;
  - `hidden`: `{ "points": true }` hides while `points` is false; two keys must both hold; `1` equals `1.0`; only the values count, so a setting that depends on a hidden one is judged on the value that one keeps;
  - a stored 50 with `max` now 30: `effective` gives the default.
- [ ] **Step 2: Run** `cargo test -p berth-core external`. Expected: FAIL to compile.
- [ ] **Step 3: Implement.** `FORMAT` becomes 3; `check_supported` runs before the format check of the fields. `accept` does not look at `step`: a value stored between two steps stays valid.
- [ ] **Step 4: Run** `cargo test -p berth-core`, `cargo clippy -p berth-core --all-targets -- -D warnings`, `cargo fmt --all -- --check`. Expected: PASS.
- [ ] **Step 5: Commit** `feat: read sliders, help, conditions and a note from a widget`.

### Task 2: What the page needs from the core

**Files:**
- Modify: `crates/berth-core/src/snapshot.rs`, `crates/berth-core/src/core/external.rs`, `crates/berth-core/tests/fixtures/snapshot.json`

**Interfaces:**
- Consumes: task 1.
- Produces, on `ExternalView`: `note: Option<String>`, `hidden: Vec<String>`, `size_range: Option<SizeRange>` with `struct SizeRange { min: Size, max: Size }` (`None` for a list of sizes and in error). In JSON: `note`, `hidden`, `sizeRange`.

- [ ] **Step 1: Write the failing tests:** a widget in error has `None`, `[]`, `None`; changing `points` with `set_external_value` changes `hidden` in the next snapshot; `set_external_value` on a hidden setting is accepted and kept; a `min`/`max` widget gives its range while `sizes` stays what the pill offers.
- [ ] **Step 2: Run** `cargo test -p berth-core`. Expected: FAIL to compile.
- [ ] **Step 3: Implement,** and give the fixture's installed widget a `note`, a slider with `help`, and one setting hidden by `when`.
- [ ] **Step 4: Run** the commands of task 1, step 4. Expected: PASS. **Commit** `feat: publish a widget's note, size range and hidden settings`.

### Task 3: Add a tile and stop a preview from the settings

**Files:**
- Modify: `apps/berth/src-tauri/src/commands/{widgets.rs,external.rs}`, `src/external/stop.rs`, `src/main.rs`, `build.rs`, `capabilities/settings.json`, `crates/berth-shell/src/webview_process.rs` (tests)

**Interfaces:**
- Produces two commands, granted to the `settings` window alone, which also gains `widget_remove`:
  - `widget_add(kind: String) -> Result<InstanceId, Refusal>`: the smallest size, at the first free cell of the screen the settings window is on; the window stays open. `BadKind` for a kind neither built in nor installed without error, `NoRoom` when that screen is full.
  - `external_stop_preview(widget: String) -> Result<(), Refusal>`: ends the process that runs this widget's view and answers once it is gone, or after the existing 5 s. `BadKind` as above.
- `stop::stop` keeps its behaviour for tiles; both share `stop::stop_kind(app: &AppHandle, window: &WebviewWindow, kind: &WidgetKind, place: &str)`, where `place` is only for the log (`tile 3`, `the preview`).

- [ ] **Step 1: Write the failing tests:** the allow-list test names the two commands and gives them to `settings` only; a kind in error is refused by both; in `webview_process.rs`, a frame whose parents are the host document, then the settings page, is `some_in` that page and `only_of` its widget.
- [ ] **Step 2: Implement.** `widget_add` uses `Core::smallest_size` and `Core::add_on`.
- [ ] **Step 3: Run** on Windows, by Pim: `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings`. Expected: PASS. **Commit** `feat: add a tile and stop a preview from the settings`.

### Task 4: The preview's host document

**Files:**
- Create: `apps/berth/src/views/settings/preview/{InstalledPreview.tsx,PreviewHost.tsx,hostMessages.ts}` and their tests
- Modify: `apps/berth/src/App.tsx` (`view=preview-host`), `apps/berth/src/lib/ipc.ts`, `apps/berth/src/views/settings/SettingsWindow.tsx`, `apps/berth/src/views/widget/FrameHost.tsx`

**Interfaces:**
- Consumes: `external_stop_preview` (task 3), `nextLife` and `FrameHost`.
- Produces:
  - `InstalledPreview({ widget, size, now }: { widget: ExternalWidget; size: TileSize; now: Date })`, for the settings page. It holds one `<iframe inert tabIndex={-1} src="/index.html?view=preview-host">`, keyed by the widget's id.
  - `PreviewHost()`: the nested page. It draws one `FrameHost`, calls no Tauri command and reads no snapshot.
  - `hostMessages.ts`: parent to host `{ type: "show", widget, size, now, phase, root }`, where `root` holds the settings page's root attributes (theme, accent); host to parent `{ type: "hello" }` and `{ type: "life", event: FrameEvent }`. `parseHostMessage(data: unknown)` gives `null` for anything else.
  - `FrameHostProps.id` becomes `id: number | null`; `null` passes no gesture on.

- [ ] **Step 1: Write the failing tests:**
  - with `id` null, a `press`, `menu` or `hover` message calls no intent, and a ping is still answered;
  - the host acts on a message only when its source is `window.parent` and its origin its own; the parent only when its source is the host's window and its origin the page's own;
  - the host narrows `frame-src` to its widget; another widget makes a new iframe, never a second widget in the same document;
  - the settings page adds the policy `frame-src 'self'` before its first render;
  - `stuck` calls `external_stop_preview` before the frame is replaced, then shows « Ce widget a rencontré une erreur. » and « Recharger »;
  - no iframe while the settings window is hidden, nor for a widget in error;
  - nothing in the preview takes the focus with Tab; its only accessible name is « Aperçu de <nom> ».
- [ ] **Step 2: Run** `pnpm --filter @berth/app test`. Expected: FAIL.
- [ ] **Step 3: Implement.** The parent owns the life (`nextLife`), since only it may call Rust. Use `document.visibilityState` to unmount; if task 5 shows that WebView2 does not change it when Rust hides the window, have Rust's hide send the event instead.
- [ ] **Step 4: Run** the tests, `pnpm -r exec tsc --noEmit`, `pnpm exec eslint .`, `pnpm format:check`. Expected: PASS. **Commit** `feat: preview an installed widget in a page of its own`.

### Task 5: Prove the preview against the hostile widget

**Files:**
- Create: `tools/win-test/trial/preview.ps1`
- Modify: `tools/win-test/external-trial.ps1`, `tools/win-test/hostile/{attacks.js,widget.json}`

Runs on a GitHub runner only, by Pim; never on a person's PC. Until task 6 lands, the trial opens the preview through the debugging port, in the settings page.

- [ ] **Step 1: Add the phase.** Each check reports pass or fail, and one that did not run fails the trial:
  - the attacks already listed for a tile give the same reports from the preview;
  - the view cannot reach the host document, the settings page, `ipc.localhost`, or Tauri's globals; forged `press`, `menu` and `hover` do nothing;
  - the view calls `focus()` every 50 ms while the trial types « abc » in a settings field: the field holds « abc », the view saw no key;
  - a frozen view: the settings page answers within 1 s, the process is ended, « Recharger » draws the view again, and a tile of the same widget shows its own « Recharger »;
  - 1 s after the settings window closes, no frame of the widget is left in it.
- [ ] **Step 2: Add a control:** the same trial with `inert` and the host's narrowed policy removed must fail, so that a pass means something.
- [ ] **Step 3: Pim runs it.** Expected: exit 0. If a barrier does not hold and cannot be repaired in this design, tell Pim: installed widgets get the icon and name preview. **Commit** `test: attack the settings preview`.

### Task 6: The list and the page

**Files:**
- Create: `apps/berth/src/views/settings/pages/widget/{WidgetPage.tsx,Preview.tsx,Display.tsx,AboutWidget.tsx,widgetPage.css}` and their tests
- Modify: `pages/{Widgets,InstalledWidgets,Weather,Aircraft,Lol,Mercedes}.tsx`, `jump.ts`, `parts.ts`, `summaries.ts`, `PageView.tsx`, `SettingsWindow.tsx`, `apps/berth/src/lib/{snapshot.ts,ipc.ts}`, `packages/widgets/src/externalGuards.ts`
- Remove: `pages/WidgetSection.tsx`, once unused

**Interfaces:**
- Consumes: tasks 2, 3, 4.
- Produces:
  - `ExternalWidget` gains `note: string | null`, `hidden: string[]`, `sizeRange: { min: TileSize; max: TileSize } | null`; settings gain the optional fields of task 1
  - `resolvePage(page, target): { page: SettingsPage; widget: string | undefined }`. `weather`, `aircraft`, `lol`, `mercedes` and `{ external: id }` open that widget's page; Rust's `SettingsTarget` does not change
  - `intents.addWidget(kind)`, `intents.stopPreview(widget)`
  - `WidgetPage({ kind, snapshot, onBack })`

- [ ] **Step 1: Write the failing tests,** list:
  - in order: « Taille » and « Verrouiller la disposition », « Widgets installés », « Livrés avec Berth »;
  - a row says « 2 tuiles · dans la barre », « 1 tuile », « Pas affiché », or a broken widget's error; each row is a button that opens the page;
  - « Installer un widget… » and « Ouvrir le dossier » work as before, and so does the jump that asks to install.
- [ ] **Step 2: Write the failing tests,** page:
  - the back button « Widgets » returns to the list with the focus on the row that was opened, at the same scroll place;
  - preview: the sizes the snapshot offers, the first one chosen; « Aperçu · de 1×1 à 4×4 » with a `sizeRange`, « Aperçu » without; scaled to fit 560 × 330 px, never enlarged;
  - « Affichage »: « Dans la barre du haut » only for Berth's widgets that have a bar view; one chip per tile with « Retirer la tuile 2×1 »; « Aucune tuile »; « Ajouter une tuile » keeps the page open and says « Pas de place libre sur cet écran. » on `NoRoom`;
  - locked layout: the chips' buttons are `aria-disabled`, with « La disposition est verrouillée. » below; adding still works;
  - « Réglages »: today's form for weather, aircraft, League of Legends and Mercedes; « Ce widget n’a rien à régler. » without settings;
  - « À propos de ce widget », installed ones only: « Aucun accès » with « Ni programme, ni Internet. », « Version 1.1.0 », « Par Camille », « Désinstaller »; a missing version or author leaves its line out;
  - a widget in error: its message and « Désinstaller », no preview, no « Affichage » and no « Réglages »;
  - uninstalled while open: the list, focus on « Installer un widget… »;
  - « Réglages de <nom>… » from the right click, the bar and the search opens the page with its settings lit.
- [ ] **Step 3: Run** `pnpm --filter @berth/app test`. Expected: FAIL.
- [ ] **Step 4: Implement.** One of Berth's own widgets is previewed by its component directly, with the snapshot's data; its actions do nothing there. Lay it out from the mockup.
- [ ] **Step 5: Run** the commands of task 4, step 4, then compare `tools/render/settings.cjs` of the list and a page, light and dark, with the mockup. Expected: PASS. **Commit** `feat: give each widget its settings page`.

### Task 7: The new settings, on screen

**Files:**
- Modify: `pages/ExternalSettings.tsx`, `controls/Range.tsx`, `apps/berth/src/views/menu/ownEntries.ts`, and their tests
- Create: `controls/Segments.tsx` and its test

**Interfaces:**
- Consumes: tasks 2 and 6.
- Produces: `Segments({ label, description, options, value, onChange })`, `RangeProps.description?: string`.

- [ ] **Step 1: Write the failing tests:**
  - `slider: true` draws `Range` with `min`, `max`, `step` (1 when absent) and « 10 km »; it sends once, on release; a step of 0.1 never sends 0.30000000000000004;
  - a `number` without `slider` keeps its field, with `step` and its unit after it;
  - two or three options: segments moved through with the arrow keys; four or more, and one alone: the list of today;
  - `help` is under the label and is the control's `aria-describedby`;
  - a setting in `hidden` is neither on the page nor in the tile's right-click menu; it returns with the value it had; a field being typed in when it hides sends what was typed;
  - `note` is under the group, in plain text: `<b>` shows as written.
- [ ] **Step 2: Run** `pnpm --filter @berth/app test`. Expected: FAIL. **Step 3: Implement.**
- [ ] **Step 4: Run** the commands of task 4, step 4. Expected: PASS. **Commit** `feat: draw sliders, segments, help and conditions`.

### Task 8: Record and prove it

**Files:**
- Modify: `docs/external-widgets.md` (settings table, « Les messages », `format` 3), `docs/adr/0022-external-widgets.md` (the host document, why `frame-src` stays narrow), `AGENTS.md`, `apps/berth/README.md`, `crates/berth-core/README.md`, `capabilities/settings.json` (description)
- Create: `docs/recette/2026-12-31-widget-pages.md`

- [ ] **Step 1: Write the guide** in French, with an example that uses all the new fields; a `berth-core` test parses that example out of the file.
- [ ] **Step 2: Write the acceptance list** in French, each line with what must be seen: a format 1 widget unchanged, each part of the page, slider, condition, note, install and uninstall from the page, locked layout, full screen, broken widget, 125 % screen, light and dark.
- [ ] **Step 3: Run** every Linux command that CI runs; Pim runs the Windows suite and the hostile trial. Expected: PASS; paste the counts in the task's result.
- [ ] **Step 4: Commit** `docs: describe the widget pages`. The coordinator has the whole branch reviewed and asks the owner before any push.

## Choices for the owner

The plan follows the recommendation; another answer changes only the task named.

1. **Preview of Berth's own widgets without data** (Mercedes signed out, Music silent). *Recommended:* show what the tile would show now, such as « Connectez votre compte ». Other way: sample data, marked « Données d’exemple. » (task 6; the gallery plan already prepares samples).
2. **Screen that receives « Ajouter une tuile ».** *Recommended:* the one the settings window is on. Other way: always the main screen (task 3).
3. **The cross that removes a tile.** *Recommended:* at once, as in the mockup and as the tile's menu does. Other way: a confirmation (task 6).
