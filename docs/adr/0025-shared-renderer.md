# 0025: one renderer for the light windows

Status: accepted (2026-12-31). The owner validated the design (`docs/superpowers/specs/2026-12-31-light-engine-design.md`), of which this is the first lot.

## Context

Each window of Berth had its own renderer process: 14 of them for eight tiles on two screens, 498 MB of the 789 MB that Berth took a minute after its start. Chromium has an option that gives them one (`--process-per-site`); Microsoft advises against the browser's own options in a product.

## Decision

- WebView2 gives one renderer to the pages that a page opened. A hidden page, `host.html`, is made first. `share::builder` makes a window empty, in that page's environment; the page then calls `window.open`, and Berth names that window in `NewWindowRequested`. A ticket in the address, used once, says which. The new page forgets who opened it.
- `apps/berth/src-tauri/src/share.rs` is the only place that makes a window (a test reads the sources). The settings, the gallery and « Quoi de neuf » are heavy and seldom open: `share::builder_apart` keeps their own renderer, which goes with them.
- A window that frames an installed widget (its tile, the hidden page of its line in the bar) is made apart too. In a window opened by another page, WebView2 no longer asks Berth for the files of a frame of another site, and looks for them on the network; adding the filter again changed nothing. The small engine (ADR to come) does away with these frames.
- Permissions do not change: a capability names a window, not a process.
- One failure now takes every light window. `berth_core::renderer` decides the repair:
  - the renderer ended: the hidden page, then the others, are loaded again in their windows, which stay in place;
  - the hidden page has not answered for ten seconds: its process is ended first, then the same;
  - the browser ended: Berth starts again, and tells the new one how many failures there were (`--windows=N@<time>`, which holds a minute);
  - three failures within two minutes: Berth starts again with a renderer per window (`--windows=apart-0@<time>`), until its next start;
  - a browser that ends a third time even so: Berth quits, which gives the Windows taskbar back;
  - the renderer ended while a window was opening: WebView2 loses that window's scripts, so Berth starts again;
  - a window's page that has not come ten seconds after it was asked for: that window loads it alone, and when none ever came, all of them do;
  - no hidden page ten seconds after the start: each window loads its page alone, without starting again.
- A page with its own renderer that ends is loaded again, twice at most within two minutes. Edge's error page is off everywhere.

## Consequences

- A window must be made on the main thread, and its page starts to load a moment after `build()` returns: Tauri does not know the window yet when the hidden page would ask for it.
- A script that never ends in one of Berth's own pages stops them all, up to ten seconds and the repair. An installed widget's frame has a process of its own and cannot do that.
- When Berth starts again, what was being typed in the settings is lost. A renderer that ends alone does not touch them.
- Pages that shared a renderer keep sharing it, even once its process ended. That is why ending the sharing takes a new start.
