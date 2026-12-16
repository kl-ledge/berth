# Customization revision Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Apply the owner's revision (spec § 8): one Transparence slider instead of Opaque/Translucide/Verre liquide, every surface as transparent as the tiles, a visible accent with 5 presets and a free picker, readable switches, a collapsible widget configuration list.

**Architecture:** Same layers as the customization plan: berth-core owns settings (migration v16), the app dresses windows from `glass_pct`, views read `glassPct` and the accent tokens. Investigation with file:line for every task: `.superpowers/sdd/2026-12-16-customization/revision-findings.md` (A accent, B surfaces, C liquid removal + slider, D switch, E widgets, F accent UI) — implementers read the section named in their task.

**Tech Stack:** Rust (berth-core, berth-shell, Tauri 2 app), React + TypeScript, CSS, vitest, cargo test via `tools/win/berth-win`.

**Spec:** `docs/superpowers/specs/2026-12-16-customization-design.md` § 8 (wins over §§ 2, 3, 7 where they differ).

## Global Constraints

- Default settings reproduce today's look: new install = opaque (glass_pct 0), coral accent.
- Settings version 15 → 16, one migration arm, doc line, test, `lib.rs` assert; snapshot changes mirrored in `snapshot.ts`, `snapshotGuards.ts` and the re-blessed fixture (`WSLENV=BERTH_BLESS BERTH_BLESS=1 tools/win/berth-win cargo test -p berth-core --test snapshot_fixture`, copy back).
- `unsafe`/Win32 only in berth-shell; berth-core has no Windows/Tauri; command permissions in capabilities + build.rs allow-list.
- French UI strings, English code, rustdoc/TSDoc on exports, files ~300 lines, Conventional Commits without scope, trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
- Never start the app, never take screenshots, never push.

## Review Focus

- An old settings file (v10 translucent without glassPct, v13 opaque with glassPct 40, v15 liquid) lands on the expected glass_pct and accent.
- Crossing glass_pct 0 ↔ 1 re-dresses every window (tiles, bar, dock, popups, placement preview, settings) and changes the tile geometry like the old surface switch.
- Every popup (menus, panels, previews, search, settings) wears the same tint formula as the tiles at the same slider value, both themes.
- The accent shows on menu hover/selection and search selection without breaking text contrast of the selected row (ink on accent wash ≥ 4.5:1 for primary text at the default coral, both themes).
- The free picker commits once per gesture (no settings write per pointer move) and keyboard-only use works.

---

### Task R1: One Transparence slider, no Verre liquide

**Files:** findings § C (full list). Core: `crates/berth-core/src/settings/{schema,migrate}.rs`, `lib.rs`, snapshot view; app: `apps/berth/src-tauri/src/surface.rs`, every `Surface` match, `placement/preview.rs`, commands (`set_surface` removed); views: `lib/surface.ts`, `settings/pages/Appearance.tsx`, `settings/surfaces.ts` (deleted), CSS liquid rules (berth.css, bar.css, dock.css, search.css, pages.css), TS mirror/guards, tests, tools/render, docs (AGENTS.md, README, ADR 0004 amendment).

**Interfaces:**
- Produces: `Settings::surface(&self) -> Surface` derived (`Opaque` when `glass_pct == 0`, else `Translucent`); `Surface` has no `Liquid`; `SettingsView.surface` stays as derived `"opaque" | "translucent"`; default `glass_pct = 0`; `set_glass_pct` is the only surface intent.

- [ ] Tests first: `v15_opaque_document_gets_glass_0`, `v15_liquid_document_keeps_its_glass_pct`, `v10_translucent_without_glass_pct_gets_100`, `default_settings_are_opaque` (glass_pct 0), `surface_is_derived_from_glass_pct` (0 → Opaque, 1 → Translucent), dress tests: pct 0 → no dress, pct > 0 → `Dress::Accent`, acrylic only as refusal fallback; TS: Appearance shows one Range « Transparence » 0–100 step 5, labels « Opaque » … « Translucide », never disabled, no surface cards.
- [ ] Implement; remove every Liquid path listed in findings § C.2 (keep `Dress::Acrylic` / `set_glass` fallback); a `set_glass_pct` crossing 0 re-syncs and re-dresses like `set_surface` did.
- [ ] Fixture re-bless, full gate, commit `feat: drive every surface from one transparency slider`.

### Task R2: Every surface as transparent as the tiles

**Files:** findings § B. `apps/berth/src/styles/berth.css` (popup tints 174-212), `views/search/search.css`, `views/control/control.css`, `views/clock/clock.css`, `views/settings/settings.css` + `SettingsWindow.tsx` (dress it: `useRootSurface`/glass like the other roots, Rust dresses the settings window via `dress_of`), `lib/surface.ts` (`useRootSurface` → `useLayoutEffect`), ADR 0004.

- [ ] Tests first: CSS-text test that `.berth-menu`, `.berth-panel` (popup, cc, clock, preview), search and settings under glass use the tiles' `--translucent-fill` (no `--popup-*` token left); settings root sets `data-surface`/`data-glass`; Rust: settings window dressed from glass_pct.
- [ ] Remove the 92 % popup tint; popups, search and settings use the tile fill. Keep the CC/clock module washes (ink 6 %/4 %) — they are translucent over the card. Settings inner panes (sidebar, groups) become washes over the glass card, not solid `--at-card`.
- [ ] `prefers-reduced-transparency` still wins; ADR 0004 records the owner's override of the popup contrast rule.
- [ ] Full gate, commit `feat: give menus, panels and settings the tiles' glass`.

### Task R3: Let the accent show

**Files:** findings § A.4. `views/menu/menu.css` (row hover/selected 50, 82), `views/bar/bar.css` (43-46 open/hover buttons), `views/search/search.css` (166-176 selected row), `views/dock/dock.css` (171 running dots), `styles/tokens.css` (`--ring`, `::selection`), `views/settings/controls/Swatches.tsx` (worn-theme pair).

- [ ] Tests first: CSS-text tests that menu row hover/selected, bar open button, search selected row use `color-mix(in oklab, var(--at-coral) 16%, transparent)` in dark and 14 % in light; dock running dot uses `--at-coral`; `--ring` follows the accent; swatches render `accent[worn]` (dark pair in dark).
- [ ] Implement; text on the wash keeps `--at-ink` (check 4.5:1 at default coral over card in both themes in a unit test using the existing contrast helper, or record the numbers).
- [ ] Full gate, commit `feat: show the accent on hover, selection and focus`.

### Task R4: Five presets and a free colour picker

**Files:** findings § F. `crates/berth-core/src/appearance/accent.rs` (PALETTE, `AccentChoice`), migration v16 arm (shared with R1's version bump — R4 adds to the same v16 arm), snapshot guards `ACCENTS`, `views/settings/controls/Swatches.tsx`, new `views/settings/controls/ColorPicker.tsx` (+ CSS), `pages/Appearance.tsx`.

**Interfaces:** Consumes R1's v16 migration arm. Presets: Corail (coral, default), Ambre (amber), Sauge (sage), Bleu (blue), Lavande (lavender); then Windows, Personnalisée.

- [ ] Tests first: `v15_lagoon_rose_graphite_become_custom_with_their_hex`; UI offers exactly the 5 presets + Windows + Personnalisée; ColorPicker: pointer drag on the SL area and hue strip updates a local preview without calling ipc, release/Enter commits once (`setAccentCustom` then `setAccent("custom")`), arrow keys move by 1 % (Shift 10 %), hex field accepts `#rrggbb` and rejects others with a French message; « Ajustée pour rester lisible » still shown when adjusted; preview row (switch on, selected row, slider, today cell) wears the pending colour.
- [ ] Implement without a native `<input type="color">` dialog; the picker is visible on the page.
- [ ] Fixture/guards if the choice set changes; full gate, commit `feat: pick any accent colour on the page, with five presets`.

### Task R5: Readable switches

**Files:** findings § D. `views/settings/controls/controls.css` 11-47, `Switch.tsx`, `pages/BarWidgetsGroup.tsx` 63-70 (use `Switch`), `views/control/control.css` 115 (CC chip off state).

- [ ] Tests first: BarWidgetsGroup renders the shared `Switch`; CSS-text test: off track is not `--at-raise` and has an inset ring; record measured contrast of the off track against its group in both themes (≥ 3:1).
- [ ] Implement: off track ink 26 % dark / 22 % light (or `--at-line3` if it reaches 3:1) + 1 px inset ring; knob white with a soft shadow; on track accent. CC chip off: visible ring.
- [ ] Full gate, commit `fix: make the switches readable when off`.

### Task R6: Collapsible widget configuration

**Files:** findings § E. `views/settings/Sidebar.tsx` 5-63, `settings.css` 209-230.

- [ ] Tests first: the « Configuration » group is a disclosure button (`aria-expanded`), closed by default; open when the current page is `weather`, `aircraft` or `lol`; toggling with Enter/Space; page ids unchanged.
- [ ] Implement with a chevron that rotates (motion setting respected).
- [ ] Full gate, commit `feat: fold the widget configuration list in settings`.

### Task R7: Bench and reinstall (controller)

- [ ] Debug build on the bench when the owner is away: slider 0/50/100 on every surface of § 7 in both themes; accent presets + free colour visible on menus/search/dock; switches; widgets list; record in `docs/recette/customization-surfaces.md` (« Révision »).
- [ ] Release build, back up the owner's settings, install with `/S`, relaunch; tell the owner what to check.
