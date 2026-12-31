# berth-core

Repo-wide rules are in the root `AGENTS.md`. This crate is the state, the settings file, and the widget layout. It does not do I/O except `settings::store` (the caller passes the path), and it does not fetch weather: it builds Open-Meteo URLs and parses bodies the app hands it.

No `unsafe`. No `windows` crate. No Tauri. If a change needs either, it belongs in `berth-shell` or `apps/berth/src-tauri`.

## Commands

From the repo root, on any OS (verified on Linux, rustc 1.100.1):

```sh
cargo fmt -p berth-core -- --check
cargo clippy -p berth-core --all-targets -- -D warnings
cargo test -p berth-core
cargo doc -p berth-core --no-deps
```

`cargo test -p berth-core` is 348 unit tests plus `tests/snapshot_fixture.rs` and `tests/sky_labels_fixture.rs`. The snapshot fixture is the JSON contract with the views. Rewrite it only with `BERTH_BLESS=1` and review the diff. The TypeScript tests read the same file.

## What lives here

- `core`: intents and the snapshot. A refusal is `noRoom`, `locked`, `unknownInstance`, `emptyProgram`, or `filesSlot` (camelCase on the wire). Lock refuses move, resize, and remove; add still succeeds.
- `layout`: grid, collision, monitor loss. Module 142×150, gutter 14. Pixels in this module are physical; rounding is `f64::round`. Do not reimplement placement in a widget or a view.
- `settings`: schema version `SETTINGS_VERSION` (24, in `lib.rs`). `migrate` brings every older version up to it. Bump the constant and add an arm; do not rewrite a file whose version is newer (`LoadOutcome::Newer`). Clamp on load. `save` is atomic (temp file, then rename).
- `snapshot`: the document the views render. A new field is camelCase in JSON and must be mirrored in `packages/widgets/src/snapshot.ts`.
- `weather`: URL builders, parsers, WMO mapping, French `sky_label`. No HTTP.
- `aircraft`: adsb.lol and adsbdb.com URL builders and parsers, distance and bearing, French city names, the settings page's `AircraftSettings` (in `Settings.aircraft`, the key kept out of the snapshot), and the pace within the daily quota (`schedule`). No HTTP.
- `lol`: the League of Legends widget's pure half: parsers for the local League client's answers (`client`), the `lockfile` parser, the profile view built from them (`profile`), image ids and their client paths (`images`), and the on-disk cache of the view (`cache`). No HTTP, no file access beyond `cache`.
- `mercedes`: the Mercedes widget's pure half: the Mercedes me app's websocket protocol (`wire`, `push` for the status and command pushes, `client` for the replies and the preheat commands), the sign-in's answers (`login`), the account's cars and their masking (`account`), the tile's view (`view`), the reading pace (`schedule`) and the settings kept (`settings`: e-mail, cars, chosen car, session, device id; no token). No HTTP, no websocket, no Credential Manager: those are `mercedes_http.rs`, `mercedes_socket.rs` and `berth-shell::credentials`.
- `external`: widgets people install (ADR 0022): `widget.json` parsing with the French line shown for each refusal (`parse_manifest`, `parse_packed` for an archive), setting specs and their accepted values (`accept`, `effective`), plain file names (`is_plain_name`, `plain_names`), which renderer processes hold one widget only (`frames`), whether an announced gesture may be acted on (`gesture`), and `BUILT_IN_KINDS`, which no external id may take (a test in the app keeps it equal to the manifests under `packages/widgets/src`). No disk; `tests/examples_widgets.rs` alone reads `examples/widgets/`.
- `media`: the now-playing value stored in the snapshot. The Windows session lives in `berth-shell`.
- `update`: Berth's own update as the snapshot shows it (`UpdateView`: idle, checking, downloading, ready, failed) when to check the release feed again (`next_check_delay`) and how long one request may take (`REQUEST_TIMEOUT`). The HTTP is `tauri-plugin-updater` in the app (ADR 0014).
- `bar::restart`: which icons an Explorer restart keeps (`Sweep`), which owner windows are gone (`stale`), when a window handle was recycled (`reuses_entry`), and which early re-add is held out (`early_re_adds`, `EARLY_WINDOW_MS`). No `unsafe`, no `windows` crate. The shell measures and logs.

Tests sit in the module they exercise (`#[cfg(test)] mod tests`), except the snapshot fixture.
