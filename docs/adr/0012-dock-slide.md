# 0012 — The dock slides as it hides and comes back

Status: written (issue #29). Measured on the bench at 125 % on 2026-12-08 (`docs/recette/issue-29.md`); 150 % is not measured yet (liquid glass was removed on 2026-12-16, ADR 0004 « Revision »).

## Context

The dock hides under a fullscreen window and while the window in front is maximized on its screen, and comes back when that ends or when the pointer touches the bottom edge (ADR 0011). It disappeared and reappeared in one frame. The owner asked for an opening and closing animation like macOS's dock: a short glide down as it hides, up as it returns, the glass plate with it, nothing moving during a drag or while the magnifier works, and no animation when Windows' animations are off.

Two windows make the dock under glass: the dock window (a WebView) and the plate under its shell (ADR 0007). The dock window is taller and wider than the shell, transparent around it. `SetWindowRgn` is out (AGENTS.md). Anything that moves must move both windows, or the acrylic shows beside the shell.

## Decision

- **The windows move, not the picture.** The slide moves the dock window and the plate with `SetWindowPos`, rather than translating the shell inside the view. A CSS transform would move the shell a frame or more ahead of the plate, which only Rust places; moving the windows keeps the view's picture still and asks DWM only to compose it elsewhere.
- **One batch per frame.** Each step moves both windows in one `DeferWindowPos` batch (`Plate::move_with`), which Windows applies in one screen update, the plate just under the dock window. Without a plate (opaque) the window moves alone.
- **Down by the strip's height.** The window goes down by the strip's height (`slide_distance`), from the top of the shell to the screen's bottom edge: at the end the shell has left the screen and only the empty margin above it is there; the window is then hidden (`SW_HIDE` through `SetWindowPos`). It comes back from that place. The hover rectangle and the strip do not move, so the reveal, the free zone and the tiles ignore the slide.
- **200 ms, eased in and out.** `berth_core::dock::Slide` holds a progress from shown (0) to hidden (1) that runs at a steady pace over `SLIDE_MS` = 200 ms; the offset is a cubic ease-in-out of it. A change of mind halfway keeps the progress, so the dock turns back from where it stands, without a jump; the curve is symmetric, so it retraces its way.
- **Paced on DWM's frames.** A `dock-slide` thread waits for each composed frame (`DwmFlush`) and posts one step to the main thread, which owns both windows; one step is in flight at most. The step reads the time since the last one, so a busy main thread skips frames but keeps the duration. The thread ends once the dock has arrived.
- **Held during a drag or the magnifier.** While the primary button is down (a window or an icon being dragged), or while the dock hides with the cursor on the shell (the magnifier at work), the slide does not move, wherever it stands (`slide_held`); it goes on once that ends. The time held does not count. The cursor never holds a return: the pointer at the bottom edge brings the dock back and the rising shell passes under it. The first bench held the return there, and the dock stopped one pixel up.
- **No animation when Windows says so.** Windows' « Animation effects » (`SPI_GETCLIENTAREAANIMATION`) is read at each change. Off, the dock stands at once where it must, as before this ADR. Chromium derives `prefers-reduced-motion` on Windows from the same value, so the views and the slide obey one switch. Unreadable, the slide runs (Windows' default).

## Consequences

- The dock window stands below its hover rectangle while hidden; any placement applies the slide's offset (`DockWindow::at`), and the shell rectangle the cursor watch and the plate use follows it.
- During a slide the window spills below the primary screen's bottom edge. On a layout with a screen under the primary one, the dock passes across that screen's top edge for up to 200 ms.
- Animations off, nothing changes from the previous behaviour, including no hold during a drag.
- Measured: the model's tests (berth-core), the batch move and the stacking it keeps (berth-shell, on Windows), clippy and the workspace's tests on Windows. Renders of the slide's frames: `docs/screens/dock-slide/`. On the bench at 125 %, translucent and opaque: about 200 ms each way, the plate at the same offset from the window at every reading, the hold under the magnifier and under a held button, the return from the bottom edge, no slide with the animation effects off (`docs/recette/issue-29.md`).

## To measure

Still to measure: 150 %. The list the first bench followed, at 125 %, under opaque and translucent: a maximized window brought to the front (the dock glides down in about 200 ms, the plate on the shell at every frame of a capture); the pointer at the bottom edge (it rises back); the pointer leaving halfway (it turns back without a jump); Windows' animation effects off (no slide); a window dragged while it would hide (it waits for the drop); the cursor on the shell when a maximized window comes in front by the keyboard (it waits until the pointer leaves).
