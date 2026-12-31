# 0004 — Translucent and liquid glass surfaces: Windows acrylic, window = card

Status: accepted. The owner saw the trial sheet (`docs/screens/surfaces/planche-essai.png`, commit 5e9a8c0) and decided « Acrylique + verre liquide ». Both glass surfaces ship in lot 1, and mica and blur are dropped. The trial record is kept below. The decision and what shipped are at the end.

> Amended on 2026-12-16 (« Revision: one Transparence slider, no liquid glass » at the end): liquid glass is gone, and the surface derives from one slider. The sections before it are the record of what was decided then.

> Amended on 2026-12-28: the bar, the widgets and the dock can each be drawn with no surface at all, see [0021](0021-bare-surfaces.md).

> Amended on 2026-12-31: the bar, the widgets and the dock no longer have Windows' blur, and each part has its own transparency, see [0024](0024-transparency-per-part.md). Menus and windows keep the blur.

> Captures cited here (`docs/screens/`, `docs/recette/captures/`) stay on the owner's machine, out of git.

## Context

Before this ADR the spec offered three surfaces: opaque (shipped), translucent (card at 70 %, 24 px blur) and liquid glass (card at 26 % dark / 10 % light, values replaced by the Decision below, 14 px saturated blur, 135° sheen, light top edge, white border at 26 %). In a transparent window CSS `backdrop-filter` only blurs the webview's own content, never the desktop behind it, so both values need Windows' own blur. That blur covers a window rectangle, while a tile is a card with a 20 px radius inside a window that also holds its shadow margin (10, 6, 10, 22 logical px; now (6, 2, 6, 10), PR #56).

## What was tried (trial, task 15 steps 1 to 3)

All trial code is behind environment variables; without them Berth behaves exactly as before (opaque, system theme):

- `BERTH_SURFACE_TRIAL=acrylic|mica|blur` applies `window-vibrancy` 0.8 to each tile window. On this machine (Windows 11 build 26300, transparency effects on) that crate maps to:
  - acrylic → `DWMWA_SYSTEMBACKDROP_TYPE = DWMSBT_TRANSIENTWINDOW` (build 22523+; its colour argument is ignored);
  - mica → `DWMSBT_MAINWINDOW`;
  - blur → the undocumented `SetWindowCompositionAttribute(ACCENT_ENABLE_BLURBEHIND)` (crate note: poor performance when moving on 22621+).
  All need a transparent, undecorated window with a transparent page, which tiles already are. Odd instance ids get the translucent tint, even ids the liquid glass tint (`data-tint` in `berth.css`), so each capture shows both side by side.
- `BERTH_THEME_TRIAL=dark|light` forces Berth's theme (`data-theme` on the root, and `DWMWA_USE_IMMERSIVE_DARK_MODE` on the tile). Windows' theme was never touched.
- `BERTH_REMEDY_TRIAL=active,round,region,inset` (any combination), the cheap remedies, in `berth-shell::surface_trial`:
  - `active`: `WM_NCACTIVATE(TRUE)` sent once, so DWM draws the window as active;
  - `round`: `DWMWA_WINDOW_CORNER_PREFERENCE = DWMWCP_ROUND`;
  - `region`: `DwmEnableBlurBehindWindow` with a rounded blur region the size of the card (a blur region, not a window region);
  - `inset`: the tile window shrunk to the card itself (no shadow margin), the view drawing the card at its corner.
  `SetWindowRgn` was not tried: it is forbidden on Berth's windows, and on a transparent overlay in Ledge it turned clear pixels white.

Bench: debug build, four tiles (two small clocks, two large weather tiles) on the portrait screen (2160 × 3840 at 150 %) over the owner's animated wallpaper, from a bench `settings.json` deleted afterwards. Real screen captures (`bt shot`), and `bt dragshot` for a capture in the middle of a drag (30 cursor steps of 16 ms, capture at step 15, no pause).

## Captures

The trial's per-capture files were removed once the owner had decided, to keep the repository small. Its contact sheet stays as `docs/screens/surfaces/planche-essai.png`. In each pair there, the translucent tint is on the left and the liquid glass tint on the right. The final captures are listed under « Decision ».

## Observations

**Acrylic.**
- Alone, it is a flat grey rectangle over the whole window, shadow margins included: a system backdrop shows its inactive fallback colour, and a tile is never active (`WS_EX_NOACTIVATE`).
- With `active` it is a real frosted blur of the wallpaper, in the dark or light material, but still a sharp rectangle over the shadow margins.
- `round` rounds the window, not the card: DWM's radius is about 8 px, at the window's edge, around the margins.
- `region` changes nothing (the system backdrop ignores the blur region).
- `inset` + `round` gives the best result: blur only behind the card, with 8 px corners under a 20 px card. A thin blurred sliver shows in each corner between the two radii, visible on a light wallpaper. The CSS shadow is lost with the margin.
- Edge highlight: the liquid glass top edge and white border read well over the blur, in both themes.
- Legibility: translucent (70 %) is as legible as opaque. Liquid glass (26 % dark, 10 % light) lets the wallpaper's colours through. On a saturated area (pink and purple here), the secondary text (`--at-ink2`: min./max., weekdays, low temperatures) gets weak. The clock hands and the large temperature stay legible.
- Drag: no trail or ghost in any capture, and the tile followed the cursor (mid-drag position as expected). But a single click on a tile, so any drag, drops the active look: the tile goes back to the flat fallback until Berth restarts. The `active` remedy holds only until the first click.

**Mica.** Flat in every case: near-black dark, near-white light, rounded with `round`. No wallpaper shows through. Mica tints from the wallpaper image Windows knows, not from what Wallpaper Engine draws. It is an opaque surface with no translucency, so it serves neither value.

**Blur.** A black rectangle over the whole window in every case (with or without a colour, with `active`, with `inset`), on build 26300. In light it turns the tile grey to black and the liquid glass tile becomes unreadable (dark ink on black). Unusable here.

**Corners, summary.** Windows' blur covers the window rectangle. The only way to keep it off the shadow margins is a window the size of the card (`inset`). DWM then rounds at about 8 px, not 20. Matching the card would need a 8 px radius on tiles (against the spec), or a window region (forbidden).

## Recommendation (trial)

| Surface | Windows effect | Recommendation |
|---|---|---|
| Translucide | acrylic (`DWMSBT_TRANSIENTWINDOW`), window = card, `DWMWCP_ROUND`, kept active | Propose with reservations. It looks right at rest in both themes. Three conditions: keep the active look past clicks (handle `WM_NCACTIVATE` in the tile's window procedure, not measured), accept 8 px blurred corners under the 20 px card, and draw the shadow another way (DWM shadow, not measured). |
| Verre liquide | same acrylic | Propose with stronger reservations. It has the same conditions, and at 26 % / 10 % its secondary text is weak over a saturated wallpaper. A stronger tint (about 40 % / 25 %) would need another capture. |
| (either) | mica | Reject: flat, no translucency on this machine. |
| (either) | blur (accent) | Reject: black rectangle on build 26300. |

## Decision (owner, after the trial)

`AVAILABLE_SURFACES = ['opaque', 'translucent', 'liquid']`. Choosing a surface in Réglages › Apparence applies it to every tile at once, without a relaunch.

- **Effect.** Both glass surfaces use `DWMWA_SYSTEMBACKDROP_TYPE = DWMSBT_TRANSIENTWINDOW` (acrylic), through `berth-shell::set_glass`, applied and removed on the fly by `windows::sync` when the setting changes. `window-vibrancy` and the trial variables are gone. `BERTH_THEME_TRIAL=dark|light` stays as a documented bench tool.
- **Always active.** `set_glass` subclasses the tile window (`SetWindowSubclass`) and passes `WM_NCACTIVATE` on always as « active ». It also sends one `WM_NCACTIVATE(TRUE)` up front. Measured on the bench: the acrylic stays live at rest, after a click, during and after a drag, and after a click on the bare desktop gave the foreground to Explorer.
- **Window = card.** `berth-core::layout::window_margin(surface)` is `SHADOW_MARGIN` for opaque and zero for glass. `Grid::window_rect`, `resolve` and `drop_window_at` take the surface, while cells, tile rectangles and drop cells do not change (tests `glass_surfaces_have_no_window_margin`, `the_window_of_a_glass_tile_is_its_card`, `resolve_gives_glass_tiles_their_card_as_window_and_keeps_cells`, `drop_window_at_adds_no_margin_under_a_glass_surface`, `set_surface_changes_the_windows_not_the_cells`). The view mirrors it (`windowMargin`). The shadow is DWM's own: with rounded corners DWM draws one, so the CSS outer shadow is dropped for glass.
- **Corners.** Two options were measured on the liquid tile, dark and light (`docs/screens/surfaces/coins/`).
  - a. DWM's `DWMWCP_ROUND`, with the glass card at 8 px. The edges match, there are no white pixels, and DWM's shadow is there. **Kept.**
  - b. A 20 px × scale window region on the glass window, with DWM rounding off. The region does not clip the acrylic: the backdrop stays a rectangle with square corners around the 20 px card, and DWM's shadow disappears. There were no white pixels, but it is worse than a. **Dropped**, and the measure code was not kept (`SetWindowRgn` stays out of Berth).
  The glass radius is 8 px against the mockup's 20 px. Opaque keeps 20 px.
  DWM's corner follows the monitor DPI but not the widget zoom (CSS `zoom` on the tile view). The glass card radius is therefore `8 / zoom` px inside the zoom (`glassRadius(widgetPct)`, set as `--glass-radius` on the frame), so it stays 8 logical px at every widget scale. Measured on the portrait screen (150 % DPI) at widget scale 75 % and 150 %, liquid dark and translucent light: all corners follow DWM's curve, with no bare acrylic and no cut edge (`docs/screens/surfaces/coins/zoom-*.png`, sheet `zoom-75-150-corners.png`).
- **Liquid glass tint.** Kept: the 135° sheen, the light top edge and the white border at 26 %. The tint was raised until secondary ink (`--at-ink2`) reached 4.5:1 on the worst zones measured under secondary text in the captures (« Paris », min./max., weekdays, lows), at rest, after a drag and with another window in front.
  - Light: card at **80 %**, sheen unchanged. Worst 4.81:1, except as below.
  - Dark: `--at-bench` `#12100c` at **90 %**, sheen at half strength (0.11 / 0.015 / 0.05). Worst 4.67:1. With the card colour `#2c2924` the sheen alone keeps « Paris » under 4.5 even at 100 %.
  - Light exception: the zone of « Paris » lies under the DWM shadow of the tile above (the gutter is 21 px at 150 %). There it measures 4.18:1, and no tint raises it, because the shadow is drawn over the window: at 92 % it measured 4.28.
  - For comparison, translucent (card at 70 %, unchanged by this decision) measures 3.22:1 dark and 3.98:1 light.
- **Opaque unchanged.** An opaque tile never calls `set_glass` (except under the bench theme). Measured: after opaque → translucent → liquid → opaque in Réglages, the cards are identical to the pixel to the first opaque capture. Against the capture of commit 5e9a8c0 they are identical except the corner pixels, where the animated wallpaper shows through.
- **Tried and dropped during this step.** `DWMWA_NCRENDERING_POLICY = DWMNCRP_DISABLED`, to remove DWM's shadow over a neighbour. The shadow stays, and Windows draws an old caption (« Berth » and a close button) on the tile.

Final captures: `docs/screens/surfaces/<opaque|translucent|liquid>-<dark|light>-<small|large>-<rest|click|drag|after|away>.png`, `bascule-a-chaud.png` (a change applied on the fly), and the sheet `planche-finale.png`.

## Consequences

- Liquid glass is now about as dense as translucent, or denser: the contrast rule leaves little see-through. What sets it apart is the sheen, the edge and the darker base in dark.
- DWM's shadow of a glass tile falls on the tile below it, and is darker than the opaque CSS shadow. Stacking lower tiles above upper ones in the z-order would hide it. That is not done.
- Translucent stays below 4.5:1 for secondary ink. It was out of this step's criterion, so it is reported, not changed.
- Not measured: behaviour with transparency effects or energy saver off, on the primary screen at 125 %, over ordinary (non-animated) wallpapers, and GPU cost with many tiles.

## Lot 2: the top bar

Status: built and measured on the machine on 2026-12-07 (captures in `docs/screens/bar/surfaces/bench/`).

- **Strip.** Each bar window follows the setting on the fly, as tiles do: `bar::sync_bars` gets the surface and `bar/glass.rs` calls `surface::wear` (since 2026-12-08, `surface::dress`: the accent under translucent, see the last section). Same glass (acrylic under liquid, accent under translucent), with `Corners::Square` (`DWMWCP_DONOTROUND`): the strip spans its screen's top edge, as in the mockups' surface switch, which draw it square with only the bottom hairline. Same tokens as the tiles (`--translucent-fill`, `--liquid-fill`, `--liquid-line`, `--liquid-edge` in `berth.css`). The liquid hairline is the white border at 26 %, with the light top edge and the dark inner bottom edge of the mockup. In light it takes the theme's line (`--at-line2`): the white border cannot be seen on the light base.
- **Panels share the bar window** (superseded on 2026-12-16, see « Customization » below). An open panel grows the window to 640 px (landscape) or 768 px (portrait) below the bar, and the acrylic would cover that whole rectangle (a blur region does not clip it, see above). So the window takes its acrylic off before it grows and puts it back once it has folded (`bar::panel::wears_glass`). With nothing blurred behind them, a see-through tint over a white window brings the secondary ink under 4.5:1 (sRGB estimate, dark theme over white: panel at 88 % 3.55:1, liquid tint 3.74:1). Ruling: translucent panels stay opaque, liquid panels wear the liquid dress (sheen, white border, light top edge) on its full base (dark `#12100c` 5.12:1, light card 5.46:1), and the strip stands on the same full base until the acrylic is back. Rust reports each accepted change to the bar view (event `bar-glass`, command `bar_glass`), and the strip is see-through only while that state says the acrylic is on (`data-glass="on"`): the view never guesses it. The panels' rounded corners are therefore drawn by the view, never by DWM.
- **Transparency effects off.** `prefers-reduced-transparency: reduce` puts the strip on its full base; DWM draws the acrylic's flat fallback colour behind it.
- **Light liquid strip at 92 %.** Behind the strip, the light acrylic measured greyer than behind the tiles. At the tiles' 80 %, the date's secondary ink measured 3.93:1 (landscape) and 4.07:1 (portrait). At 92 % (`--bar-liquid-tint`, light only) it measures 4.82 to 4.92:1. The tiles keep 80 %.
- **Measured.** Live switching on both bars. Square corners, with no rounding and no bare acrylic at the screen edges. No frosted band with a panel open. A burst of captures after Escape shows full base, then acrylic, with no see-through frame. Win+D: the bars stay on top and the acrylic stays live. Bar size 75 % and 150 %: the acrylic covers the strip exactly. Secondary ink: opaque 5.20 (dark) / 5.45 (light); liquid 5.5–6.0 (dark) / 4.8–4.9 (light); translucent 4.5–4.6 (dark) / 3.25–3.43 (light), which is the known gap. The panels stand on their full base, readable over a white and a black window.
- **Not measured.** Windows' transparency effects off (the owner's setting was not touched), energy saver, GPU cost.

## Lot 5: the search panel

Status: built on 2026-12-07, rendered in a browser (`tools/render/search.cjs <out> <theme> <surface>`), not yet measured on the machine.

- **Its own window, so real acrylic.** Unlike the bar's panels (R19), the search card is a window of its own (`search`) and never grows past its card. It wears the acrylic as a tile does: `search::window::follow` calls `surface::wear` with `Corners::Round` on each sync, records the state only once DWM accepted it, and reports it to the view (event `search-glass`, command `search_glass`); the card is see-through only while that state is on (`data-glass="on"`). The glass decision is the bar's `glass_change`, with no panel area.
- **Window = card.** `berth_core::search::panel_margin(glass)` is 24 px around an opaque card and 0 under glass; `panel_rect(work, scale, card_height, glass)` keeps the card's top at 22 % of the work area in both modes. The card height the view reports (`search_resize`) is the card's own, so the same value serves both.
- **Corners.** 8 px under glass, DWM's corner, and no CSS shadow (DWM draws one). Opaque keeps the mockup's 16 px and its shadow.
- **Tints.** Raised from the tiles' so that the second ink reaches 4.5:1 over the worst acrylic measured so far. The backdrops come from two measures: the light acrylic behind the bar (R20, 3.93:1 at 80 %) is a grey of about 72/255, and the dark acrylic behind a translucent tile (3.22:1 at 70 %) one of about 146/255. sRGB estimate over them: translucent at 88 % gives 4.35 (dark) and 4.49 (light), so it goes to **92 %** (4.62 and 4.80); liquid light at 80 % gives 3.91, so **92 %** like the bar's strip (4.82 with the weakest sheen stop); liquid dark at 90 % gives 4.34 under the strongest sheen stop, so **94 %** (4.65). Opaque: 5.20 / 5.45.
- **Without the acrylic** (DWM refused, or before it is on), translucent is the opaque card and liquid wears its dress on the full base, as the bar's panels do. Transparency effects off (`prefers-reduced-transparency`) put the glass card on its full base too.
- **To measure.** The contrast of the second ink on the machine, over a white window and over the wallpaper, in both themes; DWM's corner and shadow; a live switch while the panel is hidden and then opened.

## 2026-12-08: translucent wears the dock's accent blur

Status: decided by the owner on 2026-12-08 (« Oui, comme le dock », then « Défini aussi les tiles comme le dock »), measured on the machine the same day.

- **Context.** In translucent, the top bar blinked without end, with nothing touched. Bursts of captures of the strip (every ~30 ms) showed its acrylic jumping between the real blur and DWM's flat fallback colour (bar 1: mean luminance about 62 against 50). Berth did nothing meanwhile: with the bar's subclass logging every message, none reached the window at rest; with its WebView2 hidden, the bare acrylic blinked the same. With Wallpaper Engine paused, the strip stayed on the flat colour on every frame. So DWM held the bar's acrylic on its inactive fallback whatever `WM_NCACTIVATE` had said, and drew the real blur for a frame each time the animated wallpaper behind it changed. Removing `WS_POPUP`, the owner window or the full width did not stop it. A tile under the same acrylic held still. Under liquid the 92 % tint hides most of the jump; under translucent's 70 % it shows.
- **Decision.** Under translucent, the bar and the tiles wear user32's accent blur with no tint, the dock plate's dress (ADR 0007): `surface::dress_of(Surface::Translucent)` is `Dress::Accent`, put on by `surface::dress` with the window's corners (`berth_shell::set_accent(w, accent, corners)`: square for the bar, round for a tile). The accent does not depend on the window looking active. When Windows refuses it, the window wears the acrylic instead and the log says so; a bar tries the accent again only at the next surface change, since asking at every sync would take its glass off and put it back each time. Liquid keeps the acrylic. The bar, the tiles and the dock now share the same glass under translucent. The search panel and the placement preview keep the acrylic.
- **Measured** (debug build, translucent, dark, Wallpaper Engine running). External test first: the accent put on the installed bar from another process gave 0 flat frames out of 300; taken off, 107 and 121 out of 150. With the change: 0 flat frames out of 150 on bar 1 (twice), on bar 2 and on a tile, and again after a bar menu opened and closed (the glass comes off and goes back on). The blur is real (the wallpaper's colours show through it), not the black rectangle the 2026-12-06 trial saw on a tile.
- **Consequences.** The rejection of « blur (accent) » above stands for that first trial only. The accent has almost no DWM shadow (`docs/recette/dock-accent.md`): translucent tiles lose most of theirs. The accent is undocumented and may change with a Windows update; the acrylic fallback stays. Not measured: light theme, liquid, transparency effects off, energy saver.

## 2026-12-08: a denser light tint behind the translucent strip

Status: decided by the owner on 2026-12-08 (« Oui, dans la 0.3.1 »), measured on the machine the same day.

- **Context.** Under the accent blur (section above), the light theme's translucent strip kept the tiles' card at 70 %. Over the owner's wallpaper, the date's secondary ink measured 2.83 to 2.86:1, under the acrylic's 3.25 to 3.43:1.
- **Decision.** In light only, the translucent strip wears the card at 80 % (`--bar-translucent-fill` in `berth.css`; since #58 `--translucent-tint`, shared with the tiles), the tint the light liquid tiles already use. Dark, the tiles and the panels do not change. 80 % is the lowest step tried that clears 3:1 with some room. The strip stays visibly see-through, like the tiles, rather than going to the liquid strip's 92 %.
- **Measured** (debug build with `BERTH_THEME_TRIAL=light`, translucent, Wallpaper Engine running, owner's wallpaper; secondary ink taken as the fourth darkest pixel of the date, background as the median, ten captures a second apart). Bar 1 (125 %): 70 % gives 2.83 to 2.86:1, 80 % gives 3.58 to 3.61:1. Bar 2 (150 %, portrait) at 80 %: 3.52:1. The clock (primary ink) at 80 %: 10.83:1.
- **Consequences.** The light strip is a little more solid than the light translucent tiles (until #58: both are at 80 % in light). Over a brighter wallpaper the date should stay above these figures, since the tint is light (not measured); over a darker one it is not measured either.
- **Not measured.** The acrylic fallback, when the accent is refused, at 80 %: the contrast can only rise from the 3.25 to 3.43:1 measured there at 70 %. The light translucent tiles were measured later, in #58 (next section).

## 2026-12-09: the light translucent tiles take the same 80 % (#58)

Status: asked by the review of #57 (issue #58); decided by Otto-2 in the owner's autonomy mandate (2026-12-09, « clore tous les points ouverts »), measured on the machine the same day.

- **Context.** The light translucent tiles kept the card at 70 % over the accent blur. Their 3.98:1 dated from the acrylic.
- **Measured before** (debug build with `BERTH_THEME_TRIAL=light`, translucent, the weather tile moved onto the owner's wallpaper on the portrait screen, Wallpaper Engine running; same method as the strip: fourth darkest pixel against the median, six to ten captures a second apart). Row 7: city name (secondary ink) 2.92 to 2.94:1, day names 3.26 to 3.30:1. Row 5: city 2.82 to 2.84:1, days 2.82:1.
- **Decision.** Under 3:1, so the light card goes to 80 % on the tiles as on the strip. One token, `--translucent-tint` (70 %, 80 % in light), feeds `--translucent-fill`, worn by the tiles and the strip; `--bar-translucent-fill` is gone. Dark does not change.
- **Measured after**, row 5, same method: city 3.51 to 3.54:1, days 3.56:1. Row 7 could not be measured again: a window of the owner covered it.
- **Consequences.** In light, tiles and strip wear the same translucent card again, at 80 %; the settings page's « Surfaces » preview follows the token. Dark keeps 70 % everywhere.
- **Not measured.** Only the weather tile at row 5 was measured after (row 7 was covered by a window of the owner, other widgets not measured); the dark theme; the acrylic fallback, when the accent is refused.

## Customization (2026-12-16): the popups get windows of their own

Status: built on `feat/customization` (spec `docs/superpowers/specs/2026-12-16-customization-design.md` § 7), contrast estimated, not yet measured on the machine (T10 bench).

- **Context.** Spec § 7 asks for the three surfaces on every UI of Berth: the bar's panels, the context menus and the dock's preview included. The ruling of Lot 2 (« Panels share the bar window »: the bar window grows under its panel and takes its acrylic off meanwhile, so the panels stay opaque under translucent) is superseded.
- **Decision: one popup window each.** The bar's panels (the Berth, application, « Fenêtre » and « Aide » menus, the tray list, the control center, the clock panel) are drawn by one `panel` window of their own (`panel.rs`), placed 6 px under the strip at the button that opened it. The bar window no longer grows and keeps its acrylic or accent with a panel open. The context menu (`menu`) and the dock's preview (`preview`) were already windows of their own. All three are dressed by `popup.rs`: the Surface setting's dress (`surface::popup_dress`: accent under translucent, acrylic under liquid, the acrylic in place of an accent Windows refused) with DWM's round corner, reported to the view (event `popup-glass`, command `popup_glass`). As everywhere else, a card is see-through only while that state says the glass is on (`data-glass="on"`); without it translucent cards are opaque and liquid ones wear the dress on their full base.
- **Decision: the popups take the search card's tints.** A popup floats over application windows, often white, like the search card, not over the wallpaper like a tile. Lot 2's estimate stands for them: at the tiles' tints the secondary ink falls under 4.5:1 over a white window (dark panel at 88 %: 3.55:1; liquid tint: 3.74:1), and the accent blur under translucent is untinted, so a white window behind stays white. So the popups wear the search's measured tints (Lot 5), not the tiles': translucent **92 %** in both themes, liquid **92 %** in light and **94 %** in dark (`--popup-translucent-tint-base`, `--popup-liquid-tint-base`, worn through `--popup-translucent-fill` and `--popup-liquid-fill` in `berth.css`). Like every other tint they go through `--glass-k`, so the « Transparence » slider can only make them more opaque. `prefers-reduced-transparency: reduce` still puts them on their full base, whatever the slider.
- **Shadow.** Under the default Opaque surface the popups keep today's drop shadows: the panels and the preview the light mockup's soft warm one in light, the context menus `rgba(0, 0, 0, 0.7)` in both themes. Under glass the window is the card alone and DWM draws the shadow.
- **Consequences.** A click outside an open panel now reaches the window under it instead of the grown bar window's transparent backdrop; the panel still closes, through the foreground change (to confirm with the owner at the bench). The placement preview plate keeps the acrylic whatever the Surface.
- **To measure** (T10 bench, `docs/recette/customization-surfaces.md`). The secondary ink of a menu, a panel and the preview over a white and a black window, in both themes, under translucent (accent) and liquid (acrylic), at « Transparence » 100 %.

## Revision (2026-12-16, evening): one Transparence slider, no liquid glass

Status: built on `feat/customization` (spec `docs/superpowers/specs/2026-12-16-customization-design.md` § 8), not yet seen by the owner.

- **Context.** After installing build `479b621` the owner asked: « Supprime complètement le verre et alors la transparence suffit pour faire le lien entre opaque et translucide. » Three surfaces and a separate intensity slider were one control too many, and the liquid glass, as dense as translucent once its contrast rule applied, set itself apart by its sheen alone.
- **Decision: one slider.** Réglages › Apparence keeps a single « Transparence » range, 0 to 100 by steps of 5, its ends « Opaque » and « Translucide », never disabled. The stored `surface` is gone; `glassPct` is the only control (`Settings::glass_pct`, default **0**, today's default Opaque). The surface is derived (`Settings::surface`, `Surface::of_glass_pct`): 0 is opaque (no dress, the shadow margin, no dock plate, a solid placement preview), above 0 translucent (the accent blur, window = card). Every tint is `base + (100 % − base) · (100 − pct) / 100` (`--glass-k`), so 1 is near-solid over the blur and 100 the translucent glass as it was. The snapshot still carries `surface`, derived, for `data-surface`. The intent `set_surface` is removed; `set_glass_pct` alone changes the surface, and crossing 0 re-dresses every window and changes the tile geometry at the sync after the intent, as the surface switch did.
- **Decision: no liquid glass.** The `liquid` variant, its CSS dresses and tokens (`--liquid-*`, `--bar-liquid-tint`, `--popup-liquid-*`, `--search-liquid-*`), its placement-preview tints and its tests are removed. DWM's acrylic (`Dress::Acrylic`, `berth_shell::set_glass`) stays only as the fallback when Windows refuses the accent.
- **Migration (settings v16).** Before reading a document older than 16: `surface` opaque or absent → `glassPct` 0; translucent or liquid → `glassPct` kept, 100 when absent (v12 and earlier). The `surface` field is dropped and no longer written. A translucent document at `glassPct` 0 (possible in v13 to v15, a 100 % tint over the blur) becomes opaque, which looks the same.
- **Consequences.** A liquid user lands on translucent at the same slider value: the sheen and the white edge go. ADR 0007's liquid shell, ADR 0008's liquid control center and ADR 0012's « liquid not measured » no longer apply.

## Every surface as transparent as the tiles (2026-12-16, evening)

Status: built on `feat/customization` (spec § 8), decided by the owner, not yet measured on the machine.

- **Context.** With the build `479b621` installed, the owner found that « toutes les fenêtres supplémentaires ne respectent pas le style transparent »: the bar's menus, the tray list, the control center, the clock panel and its calendar, the dock's previews, the context menus, the search and the settings looked solid. The popups and the search wore a 92 % tint (« Customization » above, Lot 5), which reads as a solid card over the blur; the settings window was never dressed. Asked how transparent they should be, the owner chose « aussi transparent que les tuiles ».
- **Decision: the tiles' fill everywhere.** The popups (`.berth-menu`, `.berth-panel`: menus, tray list, control center, clock panel, preview), the search card and the settings card wear `--translucent-fill` (70 % dark, 80 % light, pushed toward 100 % by `--glass-k`) once their glass is on. The `--popup-translucent-*` and `--search-translucent-*` tokens are gone. The control center's and the clock's modules stay ink washes (6 % dark, 4 % light) over the glass card, the context menu's size row and the settings sidebar become ink washes too, and the settings groups already were.
- **Decision: the owner overrides the popup contrast rule.** The rule of « Customization » (secondary ink at 4.5:1 over a white window, hence 92 %) no longer holds for the popups, the search and the settings: at 70 to 80 % the secondary ink falls to about 3.5:1 over a white window (Lot 2's estimate). The owner accepts a less contrasted ink over a very light ground; the « Transparence » slider makes every card denser, and `prefers-reduced-transparency: reduce` still puts each card on its full base, whatever the slider.
- **Decision: the settings window wears the glass.** Spec § 7 kept the settings opaque; the owner wants « toutes les fenêtres ». The settings window is dressed by `popup.rs` like the popups (at its creation and at every sync, accent blur with DWM's round corner, acrylic once Windows refused it), its view marks `data-surface` and `data-glass`, and the card takes DWM's 8 px corner under glass.
- **Consequences.** The pages Réseau, Bluetooth, Son, Mélangeur and Notifications opened from the control center are Windows' Settings app (`ms-settings:`): Berth cannot dress them. `useRootSurface` now runs before the paint, so a window no longer paints one solid frame before its glass.
- **To measure.** The secondary ink of a menu, a panel, the preview, the search and the settings over a white and a black window, both themes, at « Transparence » 100.

## Leaving popups (2026-12-16, motion lot A)

Status: built on `feat/motion-menus` (spec lot A § 2), not yet seen by the owner.

- **Decision: the view plays its exit, Rust hides.** A popup asked to leave (`popup::leave`) is not hidden at once: Rust sends `berth://popup-out` with a token, the view plays its exit and answers `popup_out_done(token)`, and Rust hides the window then, or at the latest 160 ms (`OUT_DEADLINE_MS`) after asking, whichever comes first. Under the motion level `none`, and for a popup not shown, Rust hides at once and sends nothing.
- **Decision: tokens, not timers alone.** Each leave takes a fresh token (`popup/motion.rs`). A popup shown again during its leave cancels it, and the old leave's deadline or a late `popup_out_done` then hides nothing, since only the current token hides. A leaving popup asked to leave again keeps its first token.
- **Decision: the view is told where it opens.** `popup::shown` sends `berth://popup-shown` with the anchor, in physical pixels from the window's top-left and clamped inside it, only when the view must know: it was hidden or leaving, the opening has no key, or the key changed.
- **Consequences.** `popup_out_done` is granted to the windows that call it only (`menu` through `dock-menu.json`, `panel`, `preview`), never through `default.json`.

## Glass fades, it does not move (2026-12-16, motion lot A, interim)

Status: built on `feat/motion-menus`, interim until the A1 bench (lot A plan, Task 1) has measured the glass around a moving card.

- **Context.** DWM's blur is the window's, not the card's: a card that grows, rises or sinks inside a translucent window moves against a glass that stays still, and its edge shows the window's rectangle during the movement. Whether that reads well is not measured yet.
- **Decision: `GLASS_MOVES=no` for now.** Above « Transparence » 0 (`data-surface="translucent"`), the menus, the bar's panels and the dock preview only fade, in and out, under the motion level `full`; nothing scales or slides. The preview's window cards keep their rise, which happens inside the card. At 0 (opaque) the cards pop, rise and sink as the spec's table asks.
- **Where the switch lives.** In `apps/berth/src/styles/motion.css`, the « Glass switch » rules on `:root[data-surface="translucent"][data-motion="full"]` (`berth-fade-in` / `berth-fade-out`, the preview's exit included); `apps/berth/src/lib/motion.css.test.ts` pins them. Going to `GLASS_MOVES=yes` after the bench means removing those rules; no Rust changes.
