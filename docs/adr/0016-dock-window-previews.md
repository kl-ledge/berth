# 0016 — Dock window previews

Status: written. Measured on one screen only (see « To measure »). The two-window threshold is replaced by ADR 0022, which also shows the hovered window at its real size. Builds on ADR 0013 (the dock window spans its strip) and ADR 0015 (a dock on every screen).

## Context

The dock is to show, over an app's icon, a panel with a live picture of each of its windows. The picture has to be painted inside a transparent Tauri window, over a web view. Two ways were weighed: a still capture of each window (copied pixels, refreshed by hand, and nothing to show for a minimized window), or a DWM thumbnail, which DWM draws from the source window's own surface.

The doubt was whether DWM paints a thumbnail over a web view at all, or whether the web view's surface covers it. A trial (scratch crate, not committed) answered it on 2026-12-16, on the only screen connected, 1920×1200 at 100 %:

- **Destination.** A transparent, undecorated, always-on-top Tauri window with `WS_EX_NOACTIVATE` and click-through on, built like the dock's, over an opaque grey page. Two thumbnails were registered on it, of a red and a blue window the trial had created. Both were drawn over the web view at the asked rectangles: centre pixels 241,0,0 and 57,21,255, margin 128,128,128.
- **Minimized window.** The blue window, minimized one second earlier, kept its picture and its source size (422×332, the same as before).
- **Stretching.** DWM stretched the 422×332 picture to the 400×300 rectangle it was given: it does not keep the ratio, so the caller must.
- **Frame.** The picture is the whole window, title bar included; its rounded corners let what is behind the panel show through.

## Decision

- **Live DWM thumbnails, not still captures.** `berth_shell::Thumbnail` (`DwmRegisterThumbnail`, `DwmUpdateThumbnailProperties` with the whole window, `DwmUnregisterThumbnail` on drop). Nothing is copied by Berth, the picture is live, and minimized windows are covered.
- **Registered on the panel's own window.** No plate stands in front of the web view: the trial made that fallback unnecessary.
- **One `preview` window, apart from the dock's.** A single window for every dock, created hidden and reused, never focused, built like the dock's. Growing the dock window to hold the panel would bring back the frame of ADR 0013.
- **Timing.** The panel opens when the pointer has stayed 400 ms on the icon of an app with at least two windows, and closes 250 ms after the pointer has left both the icon and the panel.
- **Titles and the close cross stand above the picture.** Nothing can be drawn over a DWM thumbnail (it is composed over the web view), so each card's title and cross sit in the web view, above its picture.
- **The caller keeps the ratio.** It fits each source size into the card, since DWM stretches.

## Consequences

- No pixel of another app's window is read or stored by Berth.
- A minimized window shows its last picture, as measured.
- The panel's rounded corners and the title bar's colour belong to the source window, not to Berth.
- A `Thumbnail` is created and dropped on the thread that owns the destination window.
- To measure: 125 % and 150 %; a window minimized for a long time; Store applications (their frame window and its content).

## Motion (2026-12-16)

The panel rises from its icon and its cards land one after the other (spec lot A). DWM composes the live pictures over the web view, outside its CSS transforms, so a picture shown at once would stand still while its card moves. Each picture is therefore drawn only once its card has landed (`preview::motion::picture_delay`: the rise and the card's place in the cascade under `full`, the fade under `reduced`, at once under `none`), and only if the panel still shows the same opening by then. When the panel leaves, its pictures are dropped at once and the empty cards play the exit. A new reading of the app's windows (one opened, closed or retitled) is the same hover: the panel keeps one session per stay on an app (`preview::session`, new with the app or after a close), `popup::shown` is keyed by it, and the view, told by the content's `session`, measures the new cards where the card stands without entering again; their pictures are drawn at once.
