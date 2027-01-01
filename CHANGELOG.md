# Changelog

Newest first. `pnpm release-version <x.y.z>` adds a section from the Conventional Commit subjects since the last tag; edit it before the release commit if a line needs it.

## 0.30.0 - 2027-01-01

### Other

- Berth takes about half the memory it did: the bar, the dock, the tiles, the menus and the panels share one renderer. About 410 MB instead of 789 a minute after the start, with eight tiles on two screens and no imported widget (#188)
- Berth brings its windows back by itself when their renderer ends or freezes (#188)

## 0.29.0 - 2026-12-31

### Features

- resize a tile by its corner: it grows cell by cell, within the sizes its widget allows (#184)
- each widget has its page in the settings, with a preview, its tiles and its settings; the new gallery shows a widget before it is added (#186)
- set the transparency of the bar, the widgets, the dock, the menus and the windows, together or one by one; the bar, the widgets and the dock can lose their background (#186)
- an imported widget can run a program, once you allow it; each new version asks again, and its keys and accounts stay in Windows' Credential Manager (#186)
- an imported widget can show a line in the top bar, with or without a tile, and have its own actions in its menu (#186)

### Fixes

- the settings and what's new windows open with their content, instead of an empty window first (#185)

### Other

- the settings file moves to version 25: an older Berth does not read it
- update js-yaml past GHSA-2xrw-5p2q-h55j (#183)

## 0.28.0 - 2026-12-30

### Features

- install widgets made by others, from a `.zip` in the settings or a folder: they join the gallery, with their sizes and settings, and run isolated from Berth and the PC (#178)
- make a widget with two text files, `widget.json` and `view.js`, without compiling anything; its tile reloads on every save. See [docs/external-widgets.md](https://github.com/kl-ledge/berth/blob/main/docs/external-widgets.md) (#178)

### Other

- the settings file moves to version 22: an older Berth does not read it

## 0.27.0 - 2026-12-30

### Features

- a window is shown at its real size and place while the pointer is on its dock preview; a click brings it in front (#179)
- the dock's previews open from one window, instead of two (#179)

### Other

- how to release, in AGENTS.md
- build the release installer in its pull request and test each tree once (#176)

## 0.26.0 - 2026-12-29

### Features

- the top bar reads « Démarrer », with Windows' logo, while the Start menu or Windows' search is open, instead of « Microsoft® Windows® Operating System » (#173)
- the music widget shows the Netflix icon, in every size and in the bar, when Netflix plays in a browser (#173)

### Other

- what's new for v0.26.0 (#174)

## 0.25.0 - 2026-12-28

### Features

- « Sans fond »: the top bar, the widgets and the dock can each be drawn straight on the wallpaper, with no card and no blur; three switches in Réglages › Apparence, off by default (#168)

### Other

- what's new for v0.25.0 (#169)

## 0.24.1 - 2026-12-27

### Fixes

- keep the Mercedes reading up to date on a PC left on: Berth no longer connects from midnight to 06:05, nor for 6 hours after Mercedes refuses it for connecting too often (#166)

## 0.24.0 - 2026-12-24

### Features

- Hold as a file manager: the dock's Files slot opens it, and the search shows a file in its folder there; needs Hold 0.7.0 or later (#163)

### Other

- what's new for v0.24.0 (#164)

## 0.23.1 - 2026-12-24

### Fixes

- remove the ring around the dock's attention badge (#161)

## 0.23.0 - 2026-12-23

### Features

- show the OpenRig Missions board in a widget (#158)

### Other

- what's new for v0.23.0 (#159)

## 0.22.2 - 2026-12-23

### Fixes

- after a wake, the dock on a second screen comes back at its screen's scale instead of staying small until Berth restarts (#157)

## 0.22.1 - 2026-12-23

### Fixes

- after a wake, no more empty panel beside the dock on a second screen, and every dock icon takes clicks again (#155)

## 0.22.0 - 2026-12-22

### Features

- resize, maximize and place the settings window like any window (#149)

### Other

- what's new for v0.22.0 (#153)

## 0.21.0 - 2026-12-22

### Features

- an option for the docks of secondary screens to show only the pinned apps and the apps open on their screen (#146)

### Other

- what's new for v0.21.0 (#147)
- take the release notes from the version's CHANGELOG.md section (#145)
- bump vitest to 5.1.2 (#144)
- bump the npm dev group and settle the view tests before they act (#143)
- bump vite to 8.4.4 and @vitejs/plugin-react to 6.3.1 (#141)
- bump the cargo group across 1 directory with 5 updates (#120)
- record the dock-attention bench run (#140)

## 0.20.0 - 2026-12-20

### Features

- show apps asking for attention and the pending UAC prompt in the dock (#137)

### Other

- what's new for v0.20.0 (#138)

## 0.19.1 - 2026-12-19

### Fixes

- keep the size pill above its tile (#135)

## 0.19.0 - 2026-12-19

### Features

- add the ledge widget (#131)

### Fixes

- let the shipped-notes test follow the one-video rule (#134)

### Other

- what's new for v0.19.0 (#132)

## 0.18.0 - 2026-12-19

### Features

- a « Quoi de neuf » window after an update, reopened from Settings › About (#129)

## 0.17.3 - 2026-12-19

### Fixes

- date the Mercedes reading by the car's last update, as the app does (#127)

## 0.17.2 - 2026-12-19

### Fixes

- read the Mercedes car under its VIN, and wait for the first reading (#125)

## 0.17.1 - 2026-12-19

### Fixes

- read the Mercedes car through the proxy the sign-in uses (#123)

## 0.17.0 - 2026-12-18

### Features

- show the Mercedes battery and charge, and preheat on a click (#119)

### Fixes

- shrink the battery icon in the control center footer (#117)

### Other

- what's new for v0.17.0 (#121)
- ship a what's new video with every feature release (#118)

## 0.16.0 - 2026-12-17

### Features

- battery footer and a status bubble on hover (#115)

### Fixes

- collect the tray icons again once the taskbar is quiet after start (#114)

## 0.15.0 - 2026-12-17

### Features

- show the battery in the control center (#110)

### Fixes

- list the settings window in the dock (#112)
- name WSLg windows after their app, not Remote Desktop (#111)

## 0.14.0 - 2026-12-17

### Features

- animate berth and rework its menus and settings (#107)

### Fixes

- repair widget removal, the bar editor, settings widgets and ctrl zones (#109)

## 0.13.0 - 2026-12-16

### Features

- customize berth's look and behaviour (#105)

### Fixes

- let AltGr type through: the placement shortcuts are Ctrl + left Alt only (#67, #105)
- keep « Grande » inside the tile's right-click menu (#105)

## 0.12.0 - 2026-12-16

### Features

- introduce Berth on the About page (#103)
- set the brightness of a laptop's built-in panel (#102)
- show a plugged-in charger on the bar's battery (#101)

## 0.11.1 - 2026-12-16

### Fixes

- stop the bar from showing Windows Explorer over another app, as after a switch of virtual desktop (#99)

## 0.11.0 - 2026-12-16

### Features

- preview an app's windows from the dock (#97)
- look for an update from the About page (#96)

## 0.10.0 - 2026-12-16

### Features

- open a clock panel from the bar's date and time (#92)

### Fixes

- let a maximized window be dragged by its title bar (#93)
- fit the dock's glass to a dock of one or two icons (#91)

## 0.9.0 - 2026-12-14

### Features

- let the user choose the file manager of the dock and the search (#84)

## 0.8.0 - 2026-12-14

### Features

- let the dock show on every screen (#82)

## 0.7.0 - 2026-12-13

### Features

- add live queue, in-game, and post-game views to the League widget (#80)

## 0.6.0 - 2026-12-12

### Features

- add the League of Legends widget (#78)
- let widget send resolve with the source's answer (#77)

## 0.5.0 - 2026-12-11

### Features

- System widget, GPU load: reads Windows GPU engine utilization every 2 s (matching Task Manager's busiest engine) with a 2-minute history. Shown as a GPU row on the small tile, a second sparkline alongside CPU on the wide tile, and a GPU readout in the top bar that turns amber from 90 % (#75).

## 0.4.1 - 2026-12-11

### Fixes

- Top bar, music: with nothing playing the widget leaves the bar, separator included, instead of « Rien en lecture ». It no longer has a play/pause button; it shows the cover before « Titre · Artiste », which may now take up to 400 px instead of 240 (#73).

## 0.4.0 - 2026-12-11

### Features

- Win+arrows change screen: Win+← gives the left half, Win+→ the right half, Win+↑ fills, Win+↓ centres. A window already in that place goes to the screen beyond that edge (→ from the right half lands in the left half of the screen on the right, ↑ from a filled or maximized window fills the screen above, ↓ from the centre centres on the screen below); without a screen that way it stays (#70, ADR 0011).
- Widgets in the top bar: Music, Aircraft, System and Network have a one-line view that sits in the middle of the bar, side by side. Réglages › Barre du haut switches each on or off and sets their order with « ← » and « → ». They are independent of the desktop tiles; settings schema 7 (`barWidgets`) (#71).

### Known issues

- While Berth runs, Win+↑ no longer maximizes and Win+↓ no longer minimizes: the keyboard hook now takes them (#70). Win+Shift, Ctrl or Alt + arrows stay Windows'.
- On a narrow bar with many notification icons, the bar widgets shrink: titles are cut first, then the last widgets are clipped (#71).

## 0.3.2 - 2026-12-09

### Fixes

- Light theme: the Translucent tiles take the bar's 80 % tint, so their text reads on the accent blur. Contrast measured at the bench: 2.82–2.94:1 before, 3.51–3.56:1 after on the weather tile (row 5 measured again); this was 0.3.1's known issue (#58, #64, ADR 0004).
- AltGr no longer places a window: Windows reports AltGr as Ctrl plus right Alt, so on Belgian AZERTY AltGr+D, F, G, R, Y, U, I, J and K placed the window like the Ctrl Alt shortcuts. A press with right Alt down is now ignored; Ctrl with the left Alt places as before (#8, #65, #68, ADR 0011).

### Other

- Bench: a debug build started with `BERTH_BENCH_INJECTED_AS_PHYSICAL=1` reads injected keys as physical ones for Win+← and →, so the Windows bench can play them; a release build never has the mode (#62). The bench-mode recette of Win+arrows, Ctrl Alt Y and AltGr is recorded in `docs/recette/` (#66).
- The tree is formatted with Prettier (#60), and the reformat commit is skipped in `git blame` (#63). TypeScript checks with `exactOptionalPropertyTypes` (#61).

### Known issues

- The AltGr character of a key that is a placement shortcut is still not typed while Berth runs: `RegisterHotKey` takes the keystroke, and only the placement is cancelled. Belgian AZERTY has none; layouts such as Hungarian, Czech, Croatian or US-International do (#67).

## 0.3.1 - 2026-12-08

### Fixes

- Translucent: the top bar no longer blinks at rest over an animated wallpaper. The bar and the tiles now wear the dock's accent blur under Translucent; Liquid keeps the acrylic (#51, ADR 0004).
- Opaque: the windows of two neighbouring tiles no longer overlap, and their shadow is shorter, inside each tile's half of the gutter (#56).
- Light theme: the Translucent bar has an 80 % tint so the date reads (#57).

### Other

- Personal data out of the tree: `tools/win/berth-win` and `tools/win-test/bt` read `%USERPROFILE%` and `%TEMP%` from Windows instead of a hard-coded account, the docs write `%USERPROFILE%`, `%LOCALAPPDATA%` and `%TEMP%`, and tests, render scripts and mockups use neutral example places (#52, #55).
- Hardened release: the job that signs the installer has a read-only token, and a separate job with no secret publishes it; every action is pinned by commit, checkouts keep no credentials, the installer's name is checked, and the URL in `latest.json` is requested after publishing (#53, ADR 0014).
- `.gitignore` ignores images only under `docs/` and `tools/render/`, where captures land, so a real image asset elsewhere is no longer ignored silently (#54).

### Known issues

- The contrast of light Translucent tiles on the accent blur is still to be measured (#58).

## 0.3.0 - 2026-12-08

Install this version once by hand: v0.2.0 has no updater. Later versions arrive by themselves.

### Features

- Avions widget: the aircraft within a radius of the house, nearest first, with their route and airline (adsb.lol, adsbdb.com); a radar in the large size. The house's position sent out is rounded to 0.01°, and nothing is sent while no Avions tile is placed.
- Settings per widget: pages under « Configuration » in the settings window, « Météo » for the city and « Avions » for the house's coordinates (or the weather's place), the radius and an optional adsb.lol key.
- Berth updates itself: it checks this repository's latest release two minutes after start and every six hours, downloads and verifies a newer version in the background, and the Berth menu then offers « Mise à jour prête ». Installing stops Berth as « Quitter Berth » does, gives the native taskbar back, runs the installer and starts the new version (#46, ADR 0014).

### Other

- Berth is open source under the MIT licence, and `kl-ledge/berth` is public, with a new history without screenshots. Bench results are recorded as text; captures stay local.
- Releases are published in this repository: a final release carries the installer, its updater signature and `latest.json`; a pre-release carries no `latest.json`.

## 0.2.0 - 2026-12-08

### Features

- The dock slides down as it hides behind a maximised window and up as it comes back, with its glass plate; no slide when Windows' animations are off (#29, ADR 0012).
- The dock's glass is the untinted blur by default, the owner's choice after the bench of five variants (#10). DWM's acrylic stays the fallback.
- The top bar's status icons follow the state: the speaker by volume level, Wi-Fi by signal; every pictogram and tray icon is drawn on whole device pixels, sharp at 125 % and 150 % (#30).

### Fixes

- Ctrl drop zones and edges keep working after a drag crosses to a screen of another scale (#27).
- The last two thirds moved from Ctrl Alt T to Ctrl Alt Y; every shortcut Windows refuses is now logged once (#26).
- The dock no longer shows a frame 27 px aside when an app joins or leaves (#36).
- The selected search row shows under glass on a light ground (#34).
- Tray: icons whose owner window is gone are dropped, recycled window handles are told apart, and a restart of Explorer no longer aborts the tray (#12, partly; the « Bureau à distance » case is set aside).

### Other

- Windows CI on pull requests that touch Rust, `pnpm audit`, cargo-deny, Dependabot, pre-commit hooks and commitlint, the version process (#2).
- Bench records in `docs/recette/` for #7 to #11, #29, #30 and the common bench of main.

## 0.1.0 - 2026-12-08

First tagged release, published as the GitHub release `v0.1.0` with the per-user NSIS installer. It holds everything up to that tag (125 commits), following the plans in `docs/superpowers/plans/`:

- Lot 1: the core and the desktop widgets (clock, weather, music, calendar).
- Lot 2: the top bar, the notification area and the native taskbar.
- Lot 3: the dock.
- Lot 4: the control center.
- Lot 5: search.
- Lots 6 and 6 bis: window placement (halves, quarters, thirds, keyboard shortcuts, dragging to an edge, drop zones).
- The widget contract, with the System and Network widgets and `pnpm new-widget`.
- The Windows release workflow.

The commits themselves are in git.
