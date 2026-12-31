# 0021: bare surfaces

Status: replaced on 2026-12-31 by [0024](0024-transparency-per-part.md): « Sans fond » is a part's transparency at 100, and follows the theme.

## Context

The owner wants the top bar, the widgets and the dock, each on its own, to be drawn straight on the wallpaper (« Sans fond »). ADR 0004 gives two surfaces, derived from the « Transparence » slider: opaque and translucent.

## Decision

- `Settings::bare` holds three booleans (settings v21). `Settings::surface_of(part)` is `Opaque` for a bare part, else the slider's surface.
- To Windows a bare part is opaque: no accent blur, no acrylic, no dock plate, tiles keep their shadow margin. Only the view differs: its root wears `data-bare` and the dark theme, and the CSS removes the card.
- Popups and Berth's windows keep `Settings::surface`.

## Consequences

- Switching a part to bare re-dresses only its windows, through the path the slider already uses at 0.
- A bare part ignores the Theme setting and `prefers-reduced-transparency`: it is an explicit choice, and there is no blur to remove.
- Small text over a light wallpaper is less readable; the owner accepts it.
