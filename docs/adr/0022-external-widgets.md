# 0022: external widgets

Status: accepted (2026-12-30). Nothing is built yet beyond the lot 0 trial.

## Context

Widgets that serve one person had to ship to everyone (ADR 0010: "Widgets ship with Berth's source"). The owner wants anybody to make a widget without Berth developing or integrating it. The code of such a widget is not reviewed.

## Decision

- An external widget is a folder in `%APPDATA%\Berth\widgets\<id>\`: `widget.json`, `view.js`, and an optional program. The format is in the [spec](../superpowers/specs/2026-12-30-external-widgets-design.md).
- The view runs in an iframe with `sandbox="allow-scripts"` in its tile, and talks to the tile by `postMessage`, checked by source window.
- Each widget is served from its own address, `http://berth-widget.<id>-widget.localhost`, so that it has its own process, shared by the tiles of that widget only. The tile's page allows `http:` frames in its static policy and narrows its `frame-src` to that address before the frame exists.
- The policy of a view allows its own scripts, styles, fonts and images, and `data:` images; `connect-src`, `frame-src`, `form-action` and `base-uri` are `'none'`. A script in all frames removes WebRTC, which no policy covers.
- A view that misses five pings, one a second, is replaced by an error card. This catches a blocked view, not one that answers while it burns processor or memory.
- The program runs outside any sandbox, with the person's rights, only after their consent.
- Widgets that ship with Berth keep the contract of ADR 0010. League of Legends stays one of them for now.

## Consequences

- wry injects Tauri's `invoke` and its key into every frame, and a view can read that key. The barrier is that WebView2 does not hand a frame's messages to the page's handler, and that the policy blocks the custom protocol. Read in the source, not tested: a sandboxed frame's `null` origin fails Tauri's parsing, and a widget's own address is not local to Tauri's access rules (plain `berth-widget.localhost` would be). It must be tested again when Tauri, wry or WebView2 change.
- A hung view keeps using a processor core until its process is stopped; lot 1 must stop it.
- A view can forge the presses and right clicks its frame relays; lot 1 must check them against the real pointer.
- Evidence: [the trial's report](../recette/2026-12-30-external-widget-frame.md).
