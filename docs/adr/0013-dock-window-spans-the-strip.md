# 0013 — The dock window spans its strip

Status: written (issue #36). Replaces « Narrower than the reserved strip » in ADR 0007. Holds for each dock once ADR 0015 puts one on every screen.

> Captures cited here (`docs/screens/`, `docs/recette/captures/`) stay on the owner's machine, out of git.

## Context

The dock window was the shell's width plus `round(1,1 × icon)` on each side, centred in the strip (ADR 0007), so that it took no click outside the dock. The view centres the shell in the window. When an app joins or leaves the dock, the shell grows or shrinks, and Rust moved and resized the window at once to keep it centred.

Two benches saw one frame of the dock 27 px aside each time an icon was added (#10 and #29). Bench of 2026-12-08, 125 %: the window went from `(1685,1995 469x165)` to `(1658,1995 524x165)` in one move; the next capture showed the old picture (without the new icon) at the new origin, 27 px to the left, then the view repainted (`docs/recette/captures/issue-29/add-icon-*.png`). DWM keeps showing a window's last picture, anchored at its top-left, until its content draws again; the shell was centred in the old width, so it appeared half the growth aside. ADR 0007 met the same frame vertically, when the window grew upwards, and the owner chose to keep the window still.

## Decision

- **The window spans the strip.** `dock_rect` is the strip itself (`dock_reserve`), and `hover_rect` raises it as before. Its rectangle depends on the screen and the dock's scale, not on its icons: an app joining or leaving moves nothing, and the view draws the wider shell in place. The window still moves when the primary screen or the dock's scale changes.
- **Clicks still reach the desktop around the dock.** The reason for the narrow window, taking no click outside the dock, is already served by the click-through of ADR 0007: off the shell the window has `WS_EX_TRANSPARENT`, whatever its width.

## Consequences

- No frame of the old picture aside when the dock grows or shrinks.
- Until the view's first shell report, the window takes every click (ADR 0007, `click_through`); that strip is now the whole width of the screen, 165 px high at 125 %, for that moment at the start.
- The name pills stand far from the window's sides; `tipShift` still keeps them inside near the screen's edges.
- `shell_width` no longer sizes the window; it stays the shell's width the view matches.
- To measure on the bench: an app opened and closed at 125 % (no frame aside), the click-through above and beside the shell across the strip, the slide (ADR 0012), opaque and glass.
