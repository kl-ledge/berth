# 0022: external widgets

Status: accepted (2026-12-30). Lot 1 (folder, view, settings, gallery, installation) is built, and so are programs, the agreement to run them, secrets and accounts, on the Rust side; web calls are not.

## Context

Widgets that serve one person had to ship to everyone (ADR 0010: "Widgets ship with Berth's source"). The owner wants anybody to make a widget without Berth developing or integrating it. The code of such a widget is not reviewed.

## Decision

- An external widget is a folder in `%APPDATA%\Berth\widgets\<id>\`: `widget.json`, `view.js`, and an optional program. The format is in the [spec](../superpowers/specs/2026-12-30-external-widgets-design.md).
- The view runs in an iframe with `sandbox="allow-scripts"` in its tile, and talks to the tile by `postMessage`, checked by source window.
- Each widget is served from its own address, `http://berth-widget.<id>-widget.localhost`, so that it has its own process, shared by the tiles of that widget only. The tile's page allows `http:` frames in its static policy and narrows its `frame-src` to that address before the frame exists.
- The policy of a view allows its own scripts, styles, fonts and images, and `data:` images; `connect-src`, `frame-src`, `form-action` and `base-uri` are `'none'`. A script in all frames of every window of Berth removes WebRTC, which no policy covers.
- A view that misses five pings, one a second, is replaced by an error card. Pings start when its frame first says it is ready, which it does before the view's code runs; it has 30 seconds to say so, since Berth hands over the files on its main thread, busy at logon. This catches a blocked view, not one that answers while it burns processor or memory.
- The program runs outside any sandbox, with the person's rights, only after their consent. A manifest that declares `web` is still refused.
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
- **The preview is out of reach.** It is `inert` and forwards no gesture. `inert` does not stop a view, in its own process, from calling `focus()`: the frame's policy `focus-without-user-activation 'none'` does on a recent Chromium (measured on 159 and 161, not on 131). On an older WebView2 the settings page takes the focus back at once and lets the view go, and ends its process if it takes it again before it answered; a key typed at that very moment may be lost to it. It runs only while its page is open and the settings window is on screen. Rust says so by `berth://settings-shown`, since WebView2 does not know that the window around it was hidden.
- **Leaving a preview never ends a healthy process**: that would end the widget's tiles too, since all frames of a widget share one. The frame stays, hidden, until its view has answered; only one that does not answer is ended (`external_stop_preview`, granted to the settings window alone). Its tiles then show « Recharger ».
- `external_stop_preview` also accepts a widget in error or uninstalled, whose view may still be stuck. What is ended keeps the check above: a renderer whose frames all belong to that widget.
- **Format 3** brings `note`, and `help`, `when`, `slider`, `step` and `unit` on settings. They are refused under an older number, with the number to write. `bar`, `optionsFrom` and the types `place`, `secret`, `account` and `info` are refused as needing a newer Berth. Unknown fields used to be ignored, so a widget that already held one of these names without effect is now refused; its tiles and values are kept and come back once the file is corrected.

## Amendment 2026-12-31: programs, and format 4

- **Format 4** brings `program`: an `.exe` or a script of the widget's folder. Nothing of the widget runs, its view included, before the person agrees in the settings, where the question names the program. The agreement is to the access shown and to the `version` of `widget.json`: another program, another version, older ones included, or an archive installed over the widget asks again. A widget without a program is asked again only when it asks for something new. An archive that takes the program away asks again too: the new widget would get the place without a question.
- **Waiting for a new agreement is not withdrawing it**: nothing runs and nothing is given to the widget, but its settings, place, keys and accounts stay, and so they do when the person answers « Pas maintenant ». Only « Retirer l’accord » and uninstalling erase them. An agreement kept without a version is asked again once; the question then says that the widget was replaced or changed, which is accepted. Only the last agreement counts, whatever was in the folder meanwhile: going back by hand to the exact version agreed to asks nothing. An installed archive has the settings ask again before its folder takes its place, and is refused when they cannot be written. When the folders cannot be exchanged, the agreement stands again only if the former folder is back in the same version.
- One program per widget, whatever its number of tiles. It gets one JSON object per line on its input and writes one per line on its output. It starts with the first tile and ends some seconds after the last one left.
- **A place asks for an agreement even without a program** (`place:<id>`): a view can leak its settings through the names it has Windows look up, and the place may be the person's home. Until then the view, the preview and the program receive `null`. Afterwards they receive `{ name, lat, lon }`, the weather's place as it is now when the person chose « Comme la météo ». « No place » is a choice of its own, kept even when the default is the weather's: they receive `null` again. The snapshot holds both: `values`, for the settings, and `given`, for the widget.
- **A program may fill its settings page**: the lists of its choices (`optionsFrom`) and lines to read (`info`). They go to the settings window alone, once a second at most, and are forgotten when the program ends. The chosen value is kept, even when the list no longer has it.
- **The copy it runs from** also leaves the author's files free: an `.exe` can be built again while it runs, and the new one then takes its place. Uninstalling deletes the copy (`widget-run`), what the program kept (`widget-data`) and its log (`widget-logs`).
- **A locked session or a sleeping PC ends nothing.** The program stays, and goes on when the PC wakes. Ending it would lose what it holds in memory, for a program that mostly waits.
- **Berth never looks at intervals.** The thread that starts and ends programs sleeps until a tile, a setting, an agreement or a file changes, a program speaks or ends, or a delay it set itself is over.
- **Elevation**: a program is refused only when Berth was started as administrator on purpose (`TokenElevationTypeFull`). Where UAC is off, as on the CI runners, every program has these rights already, and it runs.

### What this does not protect from

- An allowed program: it reads the person's files, reaches the network and changes what they can change. The question says so; the sandbox is around the view only.
- What it asks Windows to run for it, by a scheduled task or WMI's `Win32_Process.Create`: that is not in its job, and outlives Berth and the widget.
- A program changed in its folder without a change of `version`: Berth does not see it, and the agreement stays, whatever the new code does.

The trial (`tools/win-test/trial/program.ps1`) runs the example `disque` and a hostile program on a runner. It covers none of these three.

## Amendment 2026-12-31: keys and accounts

- **A secret is only in Windows' Credential Manager and in memory**, under `Berth/widget/<id>/<setting>`; a debug build has its own, `Berth-dev/widget/`, and never sees those of the installed Berth. A value that an earlier version of the widget kept as a `text` leaves `settings.json` once that setting is a secret. The settings, the snapshot and the views only know whether it is there. The name of an account is the credential's user name; only the settings window receives it.
- The program gets the secrets of its own widget in `start` and `settings`. It may replace the secret of an account, or give it up with `null`, but only while that account is signed in: a late message does not undo a sign-out. Each sign-in has a number, and a secret counts only for the sign-in it was given in: one of a former account never replaces a newer one. What it gives as it ends for an update is kept too.
- **A refusal of Windows is not « nothing »**: what was known stays, the program is not told new `settings`, and Berth asks again 10 s later. A renewed secret that could not be written is written again the same way, while Berth runs, and the program is not told the former one meanwhile. A program that starts meanwhile gets no secret, and nothing it says of its accounts is kept until it is told them.
- **Signing in** takes a minute at most, one at a time per widget. The answer is kept only if the page is still open, the widget still allowed and nothing was erased meanwhile; signing out ends it too.
- **Withdrawing the agreement erases the secrets**, and so do uninstalling the widget and finding its folder gone, at two looks two seconds apart: a person may be putting another copy in its place. All targets under the widget's name are deleted, whatever its `widget.json` says. When Windows refuses, the uninstall and the withdrawal say so. When it refuses the list of what it keeps for a widget of which nothing was known, the settings take it that nothing is kept. The withdrawal also says when the settings could not be written without the agreement: it holds until Berth closes, and they are written again meanwhile. An agreement given anew first deletes what was left, and is not given when Windows refuses. What Windows refused to delete is listed in a file of its own (`widget-secrets-left.json`), before the agreement goes, and tried again at the next start. Nothing is concluded from `settings.json`: it may be new or put back, and a widget without agreement there would lose its keys.
- **The log shows `•••`** for the secrets the program knows and for what was typed, kept in memory until ten seconds after the answer, since the error output may be read after it. The secret that answers a sign-in is hidden as soon as the answer is read; what the program wrote of it before cannot be known. This does not cover a secret that the program transformed (base64, URL, JSON escapes), split over several lines, or shorter than 4 characters. A program's errors are masked the same way; only the answer to an action of the bar's menu is logged, since nothing shows it.
- This does not protect from another program of the same person, which can read the Credential Manager as Berth does.
- WebView2's own autofill is off in every window, so that it does not offer to keep what is typed.

The trial (`tools/win-test/trial/secret.ps1`) types a key, an e-mail, a password and a code with the keyboard in the settings page, and has the program write them on its error output and fail. It looks for each, in UTF-8 and UTF-16, in every file of Berth and WebView2, in the crash dumps and in what changed in the temporary folder: after Berth was killed, after it closed by itself with the secrets kept, and after the uninstall. The program gives the SHA-256 of each text it got, so that what is looked for is what was typed. Its control finds them in files put there. The search reads raw bytes: it does not find a secret that a file holds compressed (WebView2's cache and databases may be), encoded in base64 or encrypted. For a password kept by WebView2, which would be encrypted, it looks for the address of Berth's page in `Login Data`.



## Amendment 2026-12-31: the top bar's hidden window

- **One hidden window runs the views of the bar**, one frame per widget whatever the number of screens. It is made with the first installed widget that the bar needs and removed after the last, once its page says that no frame is left. A widget in the bar without a tile costs a process of its own: 46.7 MiB for one widget and 100.2 MiB for three, measured on Windows on 2026-12-31. WebView2's « Low » memory level saved nothing, so it is not used. In a window never shown, a timer of 1 s fired 721 times in 720 s, 1 048 ms apart at worst: the pings that find a stuck view can be trusted there.
- **Its label is `external-bar`**, not `bar-host` as its view: the capabilities of the bars go to `bar-*`.
- **A line names the view that gave it**, by its `revision` and `attempt`: one of a former view is dropped. One line a second and widget reaches the core; the last of those that come faster waits. The widget's own log names the field at fault, once until a good line comes, and never the line; a widget without a program has a log for that too.
- **A line in the bar is a reason to run the program**, like a tile or the widget's open page. The hidden window alone reads its data (`external_bar_data`, and the event `berth://external-data` for the widgets whose view it runs). When a widget's files change, the data of the former program is forgotten, and what it still says is dropped until the next one starts.
- **The menu of the line asks the program for an action** (`external_bar_action`, from the bar's panel alone), said to come `from: "bar"`. Berth passes on only what the line shown offers, with its payload, in an entry that is not disabled; the limits are those of a tile.
- **Ending a view's process ends it everywhere**: the tiles, the preview and the bar share it, so the bar shows that widget as stopped whichever window asked, if its view had answered there. A view that waits for its window is left to load. The bar's own page names the view that is stuck: its process is always ended, but a view that took its place is not shown as stopped.
- **When the window's page dies**, or the window cannot be made or goes without being asked to, every line goes and the window is made again after 1 s, then 2 s, up to 64 s while it keeps failing. One that held a minute starts from 1 s again. A window is made only once the former one is gone, or after 5 s if it never says so.
