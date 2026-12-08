# Changelog

Newest first. `pnpm release-version <x.y.z>` adds a section from the Conventional Commit subjects since the last tag; edit it before the release commit if a line needs it.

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
