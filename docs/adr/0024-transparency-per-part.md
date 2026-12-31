# 0024: a transparency per part, without blur on the desktop

Status: accepted (2026-12-31). The owner validated the design (`docs/superpowers/specs/2026-12-31-transparency-design.md`) and its mockup. Replaces [0021](0021-bare-surfaces.md), and the bar, tile and dock part of [0004](0004-translucent-surfaces.md).

## Context

One slider (`glassPct`) dressed everything, and three switches (`bare`) removed the ground of the bar, the widgets or the dock. Between the two there was nothing: a part was either on Windows' blur or had no ground at all.

## Decision

- `Settings::transparency` holds a mode, one value for all and one per part: bar, widgets, dock, menus and windows (settings version 24). Each mode keeps its own values. The snapshot carries what is stored (`transparency`) and what each part wears (`worn`).
- The bar, the tiles and the dock never have Windows' blur behind them. To Windows they are the opaque windows of before, with their shadow margin; their view fades the card, its lines and its shadow with `--t` (`fade.css`). At 100 they are bare (`bare.css`).
- They follow the Theme setting at every value: in the light theme the text is dark, at 100 too.
- Menus and windows keep the blur, over a ground of `100 % - 40 % x t`, never under 60 %: they open above applications, not only above the wallpaper.
- An earlier setting is converted once: a bare part becomes 100, the others take the value whose card is as dense as before.

## Consequences

- Moving a slider changes no window's frame, place or click zone, so nothing is dressed again. The dock's plate and the glass handshakes of the bar and the dock are gone.
- When the theme and the wallpaper oppose each other, small text is hard to read near 100. The person chooses the value; the page's preview shows it.
- In the dark theme at 100, the main text of a menu over a white application measures 3.5:1 (4.7:1 at 75, the value the former maximum becomes).
- Windows' « transparency effects » switch makes menus and windows opaque. It does not change the bar, the tiles and the dock, which have no blur to remove.
- An installed widget receives `transparency` and `theme` beside `bare`; one written before needs no change.
