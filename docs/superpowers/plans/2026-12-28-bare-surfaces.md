# Bare surfaces Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Let the owner draw the top bar, the widgets and the dock straight on the wallpaper, each on its own.

**Architecture:** Three booleans in the settings. Rust treats a bare part as opaque (no blur); the part's view puts `data-bare` and the dark theme on its own root, and CSS removes the card.

**Tech Stack:** Rust (berth-core, Tauri 2), React, CSS, Vitest.

**Spec:** `docs/superpowers/specs/2026-12-28-bare-surfaces-design.md` (and ADR 0021)

## Global Constraints

- Follow the root `AGENTS.md`: English code and docs, French strings, doc comments on public items, no scope in commit subjects.
- `SETTINGS_VERSION` becomes 21. All three booleans default to `false`.
- Exact copy and CSS values: the spec's « Behaviour » and « Values ».
- Popups and Berth's windows never become bare.
- No new dependency. Branch `feat/bare-surfaces`; no push.

## Review Focus

- Slider at 0 with a bare part, then the slider raised: the bare part must not gain blur or a card (Task 1, Task 2).
- Bare widgets under a translucent slider: a dropped tile must land on the cell under it, the margin being the opaque one (Task 1).
- Theme changed while a part is bare: its root stays dark, and returns to the setting once not bare (Task 2).
- A settings file from v20 without `bare`: loads with nothing bare (Task 1).
- All three parts bare: the caption reads « Règle les menus et les fenêtres de Berth. », with no stray comma (Task 3).

---

### Task 1: the setting, from the file to the windows

**Files:** `crates/berth-core/src/{lib.rs,settings/{schema,migrate,mod}.rs,snapshot.rs,core/{mod,intents,tests}.rs}`, `crates/berth-core/tests/fixtures/snapshot.json`; `packages/widgets/src/{snapshot,snapshotGuards}.ts`; `apps/berth/src/lib/{ipc,ipc.test,snapshot.test}.ts`; `apps/berth/src-tauri/{build.rs,capabilities/settings.json,src/{app,main}.rs,src/commands/widgets.rs}`; `SETTINGS_VERSION` in root `AGENTS.md`.

**Interfaces produced:**
- Rust: `pub enum SurfacePart { Topbar, Widgets, Dock }` (serde lowercase); `pub struct BareParts { pub topbar: bool, pub widgets: bool, pub dock: bool }` (serde camelCase + default) with `fn has(self, part) -> bool` and `fn set(&mut self, part, on: bool)`; `Settings.bare: BareParts`; `Settings::surface_of(&self, part: SurfacePart) -> Surface`; `SettingsView.bare: BareParts` ; `Core::set_bare(&mut self, part: SurfacePart, on: bool)`; command `set_bare(app, part, on)`.
- TypeScript: `export type SurfacePart = "topbar" | "widgets" | "dock"`; `export type BareParts = Record<SurfacePart, boolean>`; `SettingsView.bare: BareParts`, checked by the guard; `intents.setBare(part: SurfacePart, on: boolean)` → `invoke("set_bare", { part, on })`.

- [ ] Failing tests: `surface_of_a_bare_part_is_opaque_at_any_slider` (0, 1, 100; other parts keep `surface()`); `v20_document_has_nothing_bare`; `set_bare_reaches_the_snapshot`; `a_bare_tile_keeps_the_opaque_margin` (glass 60 + bare widgets: `placed()` windows equal the opaque ones, and `drop_window_at` answers the cell it does at slider 0); the `setBare` line in `ipc.test.ts`; the guard refuses a snapshot without `bare`.
- [ ] Implement. `Core::placed` and `drop_window_at` use `surface_of(Widgets)`. In `app.rs`, both at start and in `sync_and_publish_later`, the bars get `surface_of(Topbar)`, the docks `surface_of(Dock)`, the tiles `surface_of(Widgets)`; search and popups keep `surface()`. Check every other reader of the tile, bar or dock surface (`grep -rn "surface()\|settings.surface\|is_glass"`).
- [ ] Bless the fixture (`BERTH_BLESS=1`), review its diff: only `bare` and the version.
- [ ] Run: `cargo fmt --all -- --check`, `cargo clippy -p berth-core --all-targets -- -D warnings`, `cargo test -p berth-core`, `pnpm -r exec tsc --noEmit`, `pnpm -r test`; the `berth` crate on Windows through `tools/win/berth-win` if it runs, else say so.
- [ ] Commit `feat: store which parts have no background`.

### Task 2: the bare look

**Files:** `apps/berth/src/lib/surface.ts` + `surface.test.tsx`; create `apps/berth/src/styles/bare.css` (imported where `berth.css` is); `views/{bar/BarWindow,widget/WidgetWindow,dock/DockWindow}.tsx` and their tests; the inner cards in `packages/widgets/src` (class `berth-inset` on filled cards, `berth-track` on gauge tracks, `berth-filled` on accent-filled controls; no change outside bare).

**Interfaces:** consumes `BareParts`, `SurfacePart`. Produces `partSurface(settings: SettingsView | undefined, part: SurfacePart): Surface | undefined` and `useRootBare(bare: boolean | undefined): void` (sets or removes `data-bare` before the paint).

- [ ] Failing tests: `partSurface` is `"opaque"` when bare at slider 100, the snapshot's surface otherwise, `undefined` without settings; each of the three windows, bare under theme `light`, has `data-bare`, `data-theme="dark"`, `data-surface="opaque"` on its root, and gets back `light` / `translucent` / no `data-bare` when the snapshot changes; a bar bare leaves the tile and dock roots alone; the dock shell is `pill`; `bare.css` gives `.berth-bar`, `.berth-tile`, `.berth-dock-shell` no background, border colour, shadow.
- [ ] Implement: in the three windows `useRootTheme(bare ? "dark" : theme)`, `useRootSurface(partSurface(…))`, `windowMargin(partSurface(…))`, `shellShape(partSurface(…))`. The accent follows `data-theme` by itself (`useRootAccent`). All `bare.css` rules start with `:root[data-bare]`.
- [ ] Render every widget, the bar and the dock bare over a dark and a light wallpaper with `tools/render/` and compare with the mockup; look at each widget, not only those of the mockup. Without `data-bare`, renders must not change.
- [ ] Run tsc, eslint, `pnpm format:check`, `pnpm -r test`, typedoc.
- [ ] Commit `feat: draw the bar, the widgets and the dock without a background`.

### Task 3: the settings

**Files:** `apps/berth/src/views/settings/{pages/Appearance.tsx,preview/{ScreenPreview.tsx,preview.css}}` and their tests, the settings search's index; `apps/berth/README.md`, `crates/berth-core/README.md`, root `AGENTS.md` (surface paragraph, next ADR 0022), ADR 0004 (one line pointing to 0021).

**Interfaces:** consumes `intents.setBare`, `BareParts`. Produces `glassCaption(bare: BareParts): string` in `Appearance.tsx`'s folder.

- [ ] Failing tests: `glassCaption` for none, dock only (« Règle la barre du haut, les widgets, les menus et les fenêtres de Berth. »), all three; each switch sends `set_bare` with its part and the opposite value and carries `aria-label` « Barre du haut sans fond », « Widgets sans fond », « Dock sans fond »; the preview marks bare parts with `data-bare`; searching « sans fond » finds the Apparence page.
- [ ] Implement with the existing `Group` and `Switch` controls, between the slider's caption and « Animations ».
- [ ] Render the settings page in both themes and compare with the mockup.
- [ ] Run the same checks as Task 2. Commit `feat: choose what has no background in the settings`.

### Task 4: what's new and release

After the feature is merged, follow `CONTRIBUTING.md` › Releasing for v0.25.0: `chore: what's new for v0.25.0` (video, scene, French notes, previous `.webm` removed), then `chore: release v0.25.0`, then the tag.
