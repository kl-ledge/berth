# 0014 — Berth updates itself from a public release feed

Status: written (issue #46).

## Context

Berth is installed per user by an NSIS installer that `release.yml` builds and attaches to a release of the private `kl-ledge/berth`. To get a new version, the owner downloaded and ran each installer by hand. An installed Berth cannot read a private repository's releases without a token, and a token must not ship inside the app.

Berth also replaces the native taskbar (ADR 0007, `taskbar.rs`). Quitting it must give the taskbar back: « Quitter Berth » announces the exit, then `RunEvent::Exit` destroys the bars (`ABM_REMOVE`) and the tray host, gives the native taskbar back and clears the guard's marker (`taskbar::stop`, `lifecycle::clean_exit`).

## Decision

- **`tauri-plugin-updater`, driven from Rust only.** Registered in `main.rs`. No capability: the views never call it. The config in `tauri.conf.json` holds the minisign public key, the single endpoint `https://github.com/kl-ledge/berth-releases/releases/latest/download/latest.json` and `windows.installMode: "passive"`. Licence Apache-2.0 OR MIT, like its new dependencies (`minisign-verify`, `zip`, `tar`), all in `deny.toml`'s allow-list.
- **A public feed, `kl-ledge/berth-releases`.** It holds only release assets: the installer, its `.sig` and `latest.json`. GitHub's `releases/latest/download/<file>` follows the latest release, so the endpoint never changes. The private repository keeps its own release, with the same three files.
- **Check, download, then propose.** A release build checks two minutes after start (the network is often not up at logon), then every six hours; after a failure it retries after five minutes, then thirty, then six hours (`berth_core::update::next_check_delay`). A newer version is downloaded and its signature verified at once, in the background, and kept in memory (`update.rs`, `Pending`). The core then carries `update: {state: "ready", version}` in the snapshot. Nothing installs by itself: the Berth menu shows « Mise à jour prête » with the version, and choosing it sends `install_update`. While an update is ready or on its way, the loop stops asking. A debug build never checks: it would replace itself with the release.
- **Installing stops Berth as quitting does.** The plugin runs the installer, then ends the process with `std::process::exit(0)`, so `RunEvent::Exit` never runs. Its `on_before_exit` hook does that work instead, on the main thread where `install` runs: `lifecycle::announce_exit`, then `taskbar::stop`. The NSIS installer runs passive (`/P /UPDATE /R`): a progress bar, no question, and it starts the new Berth when done. If the installer cannot be started after the hook ran, Berth has already given the taskbar back, so it restarts itself (`AppHandle::restart`). If it fails before the hook, Berth keeps running and the state becomes `failed`.
- **No process plugin.** `tauri-plugin-process` gives the webview `relaunch` and `exit`. Here the restart comes from the NSIS installer (`/R`), and the single fallback restart is Rust's `AppHandle::restart`, already in `tauri`.
- **Signing only in the release workflow.** `createUpdaterArtifacts` is in `tauri.release.conf.json`, merged by `release.yml` (`tauri build --config src-tauri/tauri.release.conf.json`), not in `tauri.conf.json`: with it there, every local `tauri build` would need the private key. `release.yml` signs with the `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` secrets. `tools/release/latest-json.mjs` writes `latest.json` (`version`, `notes`, `pub_date`, `platforms.windows-x86_64.{signature, url}`), with the URL of the installer on `berth-releases` under the same tag. A final release (a tag without `-`) is then published there with the `BERTH_RELEASES_TOKEN` secret, meant to be a fine-grained token with `contents: write` on `berth-releases` alone. A pre-release is not published there: `releases/latest` never points at one.

## Consequences

- The private key never leaves the repository's secrets. Lose it, and installed Berths can no longer be updated: every one would need a manual install of a build signed with a new key.
- Version 0.2.0 and older have no updater. The first version with it is installed by hand once; every later one arrives by itself.
- The installer is still not code-signed; the minisign signature only proves to the updater that the file comes from this workflow.
- Berth makes one HTTPS request to GitHub every six hours, besides Open-Meteo. The webview still has no network.
- The guard (the same `berth.exe`, `--guard`) ends as soon as Berth does. It finds the marker already cleared by the clean stop and restores nothing. Whether the installer has to wait for it is to be seen on the bench.
- To measure on the bench, once a release with the updater is published: the menu item appears after the download, the bars go and the native taskbar comes back before the progress bar, the new version starts with its bars, and nothing is left of the old one's marker.
