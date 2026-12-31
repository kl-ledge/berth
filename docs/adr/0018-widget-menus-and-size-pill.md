# 0018 — Widget menus, the gallery, the size pill and the tile motion

Status: written. Nothing here has run in the real app yet; the bench cases are listed under « To measure ». Builds on ADR 0001 (one window per widget), ADR 0004 (translucent surfaces) and ADR 0010 (the open-widget contract).

## Context

Lot C of the motion work changes how a person acts on a tile. The right-click menu is rebuilt around the widget (its icon, its source line, its own entries). Adding a widget moves from Réglages › Widgets to a gallery that rises from the dock. Hovering a tile offers its sizes in a pill. Tiles move: a resized tile and the tiles the layout moves glide, a new tile flies in, a removed one fades out.

Each of these hit the same constraint: a tile is a window the size of its card plus a shadow margin (none under glass), so nothing of a tile can be drawn outside its window, and WebView2 resizes at a cost of its own.

## Decision

- **The size pill is a separate window.** It hangs below its tile's bottom edge (`OVERHANG`, 14 logical px), which no tile window has room for. It is `WS_EX_NOACTIVATE`, shown with `berth_shell::show`, never focused, and its buttons never take the focus; the keyboard keeps the right-click menu. It shows after the pointer rests 300 ms on a tile and hides 250 ms after the pointer left the tile and the pill. It offers 1×1, 2×1 and 2×2 (the sizes the widget declares) and is never shown on a locked layout or while a tile menu is open. A pure state machine (`pill/hover.rs`) decides; one timer thread posts the main thread at its next deadline. The pill follows a gliding tile, goes with a removed one, and is dismissed by a grab, by opening the tile menu and by locking.
- **Tile motion moves windows, the view draws the final size at once.** A resize or a layout change glides the tile window frame by frame from its current place to its target (`windows/glide.rs`, on `berth_core::motion::RectTween`, 260 ms, the pop curve); the card inside is already at its final size. A sync that moves tiles without a resize request jumps them. Under `Reduced` and `None` motion nothing glides.
- **A born tile waits for its view, up to 400 ms.** A tile created for a flight (a gallery add, a duplicate) stays hidden on its start rectangle until its view says it is drawn (`tile_drawn`), then flies to its place. If the view is not drawn in 400 ms, the tile is shown at its place at once, without a flight; it is still told that it landed (`birth::land_now` sends the landing event), so its halo can play once its view listens. The flight starts at the centre of the gallery's preview, or at the original tile's centre for a duplicate.
- **A removed tile fades 140 ms and its window is destroyed at 160 ms.** The view keeps the last card it had so the fade has something to draw. Without motion the window is destroyed at once.
- **The landing halo is drawn inside the card.** There is no room outside a tile window, so the halo is an inset ring on the card, not a glow.
- **The gallery adds at the size chosen in it and replaces Réglages › Ajouter un widget.** It shows the chosen widget as it would look on the desktop, offers the size pill's sizes and starts at the smallest (amended 2026-12-31; it added at 1×1 before). « Ajouter un widget… » is in the Berth menu and in the tile menu, and both open the gallery. Réglages › Widgets loses its add buttons; it gains a button to the gallery with the settings rework (lot E of the motion work, `docs/superpowers/plans/2026-12-16-motion-lot-e-settings.md`). The widget is placed on the first free cell of the screen the gallery opened on; with no room the gallery stays open and says so.
- **« Dupliquer » keeps the original's size.** The copy goes on the first free cell of the original's screen. It is allowed while locked. With no room the row says « Pas de place sur cet écran » and the menu stays open.
- **A widget's own menu entries name existing intents only.** The manifest declares them (`menu`); the menu has no command of its own for them. Toggles and the League choice keep the menu open; actions close it.
- **Preview frames use the accent.** The move and snap previews are a frame in the accent colour with a translucent accent fill (`--frame-stroke`, `--frame-fill`), as in the mockup.

## Consequences

- A glass tile shows its blur rectangle during a shrink and during a removal fade: the window is the card, so the glass cannot follow a card smaller than its window. The glass measurement of the popup motion (lot A of the motion work, recorded with ADR 0004) applies.
- WebView2 resizes at every frame of a resize glide or a flight. Its cost is judged on the bench, not assumed.
- The pill and the gallery are popup windows like the menu (`popup.rs` dresses them with the same glass).
- The pill is not clamped to the monitor's work area: a tile on the bottom row has its pill over the dock.

## To measure

- The 400 ms wait against a cold WebView2: a longer boot makes the flight fall back to an appearance in place, with the halo only.
- Per-frame resize of WebView2 tiles during a glide, and the removal fade of a glass tile.
- Foreground hand-off from the Berth menu to the gallery; the pill with the tile menu open or during a drag.

## Amendment 2026-12-31

Tiles take any size in cells their widget allows ([0010](0010-open-widget-contract.md)). The pill and the menu offer up to six of them, given by the core, and a third way is added: a handle on the tile's bottom right corner.

- **The handle is a window of its own**, `grip`, built like the pill: 30 × 30 logical px, 13 beyond the tile's right and bottom edges, where no tile window has room, and `WS_EX_NOACTIVATE`. It must also work over an external widget, whose view receives every press inside its tile. The pill's `Hover` drives both, and the pointer on either keeps both. It is not dressed with glass.
- **It shows only on a tile that has a choice**: its widget allows more than one size and the layout is not locked.
- **The pill makes room for it**: it moves left until it ends 4 px before the handle, and goes to the tile's top edge when there is no width for both. It is now kept inside the screen's work area, which replaces the consequence above that said it was not.
- **Rust follows the mouse during the gesture** (`berth_shell::track_cursor`), since the pointer leaves the handle at once. The existing preview frame shows the size in whole cells, and the `grip` window becomes its label, « 2×4 ». The frame is dashed, with « pas la place » or « non prévue », when the tile cannot take that size.
- **The handle never moves a tile**, neither this one nor a neighbour: a size that covers another tile is refused, and releasing then changes nothing. The pill and the menu keep their rule: a tile without room at its cell goes to the nearest free one. With the hand on the corner, a tile that jumped elsewhere would read as a fault.
- **Escape, the lock, the tile's removal and a pointer Windows cannot give (a UAC prompt) end the gesture** with nothing changed.
- **The keyboard's way stays the right-click menu.** The handle is hidden from assistive technology.
