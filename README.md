# Berth

Berth is a personal desktop shell for Windows 11, built with Tauri 2, Rust and React. The goal is a bar at the top, a dock at the bottom and widgets on the desktop, in place of the native taskbar. Lot 1, done, ships the foundation and four desktop widgets:
- clock;
- weather (Open-Meteo);
- music (the Windows media session);
- calendar.

The League of Legends widget (`lol`) shows the player's ranked rank, LP and latest games, read from the League client running on the same PC. It reads the client's local API on 127.0.0.1 only, caches the last profile on disk and shows it, dated, while the client is closed. The ranked queue (solo or flex) is chosen on the « League of Legends » settings page. Lot 1 (profile) is done; the live game view is not started. See [the spec](docs/superpowers/specs/2026-12-12-lol-widget-design.md).

The Mercedes widget (`mercedes`) shows the battery, the charge and the range of a Mercedes-Benz electric car, and starts or stops its preheating on a click (never on its own). It speaks to Mercedes me as the unofficial Mercedes me phone app does, after ReneNulschDE/mbapi2020: a sign-in on the « Mercedes » settings page, then a reading every 5 minutes while a tile or the bar shows it. The password is used for the sign-in only and never kept; the only thing kept of the login is the refresh token, in the Windows Credential Manager. The last reading is cached on disk and shown, dated, while Mercedes does not answer. Mercedes may change or block this unofficial path at any time. See [the spec](docs/superpowers/specs/2026-12-18-mercedes-widget-design.md).

Anybody can also make a widget of their own, without building Berth: a folder with a `widget.json` and a `view.js`, or a `.zip` installed from the settings window. Its view runs sandboxed, with no network but for DNS lookups, which it can probably still cause (not tried). It may also bring a program, which runs outside the sandbox with your rights, only once you allowed it. See [how to write one](docs/external-widgets.md) (in French) and the examples in `examples/widgets/`: `compte-a-rebours`, and `disque`, which has a program.

The widgets are tiles on a grid. A tile can be dragged at any time and snaps to the grid. It can sit on any monitor and takes a whole number of grid cells each way, from those its widget allows; a handle on its corner resizes it. A right-click menu and a settings window manage them. A guard process restores Windows if Berth dies, and Berth can start with Windows.

Lot 2, done, adds the top bar and hides the native taskbar:
- one bar per monitor, reserved as an app bar, sized in percent (75 to 150 %), hidden on a monitor that shows a fullscreen window;
- the Berth menu (settings, Recycle Bin, lock, sleep, restart, shut down, quit), the active application's menu, its windows and its help;
- the notification area: pinned icons in the bar, the rest in a scrolling list, pin and unpin by dragging, clicks forwarded to the application;
- the status group (volume, network, battery), which opens the matching Settings page until lot 4's control center;
- the native taskbar hidden while Berth runs and given back on quit, by the guard, by `--restore` and at the next start.

The UI is in French; code and code docs are in English.

## Legal

Berth isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. League of Legends and Riot Games are trademarks or registered trademarks of Riot Games, Inc.

Berth isn't endorsed by, affiliated with or supported by Mercedes-Benz Group AG. It uses the Mercedes me app's service unofficially, at the user's own risk. Mercedes-Benz and Mercedes me are trademarks of Mercedes-Benz Group AG.

## Repository layout

```
crates/berth-shell     Windows only, no Tauri: monitors, desktop layer, app bars, native taskbar, tray spy, session actions, media session, guard, autostart, glass. All `unsafe` and Win32 live here.
crates/berth-core      state, settings (typed, versioned), widget layout, bar model. No Windows, no Tauri.
apps/berth/src-tauri   the app: wires shell and core to one window per tile and per bar, thin Tauri commands
apps/berth/src         React views: top bar and its menus, tile, tile menu, settings window
packages/widgets       one folder per widget plus the registry
examples/widgets       external widgets, as anyone writes them
docs/                  spec, plan, ADRs, mockups, acceptance runs (recette)
tools/                 check gate, Windows build wrapper, bench, render scripts
.github/workflows/     ci.yml: Linux checks and cargo-deny; ci-windows.yml: the Rust on Windows; build-windows.yml: the installer, on release pull requests; release.yml: signs and publishes it on a tag
```

Agent instructions are in `AGENTS.md`, with a shorter file next to each crate and package. `CLAUDE.md` points there.

## Building on Windows

Rust runs only on Windows. From WSL, `tools/win/berth-win` mirrors the tree to `%USERPROFILE%\Workspace\berth` and runs the command there. The cargo target dir is `%TEMP%\berth-target`. `BERTH_WIN_DEST` (Windows tree, as a `/mnt/c` path) and `BERTH_WIN_TARGET` (target dir, as a Windows path), or an untracked `.berth-win.env` at the worktree root, let a second worktree build beside the first.

```
tools/win/berth-win cargo test --workspace         # any cargo command
tools/win/berth-win tauri build --debug            # debug app
tools/win/berth-win run                            # start the debug app
tools/win/berth-win stop                           # stop the bench app and its guard (only berth.exe under the target dir)
tools/win/berth-win tauri build                    # release + NSIS installer
```

The installer is written to `%TEMP%\berth-target\release\bundle\nsis\Berth_<version>_x64-setup.exe`. It installs per user into `%LOCALAPPDATA%\Berth`.

To release, run `pnpm release-version <x.y.z>`: it sets the version in `Cargo.toml`, `Cargo.lock`, `tauri.conf.json` and both `package.json`, and adds a `CHANGELOG.md` section from the Conventional Commit subjects since the last tag. Review the changelog, commit `chore: release vX.Y.Z`, and once that commit is on `main`, push an annotated tag `vX.Y.Z`. The script prints those commands and runs none of them. `pnpm release-version --check` fails if the versions disagree; CI runs it.

Pushing a tag `vX.Y.Z` that matches `version` in `apps/berth/src-tauri/tauri.conf.json` runs [`.github/workflows/release.yml`](.github/workflows/release.yml) (steps in [`CONTRIBUTING.md`](CONTRIBUTING.md), « Releasing »). It builds nothing: it requires the checks and the installer of the release pull request ([`build-windows.yml`](.github/workflows/build-windows.yml)) to have passed on the same tree, then signs that installer and attaches `Berth_<version>_x64-setup.exe` to that GitHub release. The installer is signed for Berth's updater (`.sig`, with the `TAURI_SIGNING_PRIVATE_KEY` secrets). For a pushed final tag (no `-`), `latest.json` is written and attached too, and the release is marked latest: installed Berths read `releases/latest/download/latest.json` in this repository two minutes after start and every six hours, download a newer version, and the Berth menu then shows « Mise à jour prête » to install it ([ADR 0014](docs/adr/0014-self-update.md)). A pushed pre-release tag (with `-`) publishes a pre-release without `latest.json`, which installed Berths never see. v0.2.0 had no updater: install v0.3.0 once by hand, later versions arrive by themselves. A debug build never checks. A manual run of the workflow signs the same installer and uploads it as an artifact, and publishes nothing, even on a tag. The installer is not code-signed. The workflow uses only `GITHUB_TOKEN`, with `contents: write` on the publishing job. It does not run on pull requests.

At runtime:
- settings are in `%APPDATA%\Berth\settings.json`;
- the log and the guard marker are in `%LOCALAPPDATA%\Berth\run\`.

A debug build has its own identity, decided at compile time, so a bench runs beside an installed Berth and touches nothing of it:
- identifier `dev.berth.app.dev` (single-instance lock, WebView2 data in `%LOCALAPPDATA%\dev.berth.app.dev`) in place of `dev.berth.app`;
- folders `%APPDATA%\Berth-dev` and `%LOCALAPPDATA%\Berth-dev\run\`, and the Run value `Berth-dev`, in place of `Berth`.

## Testing

- `tools/check.sh` is the gate before every commit. It runs:
  - `cargo fmt --check`, `clippy -D warnings` and `cargo test`, on Windows through berth-win;
  - `tsc --noEmit`, ESLint and Vitest, in WSL.
- Docs build without warnings:
  - `tools/win/berth-win cargo doc --workspace --no-deps`;
  - `pnpm exec typedoc`, which writes to `target/typedoc` and treats warnings as errors.
- Renders of the views with a mocked Tauri bridge, after `pnpm build`: `node tools/render/shot.cjs`, `node tools/render/settings.cjs <outDir> [dark|light]` and `node tools/render/bar.cjs <outDir> [dark|light]`.
- Windows behaviour is checked on the owner's machine with `tools/win-test/bt` (windows, foreground, captures, clicks, keys, drags). Two rules apply:
  - always check `bt fg` before sending keys;
  - a bench build runs beside an installed Berth (its own identity, see above); `berth-win stop` leaves the installed one running, and `bt wins berth` lists both, told apart by pid.
- After a bench run, stop the debug app with `berth-win stop`, then run the debug `berth.exe --restore` to give the native taskbar back.

## Documents

- Spec: [`docs/superpowers/specs/2026-12-06-berth-shell-design.md`](docs/superpowers/specs/2026-12-06-berth-shell-design.md)
- Lot 1 plan: [`docs/superpowers/plans/2026-12-06-berth-lot-1-core-widgets.md`](docs/superpowers/plans/2026-12-06-berth-lot-1-core-widgets.md)
- Lot 2 plan: [`docs/superpowers/plans/2026-12-06-berth-lot-2-top-bar-tray.md`](docs/superpowers/plans/2026-12-06-berth-lot-2-top-bar-tray.md)
- Lot 3 plan: [`docs/superpowers/plans/2026-12-07-berth-lot-3-dock.md`](docs/superpowers/plans/2026-12-07-berth-lot-3-dock.md)
- Lot 4 plan: [`docs/superpowers/plans/2026-12-07-berth-lot-4-control-center.md`](docs/superpowers/plans/2026-12-07-berth-lot-4-control-center.md)
- Lot 5 plan: [`docs/superpowers/plans/2026-12-07-berth-lot-5-search.md`](docs/superpowers/plans/2026-12-07-berth-lot-5-search.md)
- ADRs, in `docs/adr/`:
  - 0001: state in Rust, one window per widget;
  - 0002: desktop layer as a bottom window;
  - 0003: guard process;
  - 0004: translucent surfaces;
  - 0005: top bar as app bars, native taskbar hidden (its status group section is superseded by 0008);
  - 0006: tray spy window;
  - 0007: the dock window;
  - 0008: the control center;
  - 0009: search sources and the Alt+Space hotkey.
- Acceptance runs: [`docs/recette/lot-1.md`](docs/recette/lot-1.md), [`docs/recette/lot-2.md`](docs/recette/lot-2.md)
- Mockups: `docs/mockups/`
