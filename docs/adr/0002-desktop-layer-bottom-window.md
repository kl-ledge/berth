# 0002 — Desktop layer: an ordinary window kept at the bottom

## Context

Widgets must sit on the desktop, behind every application window, on monitors of different scales (3840×2160 at 125 %, 2160×3840 at 150 % on the owner's machine), receive clicks for dragging, and stay visible after Win+D. The trial (`berth-trial`, 2026-12-06, versions up to 0.0.4) measured the options:

- A transparent window made a child of the desktop (`Progman` / `WorkerW`): Windows reports it visible, nothing is painted. Below the desktop icons it gets no clicks either.
- An ordinary top-level window held at the bottom of the z-order: painted, gets clicks. Win+D hides it.
- Lifting the widgets above everything while the desktop (`Progman` or `WorkerW`) is the foreground window, and sending them back down otherwise, keeps them visible after Win+D. Foreground changes to Berth's own windows must not decide that layer, or the state oscillates.

## Decision

- Each tile is an ordinary top-level Tauri window, transparent, undecorated, without system shadow, out of the taskbar and Alt+Tab (`WS_EX_TOOLWINDOW`, `WS_EX_NOACTIVATE`), never a child of the desktop and never shaped with `SetWindowRgn`. `WS_EX_NOACTIVATE` does not keep a tile from activating: a press inside its WebView2 makes the tile the foreground window (measured at Task 12).
- `berth-shell::set_layer` puts tiles at the bottom (`HWND_NOTOPMOST` then `HWND_BOTTOM`) or above everything (`HWND_TOPMOST`). The app calls it on every foreground change not owned by Berth: above while the desktop is in front, at the bottom otherwise. New windows and dropped tiles take the current layer.
- When a tile takes the foreground while the desktop is not in front, the app (`front.rs`) puts that tile back at the bottom and gives the foreground back to the window that had it (another program's, or the settings window). It does nothing while the desktop is in front (the tiles are above everything then), on a right-click (the tile menu takes the focus and hands it back when it closes), or once the tile has lost the foreground. A drag puts its tile back on top at every move, since the hand-back sends the tiles down, and the drop restacks it.
- Windows are shown with `SWP_SHOWWINDOW | SWP_NOACTIVATE`: a plain show activates the window and takes the foreground from the user, even with `WS_EX_NOACTIVATE`.
- Positions and sizes are physical pixels from `berth-core` and applied with `berth-shell::place`, twice: a move onto a monitor of another scale triggers `WM_DPICHANGED`, on which the window library rescales the window to keep its logical size; the second call restores the physical size.
- Calls from threads other than the window's owner are posted (`SWP_ASYNCWINDOWPOS`), never waited for; window creation runs on the main thread.

## Consequences

- Measured on the Task 7 bench: five tiles at the expected rectangles behind the user's windows (`top=False`), `top=True` and visible after Win+D, back behind after the second Win+D; a tile dropped on the portrait screen takes the 1.5 size (243×267) and keeps it after a restart.
- Every non-Berth foreground change restacks the tiles; cheap for a handful of windows.
- A window that goes fullscreen while already in front is not tracked (lot 2).
- Explorer restarts re-run a full sync and send the tiles to the bottom; measured at the lot 1 acceptance run (`docs/recette/lot-1.md`, row 29): the tiles keep their windows and places, just above `Progman`.
