# The settings window as a real window

Date: 2026-12-22 · Status: approved by the owner in conversation.

## Why

The owner cannot size the settings window or place it like another program's window. Moving it by its title bar already works. It is built at a fixed 1200 × 800, and Berth's placement refuses every window of its own process.

## Goals

- **Resize** by the edges and corners. Minimum 940 × 560 logical (the longest choice, « Masquer le dock », fits), less on a small work area. The left column keeps its 480 px (the preview is 440 px wide); the page pane takes the rest.
- **Maximize and restore** with a button between minimise and close, and by a double click on the title bar. The dock hides as for any maximized window.
- **Berth's placement** applies: the Ctrl Alt chords, the Win+arrows, and the drag to an edge or corner with the preview frame and the margin.
- Closing and reopening keeps position and size.

## Non-goals

- Position and size do not survive a restart of Berth. No settings schema change.
- Tiles, menus, panels, the gallery and the « Quoi de neuf » window do not change and are still never placed.

## Constraints

- The window stays frameless, with its search in the title bar and the « Transparence » glass.
- No `SetWindowRgn`. `unsafe` stays in `berth-shell`.
- Windows behaviour is checked by the Windows CI, then by the owner on a release.

## Approaches

1. **Frameless window made resizable, maximizable and placeable (chosen).** Keeps the look; needs one exception to the "never our own windows" rule.
2. Windows' standard frame. Everything native, but the title bar with the search and Berth's look are lost.
3. Resizing only. Quicker, but shortcuts and edges would still do nothing.

## Left to the builder

How the exception is expressed, the exact minimum size, and the maximized look (square corners).
