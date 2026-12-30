# 0022: a window at its real size from its dock preview

Status: accepted (2026-12-30). Extends ADR 0016.

## Context

The owner wants what Windows' taskbar does: while the pointer rests on a preview, the window itself is shown. Three ways were weighed: a full-size DWM thumbnail; `DwmpActivateLivePreview`, which gives Windows' own effect but is not documented; raising the real window and putting it back, which changes the z-order and must restore minimized windows.

## Decision

- **A full-size live thumbnail** (`berth_shell::Peek`) in an empty native window (`Plate`), on the rectangle of the source, or where it would reopen when it is minimized. The source is never touched, and Berth reads none of its pixels.
- **At the top of the non-topmost band.** The docks, their glass plates, the bars and the preview panel are topmost, so all of them stay above. Standing just under the panel could cover the dock; just under the dock, hide its glass. The plate has no owner: a window that leaves the topmost band takes its owner out of it.
- **Not a fullscreen window for the shell**: the plate carries `NonRudeHWND`, or the bars would step aside for a peek of a maximized window.
- **Timing** (`berth_core::dock::PeekTracker`): 250 ms on the first card, then at once from card to card; it goes 100 ms after the pointer left the cards, and with the panel. The first one fades in over 120 ms unless animations are off.
- **After a click** the picture stays until the window is in front, 600 ms at most, so that nothing blinks.
- **The panel opens from one window**, not two, as Windows' does. The pending UAC prompt still opens none.

## Consequences

- A window minimized while snapped by Windows itself is shown at its size but not at its exact place: Windows remembers only the place from before the snap.
- Pressing a card's cross hides the picture, which could cover the question the application asks before it closes.
- The other windows are covered, not made see-through as by Windows.
- A window that is always on top stays above a peek.
- A window DWM gives no picture of (one run as administrator, possibly) shows nothing at full size.
- While a picture is up, it takes no focus, but a click on it is lost: Windows passes `HTTRANSPARENT` on within one process only. The pointer is on the panel meanwhile, so this covers the 100 ms after it left.
- To check on the owner's screens: 125 % and 150 %, a dock in glass, a maximized window beside another screen.
