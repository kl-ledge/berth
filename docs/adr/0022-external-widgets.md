# 0022: external widgets

Status: accepted (2026-12-30). Lot 1 (folder, view, settings, gallery, installation) is built, and so are programs and the agreement to run them, on the Rust side; web calls, secrets and accounts are not.

## Context

Widgets that serve one person had to ship to everyone (ADR 0010: "Widgets ship with Berth's source"). The owner wants anybody to make a widget without Berth developing or integrating it. The code of such a widget is not reviewed.

## Decision

- An external widget is a folder in `%APPDATA%\Berth\widgets\<id>\`: `widget.json`, `view.js`, and an optional program. The format is in the [spec](../superpowers/specs/2026-12-30-external-widgets-design.md).
- The view runs in an iframe with `sandbox="allow-scripts"` in its tile, and talks to the tile by `postMessage`, checked by source window.
- Each widget is served from its own address, `http://berth-widget.<id>-widget.localhost`, so that it has its own process, shared by the tiles of that widget only. The tile's page allows `http:` frames in its static policy and narrows its `frame-src` to that address before the frame exists.
- The policy of a view allows its own scripts, styles, fonts and images, and `data:` images; `connect-src`, `frame-src`, `form-action` and `base-uri` are `'none'`. A script in all frames removes WebRTC, which no policy covers.
- A view that misses five pings, one a second, is replaced by an error card. Pings start when its frame first says it is ready, which it does before the view's code runs; it has 30 seconds to say so, since Berth hands over the files on its main thread, busy at logon. This catches a blocked view, not one that answers while it burns processor or memory.
- The program runs outside any sandbox, with the person's rights, only after their consent. A manifest that declares `web` or a `secret` setting is still refused.
- A program runs from a copy of the folder, whose own `widget.json` is compared with the agreement. It is created inside a job that ends it, and all it started, when Berth ends in any way. It does not start when Berth was started as administrator.
- This does not protect from a program that the person allowed: it can do all they can do. What it asks Windows to start later or elsewhere (a scheduled task, WMI) is not in its job. A folder replaced while Berth is closed, or between two looks, is never seen absent: its agreement stays, as long as it declares the same access.
- What Berth and a program say to each other is never logged. The program's error output is, in `%LOCALAPPDATA%\Berth\widget-logs`.
- Widgets that ship with Berth keep the contract of ADR 0010. League of Legends stays one of them for now.

## Decisions made while building (lot 1)

- **One address per widget**, as above: it is what lets a stuck view's process be told apart from Berth's and from other widgets'.
- **A stuck view's process is ended.** Removing the frame leaves it on the processor. WebView2 lists its processes with their frames (`ICoreWebView2Environment13`, runtime 120 or later); only a renderer whose frames all belong to that widget, one of them in the asking tile's page, is ended, after checking that its id has not passed to another process. The tile keeps its frame until the view answers or the process is gone, since the process is found by its frame. Only « Recharger » or a change of the widget's files loads the view again.
- **Gestures are checked against the real mouse.** The tile acts on an announced press only if Windows sees that button down and the pointer over the tile; on a right click only if such a press was accepted less than two seconds earlier; on the pointer entering only if it is over the tile. Leaving is believed.
- **A CI trial on a real Berth** (job `external-frame` in `ci-windows.yml`, `tools/win-test/external-trial.ps1`): a hostile widget attacks a debug build on a GitHub runner, each check with its control. It takes the mouse, replaces the debug settings and kills Berth, so it never runs on somebody's PC. What it cannot show is left to the owner's release: real glass, screens at 125 and 150 %, several screens.

## Consequences

- wry injects Tauri's `invoke` and its key into every frame, and a view can read that key. The barrier is that WebView2 does not hand a frame's messages to the page's handler, and that the policy blocks the custom protocol. Read in the source, not tested: a sandboxed frame's `null` origin fails Tauri's parsing, and a widget's own address is not local to Tauri's access rules (plain `berth-widget.localhost` would be). It must be tested again when Tauri, wry or WebView2 change.
- A hung view uses a processor core for the few seconds before Berth stops it. A view that answers pings while burning processor or memory is not caught.
- A view can still announce a gesture while the person really makes it over the tile; it gains nothing it could not get from that gesture.
- A view can probably still make Windows resolve a domain name (`dns-prefetch`, `preconnect`), which the policy does not cover; not tried. It could pass on only what it knows: its own settings and its widget's data, never a secret.
- The sandbox is held twice, by the iframe's attribute and the policy's `sandbox`: the trial stays green when only the attribute is removed, which a unit test guards.
- Evidence: [the trial's report](../recette/2026-12-30-external-widget-frame.md).

## Amendment 2026-12-31: format 2

- `sizes` also takes sizes in cells, as a list (`["1x1", "1x4"]`) or a range (`{ "min": "1x1", "max": "4x4" }`). They need `"format": 2`; without it the manifest is refused with the number to write, so that the author sees it before the people who install the widget. The three old names need no `format`: a widget written for 0.28 works unchanged.
- An older Berth refuses format 2 with « Ce widget demande une version plus récente de Berth. ». Each later addition to the format raises the number.
- A view also receives `cols`, `rows`, `width` and `height` (its content's place in pixels at 100 %), and the colours `--info`, `--success` and `--warning`. `size` stays, as the largest old name that fits in the tile. They are the size shown, which may be smaller than the one the person chose (ADR 0010).

## Amendment 2026-12-31: a page per widget, and format 3

- Each widget has a page in the settings window: preview, tiles, settings and, for an installed one, version, author and removal.
- **The preview is a document of its own.** The settings page shows several widgets in turn, and a document can only narrow its `frame-src`, never widen it again. So the page frames `index.html?view=preview-host`, one per previewed widget, and that document narrows its own policy to that widget's address before it creates the view's frame, as a tile's does. The settings page itself is narrowed to `'self'`. Allowing `http:` there was refused: any view could then have framed any address.
- **The preview is out of reach.** It is `inert` and forwards no gesture. It runs only while its page is open and the settings window is on screen. Rust says so by `berth://settings-shown`, since WebView2 does not know that the window around it was hidden.
- **Leaving a preview never ends a healthy process**: that would end the widget's tiles too, since all frames of a widget share one. The frame stays, hidden, until its view has answered; only one that does not answer is ended (`external_stop_preview`, granted to the settings window alone). Its tiles then show « Recharger ».
- `external_stop_preview` also accepts a widget in error or uninstalled, whose view may still be stuck. What is ended keeps the check above: a renderer whose frames all belong to that widget.
- **Format 3** brings `note`, and `help`, `when`, `slider`, `step` and `unit` on settings. They are refused under an older number, with the number to write. `bar`, `optionsFrom` and the types `place`, `secret`, `account` and `info` are refused as needing a newer Berth. Unknown fields used to be ignored, so a widget that already held one of these names without effect is now refused; its tiles and values are kept and come back once the file is corrected.
