# Transparency per part Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The bar, the widgets, the dock and Berth's windows each go from opaque to see-through, with one slider for all or one each.

**Architecture:** The core stores one `Transparency` value and resolves it per part; the snapshot carries both. The bar, tiles and dock lose Windows' blur: to Windows they are always today's opaque windows, and CSS fades their card with `--t`. Menus and windows keep the blur, over a ground that never goes under 60 %.

**Tech Stack:** Rust (`berth-core`, `berth-shell`, Tauri 2), React, CSS custom properties, vitest.

**Spec:** [`2026-12-31-transparency-design.md`](../specs/2026-12-31-transparency-design.md), section 1 (lot 2). The mockup `docs/mockups/berth-transparence.html` rules for looks and texts.

## Corrections after review (they win over the tasks below)

- **Task 1:** bound every value to 100 in `Settings::clamped()` and `glass_pct` to 100 in `from_glass` (150 gives 75 for the windows, not 110). `tools/win-test/trial/lib.ps1` stops writing `glassPct` here, not in task 5.
- **Task 3:** `partSurface` answers `"opaque"` for the three parts, so that tiles keep the margin Rust gives them. `dock/accent.rs` goes with the plate; `berth_shell::set_accent` stays for the popups.
- **Task 4:** the frame has a `.berth-tile` (`frame.html`): in `frame.css` it takes no ground, border or shadow of its own. `FrameHost` keeps reading the colours on the root, before the fade, and the frame mixes `--at-ink2` once. The render message also gains `theme: "light" | "dark"`, which `frame.js` puts on its root as `data-theme`: without it no rule per theme applies there. `tools/render/shot.cjs` serves `fade.css`.
- **Task 4:** the rules start from `:is(:root, .berth-fade)`, for the gallery's preview; `fadeAttributes(pct)` is a pure function that `useRootFade` uses.
- **Task 6:** `docs/widgets.md` and the README of `berth-core` and of the app describe the new setting.

## Global Constraints

- Starts from `main` once `feat/widget-sizes` (settings version 23) is merged. Settings version becomes **24**.
- Values are percents, 0 to 100, slider step 5. Defaults: mode together, every value 0.
- At 0 a part looks exactly as today's opaque one. 100 is a state of its own (`data-bare`).
- Light theme: the text stays black at every value, with one 2 px halo of the card's colour, at most 30 %. No dark shadow under the text or icons of the bar and the widgets.
- No Windows blur behind the bar, tiles or dock at any value: tile radius 20 px, dock radius 22 px, shadow margin kept, no plate.
- Interface texts in French as in the mockup, minus familiar address: the settings use « vous » or no address.
- External widgets: `bare` stays in the render message. Nothing is removed from their contract.
- Commits: English, lowercase type, no scope. No push without the owner's go.

## Review Focus

- A settings file with everything bare and the slider at 60: after the update nothing gets a background back, and menus stay legible.
- The slider dragged across 0 and 100: no frame with a solid card, a missing card or the wrong theme's inks.
- Light theme over a dark wallpaper at 100: black text is accepted, but League of Legends must not mix light and dark inks.
- An installed widget written before this change: same look at 0 and at 100 in dark; no error from the added field.
- Windows' transparency effects turned off: menus become opaque at once, the bar, tiles and dock keep their value.

## Files

| File | Role |
| --- | --- |
| `crates/berth-core/src/settings/transparency.rs` (new) | the type, resolution per part, conversion from `glassPct` and `bare` |
| `crates/berth-core/src/settings/{schema,migrate,mod}.rs`, `core/mod.rs`, `snapshot.rs`, `lib.rs` | the setting, step 23 → 24, intents, snapshot |
| `apps/berth/src-tauri/src/{app,surface,windows}.rs`, `bar/`, `dock/`, `commands/`, `build.rs`, `capabilities/` | commands; blur removed from the three parts |
| `packages/widgets/src/{snapshot,snapshotGuards}.ts`, `apps/berth/src/lib/{ipc,surface}.ts` | the contract, the root hooks |
| `apps/berth/src/views/settings/pages/Transparency.tsx` (new) | the settings group |
| `apps/berth/src/styles/fade.css` (new), `bare.css`, `berth.css` | between 0 and 100; at 100; the windows' ground |
| `apps/berth/src-tauri/frame/`, `apps/berth/src/views/widget/FrameHost.tsx` | installed widgets |

Order: 1, then 2 and 3 in parallel (no shared file), then 4, 5, 6.

---

### Task 1: The setting (Dev-Rust)

**Files:** create `settings/transparency.rs`; modify the core files above, `commands/widgets.rs`, `main.rs`, `build.rs`, the capability files, `snapshot.ts`, `snapshotGuards.ts`, `ipc.ts`, `Appearance.tsx`, the snapshot fixture.

**Interfaces — produces:**

```rust
#[serde(rename_all = "lowercase")] pub enum TransparencyMode { #[default] Together, Separate }
#[serde(rename_all = "lowercase")] pub enum SurfacePart { Topbar, Widgets, Dock, Windows }
#[serde(rename_all = "lowercase")] pub enum TransparencySlider { All, Topbar, Widgets, Dock, Windows }
#[serde(rename_all = "camelCase", default)]
pub struct Transparency { pub mode: TransparencyMode, pub all: u16, pub topbar: u16, pub widgets: u16, pub dock: u16, pub windows: u16 }
impl Transparency {
    pub fn of(&self, part: SurfacePart) -> u16;          // `all` when together
    pub fn set(&mut self, slider: TransparencySlider, pct: u16); // clamped to 100
    pub fn from_glass(glass_pct: u16, bare: [bool; 3], theme: ThemeChoice) -> Self; // topbar, widgets, dock
}
impl Core { pub fn set_transparency(&mut self, slider: TransparencySlider, pct: u16);
            pub fn set_transparency_mode(&mut self, mode: TransparencyMode); }
```

Commands `set_transparency { slider, pct }` and `set_transparency_mode { mode }`; `intents.setTransparency(slider, pct)`, `intents.setTransparencyMode(mode)`. Snapshot settings: `transparency` (stored) and `worn: { topbar, widgets, dock, windows }` (resolved). `Settings::surface()` is opaque when `of(Windows) == 0`.

Until task 5 the snapshot still carries `glassPct` (= `worn.windows`) and `bare` (= each part at 100), computed, so that the views keep compiling.

- [ ] **Step 1: Failing tests** in `transparency.rs`:

```rust
#[test] fn together_every_part_wears_the_common_value() // mode Together, all 60, others 0 → of(each part) == 60
#[test] fn separate_each_part_wears_its_own()
#[test] fn changing_mode_keeps_both_sets_of_values()
#[test] fn the_old_slider_keeps_its_density() {
    let t = |p, theme| Transparency::from_glass(p, [false; 3], theme);
    let of = |t: Transparency| (t.topbar, t.widgets, t.dock, t.windows);
    assert_eq!(of(t(60, ThemeChoice::Dark)), (20, 20, 40, 45));
    assert_eq!(of(t(100, ThemeChoice::Auto)), (30, 30, 70, 75));
    assert_eq!(of(t(100, ThemeChoice::Light)), (20, 20, 70, 50));
}
#[test] fn a_bare_part_becomes_100() // from_glass(60, [true, false, true], Dark) → 100, 20, 100, 45 ; Separate ; all == 20
#[test] fn opaque_everywhere_stays_together() // from_glass(0, [false; 3], _) == Transparency::default()
```

In `migrate.rs`: a version 23 document with `glassPct` 60, `bare.dock` true and a `"3x1"` tile migrates to version 24 with those values and the tile unchanged; a version 15 document with `surface: "opaque", glassPct: 80` gives the default; a version 20 document without `glassPct` gives the default; the saved file holds neither `glassPct` nor `bare`.

- [ ] **Step 2:** `cargo test -p berth-core transparency` fails to compile.
- [ ] **Step 3: Implement.** Rounding to 5, half up, in integers: `(p * factor + 250) / 500 * 5` with factors 30, 30, 70, 75 (light: 20, 20, 70, 50). Below version 24 read `glassPct`, `bare` and `theme` from the JSON after `glass_from_surface`, and insert `transparency`. Delete `BareParts` from the settings, `set_glass_pct`, `set_bare`, and both old groups of `Appearance.tsx` (task 2 brings the new one). `app.rs`: `turns_bare` compares the computed `bare`.
- [ ] **Step 4:** The guard refuses a snapshot whose `worn.dock` is missing (test in `snapshot.test.ts`); `ipc.test.ts` covers both commands.
- [ ] **Step 5:** `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `pnpm -r test`, `pnpm -r exec tsc --noEmit`, `pnpm exec eslint .` pass.
- [ ] **Step 6:** Commit `feat: store a transparency per part`.

### Task 2: The settings page (Dev-Vues)

**Files:** create `pages/Transparency.tsx` and its test; modify `Appearance.tsx`, `controls/Range.tsx`, `summaries.ts`, `preview/ScreenPreview.tsx`, `preview.css`; delete `glassCaption.ts` and its test.

**Interfaces — consumes:** `settings.transparency`, `settings.worn`, both intents. **Produces:** `transparencyText(pct: number, slider: TransparencySlider): string`; `Range` takes `format?: (value: number) => string`, used for the shown value and `aria-valuetext`.

- [ ] **Step 1: Failing tests.** `transparencyText`: 0 → « Opaque », 60 → « 60 % », 100 → « Sans fond », (100, "windows") → « 100 % ». Together: the only slider is « Tout Berth ». Separate: « Barre du haut », « Widgets », « Dock », « Menus et fenêtres », in that order. A press on « Séparément » calls `set_transparency_mode { mode: "separate" }` and nothing else. Releasing « Dock » at 40 calls `set_transparency { slider: "dock", pct: 40 }` once. Summary after « Sombre · »: « Opaque », « Sans fond », « Transparence 60 % », « Transparence par partie ». The preview's bar, tiles, dock and window carry `--t` equal to `worn / 100`.
- [ ] **Step 2:** Run them; they fail.
- [ ] **Step 3: Implement** with these texts, under the colour group:
  - Row « Transparence », description « 0 % : opaque. 100 % : sans fond, posé sur le fond d'écran. Les menus restent en verre. », choice « Ensemble » / « Séparément », group name « Réglage de la transparence ».
  - Caption « « Menus et fenêtres » : menus, centre de contrôle, calendrier, recherche, galerie, aperçus du dock et Réglages. À 100 %, ils gardent un verre flouté pour rester lisibles au-dessus des applications. »
  - The preview's grounds: `color-mix(in srgb, var(--at-card) calc(100% - var(--t) * 100%), transparent)`; a tile at 100 keeps the dashed `--at-line3` outline.
- [ ] **Step 4:** Tests, tsc and eslint pass; `tools/render/settings.cjs` in both themes and both modes against the mockup.
- [ ] **Step 5:** Commit `feat: set the transparency together or part by part`.

### Task 3: No blur behind the bar, tiles and dock (Dev-Rust)

**Files:** modify `app.rs`, `surface.rs`, `windows.rs`, `windows/tiles.rs`, `bar.rs`, `bar/panel.rs`, `dock.rs`, `dock/{glass,slide,window}.rs`, `layout/{grid,resolve}.rs`, `core/{mod,intents,frames}.rs`, `commands/{bar,dock}.rs`, `main.rs`, `build.rs`, `capabilities/{bar,dock}.json`, `ipc.ts`, `BarWindow.tsx`, `DockWindow.tsx`, `tools/render/{bar,bar-icons,dock,dock-slide}.cjs`; delete `bar/glass.rs`, `useBarGlass.ts`, and `berth-shell`'s plate if nothing else calls it.

**Interfaces — produces:** `window_margin()` and `window_rect(cell, size)` without a surface; `sync_bars`, `sync_docks`, `windows::sync` without one. Gone: `bar_glass`, `dock_glass`, their events, `PartSurfaces`, `Settings::surface_of`, `synced_bare` and `turns_bare`. Kept: the dock's shell report (`dock_shell`), which also decides what takes the clicks and « Fenêtre qui le touche ». Kept as they are: `popup.rs`, `search/window.rs`.

- [ ] **Step 1: Failing test** in `core/tests.rs`: a tile's window rectangle is the same with the widgets at 0, 60 and 100, and so is `drop_window_at`.
- [ ] **Step 2:** Run it; it fails at 60.
- [ ] **Step 3: Implement**, removing the tests of what is gone. A bar, tile or dock is created without any dress: check that nothing takes a blur off a window that never had one at each sync.
- [ ] **Step 4:** Existing tests of the dock's clicks, slide and hiding pass unchanged. Full checks of task 1, then Windows build and tests through `tools/win/berth-win`.
- [ ] **Step 5:** Commit `refactor: draw the bar, tiles and dock without Windows' blur`.

### Task 4: The three parts fade (Dev-Vues)

**Files:** create `styles/fade.css` and `fade.css.test.ts`; modify `bare.css`, its test, `berth.css`, `bar.css`, `dock.css`, `lib/surface.ts`, `BarWindow.tsx`, `WidgetWindow.tsx`, `DockWindow.tsx`, `FrameHost.tsx`, `packages/widgets/src/lol/parts.tsx`, `src-tauri/frame/{frame.js,frame.css,frame.test.js}` and the page listing them, `external/serve.rs`, `docs/external-widgets.md`, `tools/win-test/trial/attacks.ps1` if the message check needs it.

**Interfaces — produces:** `useRootFade(pct: number | undefined): void` replaces `useRootBare` and, for these windows, `useRootSurface` and `useRootGlass`. On the root, before the paint: `--t` (0 to 1); `data-fade="near"` for 1 to 50, `"far"` for 51 to 99, absent at 0 and 100; `data-bare` at 100. The render message gains `transparency: number` (0 to 100); `frame.js` sets the same three on its root.

- [ ] **Step 1: Failing tests.**
  - `useRootFade`: 0 → no attribute; 50 → near; 55 → far; 100 → bare and no fade; back to 0 → none.
  - The bar, tile and dock follow the Theme setting at 100, light included.
  - `fade.css`: every selector starts with `:root[data-fade]`, so 0 is untouched.
  - `bare.css`: every rule holding `text-shadow` other than `none`/`inherit`, or a `drop-shadow` on `svg`, starts with `:root[data-bare][data-theme="dark"]`, except the light halo.
  - `FrameHost` sends `transparency: 60`, and `--at-ink2` as read inside the tile, not on the root.
  - `frame.js`: a message without `transparency` leaves no `--t`.
- [ ] **Step 2:** Run them; they fail.
- [ ] **Step 3: `fade.css`**, with `--keep: calc(100% - var(--t) * 100%)` on the root and `X @ keep` meaning `color-mix(in srgb, X var(--keep), transparent)`:

| Target | Value |
| --- | --- |
| `.berth-bar`, `.berth-tile`, `.berth-dock-shell` ground | `--at-card @ keep` |
| tile border, bar's lower border | `--at-line2 @ keep` |
| tile shadow | `0 4px 12px -6px (rgba(0,0,0,.6) @ keep)` |
| dock shadow | `0 0 0 1px (--at-line2 @ keep), 0 14px 34px -12px (rgba(0,0,0,.75) @ keep)` |
| `--at-ink2` inside the three | `color-mix(in srgb, var(--at-ink) calc(var(--t) * 100%), var(--fade-ink2))`, with `--fade-ink2: var(--at-ink2)` on the root (naming itself would be a cycle) |
| dark halo | `0 0 2px H, 0 0 5px H`, `H` = card at `min(100%, var(--t) * 160%)` |
| light halo | `0 0 2px` card at `calc(var(--t) * 30%)` |
| `.berth-inset` | `--at-raise @ keep`, `!important` over the inline fill |
| `.berth-backdrop` | `opacity: calc(1 - var(--t))` |
| `.berth-filled` | no text shadow |

  Bar and tile buttons inherit the halo, as in `bare.css`; the dock's do not.
- [ ] **Step 4: At 100, `bare.css`.** Today's rules stay for dark. In light: the same ink-based lines and grounds, inset outlines, hidden backdrop, hover border and dock icon shadows; no dark shadow on text, icons or gauges; the light halo at 30 %.
- [ ] **Step 5: League of Legends.** `SPLASH_PALETTE.ink` becomes `var(--splash-ink, #f3eee6)`. `data-fade="far"` and `data-bare` set `--splash-ink`, `--splash-ink2`, `--splash-line` and `--splash-raise` to the theme's `--at-*`: over a picture more than half gone, the light theme's text is black. The mockup does not show this case.
- [ ] **Step 6: Installed widgets.** `fade.css` is served beside `bare.css`. `docs/external-widgets.md` says: the theme passed is Berth's at every value, and « Sans fond » no longer means light text; `berth-inset` and `berth-backdrop` fade by themselves between the two ends, an inset then taking `--at-raise`; nothing to change in an existing widget. The rules are read from the root, where the frame has no `.berth-tile`: `#tile` takes the halo and the inks from the message.
- [ ] **Step 7:** All JS checks pass. Render each built-in widget, the bar and the dock at 0, 50, 95 and 100 in both themes over a light and a dark wallpaper; at 0 the images are identical, byte for byte, to those of `main`.
- [ ] **Step 8:** Commit `feat: fade the bar, widgets and dock down to no background`.

### Task 5: Menus and windows keep a ground (Dev-Vues, then Dev-Rust for the snapshot)

**Files:** modify `berth.css`, `settings.css`, `page.css`, `search.css`, `gallery.css`, `pill.css`, `whatsNew.css`, `surface.ts` and the nine views calling `useRootGlass`; then `snapshot.rs`, `snapshot.ts`, guards, fixture and `tools/render/*.cjs` to remove `glassPct` and `bare`.

**Interfaces — produces:** `useRootGlass(pct)` sets `--glass-t` (0 to 1) from `worn.windows`; `--glass-k` and both `--translucent-tint*` are gone; `--translucent-fill` keeps its name.

- [ ] **Step 1: Failing test** `glass.css.test.ts`: `--translucent-fill` is `color-mix(in srgb, var(--at-card) calc(100% - var(--glass-t, 0) * 40%), transparent)`; each surface that uses it falls back to `--at-card` under `prefers-reduced-transparency: reduce`.
- [ ] **Step 2:** Run it; it fails.
- [ ] **Step 3: Implement.** Only while the glass is on (`data-glass="on"` on a translucent root) and effects are not reduced, a window also takes: `--at-ink2` = ink at `62% + 28% × t`; `--at-line` = ink at 14 %; `--at-line2` = ink at 22 %; gallery cards = `--at-pane` at `100% − 55% × t`; fields and search boxes = `--at-field` at `100% − 50% × t`. Put them under one shared selector in `berth.css`.
- [ ] **Step 4:** Remove `glassPct` and `bare` everywhere; `grep -rn "glassPct\|glass_pct\|glass-k" crates apps packages tools` finds only `migrate.rs`, `transparency.rs` and their tests.
- [ ] **Step 5:** Full checks. Render the menu, control centre, calendar and search at 100 over white, both themes: text contrast at least 4.5:1 for the main ink, measured value noted for the secondary one.
- [ ] **Step 6:** Commit `feat: keep a legible ground under menus and windows`.

### Task 6: Record and trial (Pim)

- [ ] **Step 1:** New ADR with the next free number: no blur behind the bar, tiles and dock, 100 in the theme's own ink, ground of at least 60 % for windows. It replaces 0021 and the bar, tile and dock part of 0004; both get the usual « Amended » line.
- [ ] **Step 2:** Review of the whole branch by Relecteur, with the Review Focus above.
- [ ] **Step 3:** With the owner's go, trial on their PC in Berth-dev on a copy of their settings: update from all bare, from 60 and from 0; four sliders in both themes; menu and calendar over a white application; Windows' transparency effects off; dock clicks, hiding and slide at 0, 60 and 100; the 125 % screen and the vertical 150 % one. Results in `docs/recette/`.
- [ ] **Step 4:** Ask the owner before any push.
