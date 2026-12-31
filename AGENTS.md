# Berth

Personal Windows 11 shell (Tauri 2, Rust, React). Lot 1, which is what this tree implements, is a grid of desktop widgets (clock, weather, music, calendar), a right-click menu, and a settings window. A top bar, a dock, and a control center are specified and mocked up; they are not in the app yet.

One Rust process owns the state. Views render a typed snapshot and send intents back. Code, identifiers, and doc comments are English. Strings a person sees are French.

Read [`docs/superpowers/specs/2026-12-06-berth-shell-design.md`](docs/superpowers/specs/2026-12-06-berth-shell-design.md) and the relevant file in `docs/mockups/` before a feature. ADRs in `docs/adr/` record decisions already taken. Nested `AGENTS.md` files add rules for that directory only.

## Repo map

```
crates/berth-core/     state, settings, layout, weather, aircraft and League client parsing. No Windows, no Tauri.
crates/berth-shell/    Win32 behind a safe API. Empty on other platforms. All `unsafe` lives here.
apps/berth/src-tauri/  the app crate `berth`: windows, thin Tauri commands, the HTTP clients (weather, aircraft, self-update, and the League client on 127.0.0.1).
  src/sources/         one Rust data source per widget kind (trait `Source`, registered in `mod.rs`).
apps/berth/src/        React views: tile, menu, pill, gallery, settings.
packages/widgets/      one folder per widget plus the registry. No Tauri imports.
examples/widgets/      external widgets (`widget.json` + `view.js`, and a program for `disque`, ADR 0022), documented in docs/external-widgets.md; berth-core tests check each manifest, and those written in the guide.
docs/                  spec, lot plan, ADRs, mockups (whats-new/<x.y.z>/: the release videos' source), acceptance notes (recette/).
tools/new-widget/      `pnpm new-widget <id> [--source]`: widget skeleton and its tests (`node --test`).
tools/version/         `pnpm release-version <x.y.z>` / `--check`: the version in every spot, and a CHANGELOG.md section.
tools/release/         the release's tools (ADR 0014): `latest-json.mjs` (update manifest), `release-notes.mjs`, `verify-signature.mjs`; `pr-proof.mjs`, `main-tested.mjs` and `wait-for-ci.sh` (a tree its pull request tested is not tested again); `merge-release.mjs` (`pnpm release-merge`).
tools/check.sh         full pre-commit gate. Needs the owner's Windows via tools/win/berth-win.
lefthook.yml           git hooks (Linux-only checks), run by .githooks/ once a clone opts in.
tools/win/berth-win    one-way sync to the Windows tree, then cargo / pnpm / tauri / run / stop.
tools/win-test/bt      drives the owner's mouse and keyboard from WSL. Not for unattended runs.
tools/win-test/external-trial.ps1  attacks a debug Berth from a hostile widget and a hostile program, and looks for the secrets of a widget (with `hostile/`, `hostile-program/`, `secret-program/`, `calm/`, `trial/`), for the CI job `external-frame` only: never run it on a developer's own PC.
tools/render/          PNG renders of a built view, and the « Quoi de neuf » video (whats-new.cjs), with Playwright (a dev dependency).
.github/workflows/     ci.yml: Linux checks on pull requests and pushes to main. ci-windows.yml: berth, berth-shell and the JavaScript tests on Windows, and the job `external-frame`, when Rust or the trial changes. Both skip a push to main whose tree the pull request already tested. build-windows.yml: the unsigned NSIS installer, on release pull requests (`chore/release-v*`). release.yml: on a tag, signs that installer and publishes it with its update manifest in this repository's releases (ADR 0014); it builds and tests nothing.
```

Workspace: Cargo resolver 2, edition 2021, version from `pnpm release-version --check`, `license = "UNLICENSED"`, `publish = false`. pnpm workspace: `apps/*`, `packages/*`. Toolchain file: `rust-toolchain.toml` (`stable`). Linux CI is `.github/workflows/ci.yml` (pull requests and pushes to `main`). Windows CI is `.github/workflows/ci-windows.yml` (the same, only when Rust, Cargo or release files change). The installer is built by `.github/workflows/build-windows.yml` on release pull requests, then signed and published by `.github/workflows/release.yml` (tag or manual run). Shared setup steps are in `.github/actions/setup`. Formatters: stock rustfmt for Rust, Prettier (`.prettierrc`, `.prettierignore`) for the rest. Git hooks are defined in `lefthook.yml` and run by the committed scripts in `.githooks/`, which call the worktree's own `node_modules/.bin/lefthook`. A clone opts in once with `git config core.hooksPath .githooks`; the relative path resolves in each worktree, and a worktree with `.githooks/` but no `node_modules` blocks the commit until `pnpm install` runs there. Never run `lefthook install`: `.git/hooks` is shared by every worktree and would point all of them at one worktree's lefthook. `pre-commit` runs `cargo fmt --all -- --check` when a `.rs` file is staged and `cargo` is on `PATH` (it is skipped otherwise, as in WSL), ESLint on the staged `*.ts`/`*.tsx`/`*.js`/`*.mjs`/`*.cjs` files, `prettier --check` on the staged `*.ts`/`*.tsx`/`*.js`/`*.mjs`/`*.cjs`/`*.json`/`*.css`/`*.html`/`*.yml`/`*.yaml` files, and `pnpm -r exec tsc --noEmit` when a `*.ts`/`*.tsx` file is staged; `commit-msg` runs commitlint (`commitlint.config.js`). Nothing in the hooks needs Windows; `tools/check.sh` is still the full pre-commit gate. `LEFTHOOK=0` skips the hooks for one command. Dependabot (`.github/dependabot.yml`) proposes weekly updates with `chore: …` subjects (prefix `chore`, no scope); `deny.toml` is checked by the `deny` job of `ci.yml`.

The version lives in seven places that must agree: `[workspace.package]` in `Cargo.toml`, the `berth`, `berth-core` and `berth-shell` entries of `Cargo.lock`, `apps/berth/src-tauri/tauri.conf.json`, `apps/berth/package.json` and `packages/widgets/package.json`. Change it only with `pnpm release-version <x.y.z>`, never by hand. A literal `0.1.0` in tests and fixtures is not the release version: the Rust tests that pass it to `Core::new`, the `appVersion` of `crates/berth-core/tests/fixtures/snapshot.json`, and `apps/berth/src/views/settings/pages/About.test.tsx`. Leave them. `CHANGELOG.md` is newest first.

A final release with at least one `feat:` commit since the previous final `v*` tag ships a « Quoi de neuf » entry, in the release pull request itself (`chore: release vX.Y.Z`): French notes `apps/berth/public/whats-new/<x.y.z>.json` and a 15–45 s motion-design video `apps/berth/public/whats-new/<x.y.z>.webm` (VP8, 1280×720, 30 fps, no audio, 3 MB at most, French on-screen text, real UI with fictional data), its source under `docs/mockups/whats-new/<x.y.z>/`. Fix-only releases and `-rc` pre-releases need none. Only the newest video stays in `public/`. Steps and details: `CONTRIBUTING.md`, « Releasing ». The window that shows it once at the first start after an update is the `whats-new` window (`apps/berth/src-tauri/src/whats_new.rs`, `windows/whats_new.rs`, view `apps/berth/src/views/whatsNew/`, its own capability `capabilities/whats-new.json`), specified in `docs/superpowers/specs/2026-12-18-whats-new-design.md`; `apps/berth/src/views/whatsNew/publicNotes.test.ts` checks the shipped notes.

## Setup

From the repo root:

```sh
pnpm install --frozen-lockfile
```

Verified with Node v22.23.5 and pnpm 10.33.4. `package.json` pins `packageManager` to `pnpm@10.33.4` and `engines.node` to `>=22`. `.nvmrc` is `22`. Lockfile is v9. Rust comes from `rust-toolchain.toml` (`stable`); verified `rustc 1.100.1`.

Rust for `berth` and the real `berth-shell` tests runs on the owner's Windows, not on a bare Linux checkout. `tools/win/berth-win` mirrors the tree to `BERTH_WIN_DEST` (default `%USERPROFILE%\Workspace\berth`, read from Windows through `cmd.exe` and `wslpath`) and runs the command with `CARGO_TARGET_DIR` at `BERTH_WIN_TARGET` (default `%TEMP%\berth-target`). An untracked `.berth-win.env` at the worktree root may set those two variables. `.gitignore` lists it; do not commit it.

## Commands

Run the narrowest command that covers the change. `tools/check.sh` is the full pre-commit gate on the owner's machine. It stops at the first failure.

| Command | Where it works |
|---|---|
| `cargo fmt --all -- --check` | any OS. Verified. |
| `cargo test -p berth-core` | any OS. Verified: 348 unit tests + `tests/snapshot_fixture.rs` + `tests/sky_labels_fixture.rs`. |
| `cargo clippy -p berth-core --all-targets -- -D warnings` | any OS. Verified. |
| `cargo doc -p berth-core --no-deps` | any OS. Verified, no warnings. |
| `cargo test -p berth-shell` and `cargo clippy -p berth-shell --all-targets -- -D warnings` | Windows only. On Linux the crate does not compile: `lib.rs` declares `mod task_windows` without `cfg(windows)`. |
| `pnpm -r exec tsc --noEmit` | any OS, from the root. Verified. |
| `pnpm exec eslint .` | any OS. Verified. Ignores `docs/`, `tools/`, `dist/`, `target/`. |
| `pnpm format:check` / `pnpm format` | any OS. Prettier, check or write, on the whole tree. Verified. Skips what `.prettierignore` lists: Markdown, the lockfile, the Rust test fixtures, `tokens.css`, the mockups. |
| `pnpm -r test` | Vitest. Verified: `@berth/widgets` 119, `@berth/app` 314. |
| `pnpm --filter @berth/widgets test` / `pnpm --filter @berth/app test` | same tests, one package. Verified. |
| `pnpm exec typedoc` | writes `target/typedoc`, warnings are errors. Verified. |
| `pnpm --filter @berth/app dev` | Vite on port 1420 (`strictPort`). Verified: HTTP 200. This is the webview only, not the shell. |
| `pnpm --filter @berth/app build` | Vite production build to `apps/berth/dist`. Verified. |
| `node --test "tools/version/*.test.mjs"` | any OS. The release-version tests, on temp copies of the version files and a temp git repo. |
| `node --test "tools/release/*.test.mjs"` | Linux or WSL (`wait-for-ci.sh` needs bash). The release tools' tests, against a fake GitHub. |
| `pnpm release-merge <number>` | any OS, with `gh` signed in. Squashes a release pull request into `main`, only if the installer's build, CI and CI Windows passed on the very tree `main` will hold. |
| `pnpm release-version --check` | any OS. Exits 1 and lists every spot if the versions disagree. |
| `pnpm release-version <x.y.z>` | any OS. Refuses a version that is not above the current one. Rewrites the seven version spots, Cargo.lock included, and prepends a `CHANGELOG.md` section (Features, Fixes, Other) from the commit subjects since the last `v*` tag, merges skipped. Does not commit, tag or push; prints those commands. |
| `tools/check.sh` | owner's WSL + Windows. Not runnable here: `berth-win sync` exits 127 (`/mnt/c` missing, `rsync` missing). |
| `tools/win/berth-win cargo test --workspace` | Windows. Fmt, clippy `-D warnings`, and tests for all three crates. |
| `tools/win/berth-win cargo test -p berth` / `-p berth-shell` | Windows. The app crate's unit tests live here and did not run in this environment. |
| `tools/win/berth-win cargo doc --workspace --no-deps` | Windows. |
| `tools/win/berth-win tauri build --debug` then `run` / `stop` | Windows. `stop` kills only `berth.exe` under the cargo target dir. |
| `tools/win/berth-win tauri build` | Windows release + per-user NSIS installer. |
| `.github/workflows/ci.yml` | GitHub-hosted `ubuntu-latest`, on pull requests and pushes to `main`. Fmt, clippy (`--locked`) and tests for `berth-core`, tsc, ESLint, Prettier, Vitest, the new-widget and release-version tests, `pnpm release-version --check`, TypeDoc, and `pnpm audit --audit-level high`. A push to `main` whose tree the pull request tested is skipped, unless it changes the Rust cache; every Monday `main` is tested anyway. Does not build `berth` or `berth-shell`. |
| `.github/workflows/ci-windows.yml` | GitHub-hosted `windows-latest`, on pull requests and pushes to `main` that touch `crates/`, `apps/berth/src-tauri/`, `Cargo.*`, `rust-toolchain.toml`, `CHANGELOG.md`, `tools/release/` or `.github/`. Skipped on `main` and run every Monday like `ci.yml`. Builds the views (for `frontendDist`), then clippy (`--locked`, `-D warnings`) and `cargo test --workspace`; beside them, Vitest, and `external-frame`: a debug Berth attacked from an external widget (`tools/win-test/external-trial.ps1`, ADR 0022), captures kept 14 days. Also on changes to `apps/berth/src/views/widget/` and `tools/win-test/`. |
| `.github/workflows/build-windows.yml` | GitHub-hosted `windows-latest`, on release pull requests (a branch `chore/release-v*`) or by hand. The NSIS installer, unsigned, kept 14 days. |
| `.github/workflows/release.yml` | GitHub-hosted `ubuntu-latest`, on a `v*.*.*` tag or `workflow_dispatch`. Requires `build-windows.yml`, `ci.yml` and `ci-windows.yml` to have passed on the commit's tree, takes the installer the release pull request built, signs it for the updater (`TAURI_SIGNING_PRIVATE_KEY`) and checks the signature. A pushed final tag (no `-`) publishes a release with the installer, its `.sig` and `latest.json`, marked latest; a pushed pre-release tag publishes a pre-release without `latest.json`; a manual run only uploads the artifact, even on a tag. `GITHUB_TOKEN` only, `contents: write` on the publishing job; actions are pinned by commit. Not pull requests. |

`cargo check -p berth` and `cargo doc --workspace --no-deps` fail on Linux: Tauri's Linux webview needs `gdk-3.0`, and `apps/berth/src-tauri` calls `berth-shell` items that exist only under `#[cfg(windows)]`. Do not install GTK to force a Linux build. The product is Windows-only.

The root `package.json` scripts are `new-widget`, `release-version`, `release-merge`, `format` and `format:check`; there is none for lint or test. Prettier config is `.prettierrc`: 2 spaces, double quotes, semicolons, trailing commas, `printWidth` 150 (the width that changed the fewest existing lines). `.prettierignore` leaves out Markdown (specs, ADRs and the CHANGELOG keep their own wrapping and tables), `pnpm-lock.yaml`, `crates/*/tests/fixtures/` (written by Rust tests or captured byte for byte), `apps/berth/src/styles/tokens.css` (copied from kl-ledge/design-system, kept as it is there) and `docs/mockups/*.html`; Prettier also skips what `.gitignore` lists. A commit that only reformats goes, full hash, into `.git-blame-ignore-revs`, which GitHub's blame reads (locally: `git config blame.ignoreRevsFile .git-blame-ignore-revs`). ESLint config is `eslint.config.js` (flat config, `js` recommended, `typescript-eslint` recommended, `tsdoc/syntax` = error, `react` recommended, and `react-hooks` `rules-of-hooks` and `exhaustive-deps` as errors). TypeScript base is `tsconfig.base.json`: `strict`, `noUncheckedIndexedAccess`, `exactOptionalPropertyTypes`, `noUnusedLocals`, `noUnusedParameters`. With `exactOptionalPropertyTypes`, an optional prop that a parent forwards from a value that may be `undefined` is typed `prop?: T | undefined`; leave plain `prop?: T` where the caller either sets it or leaves it out. No `vitest.config`: DOM tests opt in with `// @vitest-environment jsdom` on the first line.

## Architecture

These boundaries are already how the code is split. Do not blur them.

1. One process owns the truth. React state is a rendering of the snapshot, not a second model.
2. Data flows one way. Rust publishes a snapshot (`berth://snapshot`, also `get_snapshot`). The view sends an intent (`widget_remove`, `set_locked`, …) through `apps/berth/src/lib/ipc.ts`.
3. `unsafe` and Win32 stay in `berth-shell`, behind a safe API. Nowhere else.
4. `berth-core` must stay free of Windows, Tauri, and the network. It is tested on Linux.
5. A Tauri command validates, calls the core (usually `app::intent`), and returns. No layout or policy inside the command.
6. One file, one job. Split around 300 lines. `crates/berth-shell/src/guard/marker.rs` (336) and `crates/berth-core/src/core/tests.rs` (395) are already over that; do not split them in an unrelated change.
7. Settings are a versioned schema (`SETTINGS_VERSION`, currently 25) with `settings::migrate`. A newer file is left untouched. A corrupt file is renamed aside, not overwritten in place.
8. Windows must not be left without a taskbar. Lot 1 does not hide the native taskbar: `RestoreAction` is empty on purpose (`guard/marker.rs` says lot 2 adds it). Do not hide or cover it unless the guard restores it on clean exit, on crash, and at the next start. That behavior is not a setting.
9. No `SetWindowRgn` on a Berth window. A tile is an ordinary top-level window held at the bottom of the z-order, never a child of the desktop. It has to survive Win+D. See ADR 0001 and 0002.
10. `berth-trial` and `quai-spike` are not in this repo. Do not copy prototype code in. Read what the spec and ADRs already recorded.

Layout belongs to `berth-core::layout`, not to a widget: per-monitor grid, module 142×150, gutter 14, sizes in whole cells, columns then rows, 1 to 8 each (`"2x1"`; the old names `small`, `wide`, `large` are still read), scale 75–150 %. The core alone decides which sizes a widget allows (`layout::Allowed`), which one a tile is shown at and what the pill, the menu and the corner handle may give; the handle never moves a tile (ADR 0010, 0018). Drag snaps. No overlap. A global lock blocks moves, resizes, and removals; adding a widget still works. A monitor is a stable id; if it disappears, its widgets park on the primary and return when it does. Transparency is a percent per part, or one for all (`Settings::transparency`; intents `set_transparency`, `set_transparency_mode`). The bar, the tiles and the dock never have Windows' blur behind them: their views draw the card, tiles always keep the shadow margin (`layout::window_margin`), and a part at 100 is bare (ADR 0024). Popups and Berth's windows wear `Settings::surface` (their value at 0 opaque, above it `translucent`).

Each placed widget is its own window (`tile-<id>`). Every window is made by `share::builder`, which gives the light ones one renderer, or `share::builder_apart` for the settings, the gallery, « Quoi de neuf » and every page that frames an installed widget (ADR 0025); never call `WebviewWindowBuilder::new` elsewhere. The menu and the settings window are reused, not recreated per click. See `apps/berth/README.md`.

## Code style

Match the surrounding file. Observed, and already enforced where noted:

- Rust: `//!` on every module (what it is for, and what it refuses to do). `///` on every public item. `# Errors`, `# Panics`, and `# Safety` when they apply. `#![warn(missing_docs)]` in each crate. `thiserror` for error enums. `serde(rename_all = "camelCase")` on the wire; Rust stays snake_case. Surface enums use lowercase serde names (`"opaque"`); a tile size is written `"2x1"`.
- TypeScript: Prettier decides the layout (run `pnpm format`), ES modules, `type: "module"`. TSDoc on exports (typedoc fails the build on an undocumented export). `@param` / `@returns` where there are parameters. `@example` is required by the project rule for a widget-facing API; the only one today is `packages/widgets/src/actions.ts`. ESLint checks TSDoc syntax, not the presence of `@example`.
- A comment says why. A Windows constraint cites the measurement or the docs (the existing style is a Learn URL or an ADR). No paraphrasing comments, no commented-out code, no banner comments, no `TODO` without a ticket.
- An architecture decision goes to `docs/adr/NNNN-english-title.md` (context, decision, consequences). The next number is 0024. Keep ADRs in English, like the ones already there.
- Each crate and package already has a short `README.md`. Update it when the public interface changes.
- User-visible French is inline. There is no i18n catalog. `index.html` is `lang="fr"`. Weather labels also live in Rust: `berth-core::weather::sky_label`. `crates/berth-core/tests/fixtures/sky-labels.json` holds them, written by a Rust test and compared with `SKY_LABEL` by Vitest.

## Testing

- Pure logic (geometry, placement, settings, migrations, weather parsing, menu placement, foreground decisions): a failing test first, in the same module (`#[cfg(test)] mod tests`) or a `*.test.ts` beside the source.
- The snapshot JSON is the contract with the views. `crates/berth-core/tests/fixtures/snapshot.json` is shared. `BERTH_BLESS=1` rewrites it and is a reviewed change, not a silent update.
- Do not claim the shell or the Tauri app is tested if `berth-shell` and `berth` were not built and tested on Windows.
- A view change is checked against a real render before it is shown. `node tools/render/shot.cjs` and `node tools/render/settings.cjs` need `pnpm --filter @berth/app build` and Chromium for Playwright (`pnpm exec playwright install chromium`, once).
- Windows behavior is checked with `tools/win-test/bt` on the owner's machine, then by the owner. The bench moves their pointer and keyboard. Warn them first. Run `bt fg` before `bt key`. Put the foreground window back afterwards. A debug build is a separate app (`dev.berth.app.dev`, folders `Berth-dev`); To stop a bench run: `tools/win/berth-win stop` (debug build only, never the installed Berth), then the same debug exe with `--restore`. Acceptance notes live in `docs/recette/`. Win+← and → need a debug build in the bench mode for injected keys (`docs/recette/README.md`, « Touches injectées »).

## Security

- The webview has no network. CSP in `apps/berth/src-tauri/tauri.conf.json` is `default-src 'self'` (images and fonts may be `data:`). `devCsp` adds `'unsafe-inline'` and `ws://localhost:1420` for `tauri dev` only. Do not open `connect-src` so the view can reach the internet. Media follows `default-src 'self'`: the « Quoi de neuf » video is bundled in `dist/`, never streamed; do not add a remote `media-src`.
- Five network clients to the Internet only (the League widget's `apps/berth/src-tauri/src/lol_http.rs` talks to 127.0.0.1 alone, the League client's local API, and is no exception to the rule that the webview has no network): `apps/berth/src-tauri/src/weather_http.rs` (`reqwest` with rustls, 10 s timeout, Open-Meteo, no API key), `apps/berth/src-tauri/src/aircraft_http.rs` (the same client settings; adsb.lol with an optional key from the aircraft settings, and adsbdb.com), `apps/berth/src-tauri/src/mercedes_http.rs` (`reqwest` with rustls and a cookie jar per sign-in, 30 s timeout; Mercedes me on `id.mercedes-benz.com` and `bff.emea-prod.mobilesdk.mercedes-benz.com`, and the App Store lookup of the app version; it never logs the password, a token, the e-mail or a body), `apps/berth/src-tauri/src/mercedes_socket.rs` (`tungstenite` with rustls on a std `TcpStream`, through a `CONNECT` tunnel when `HTTPS_PROXY` or `ALL_PROXY` names an `http://` proxy (`NO_PROXY` honoured, as reqwest does), the Mercedes me app's websocket on `websocket.emea-prod.mobilesdk.mercedes-benz.com`: the car's status and the preheat commands; every read bounded by a deadline, messages capped at 4 MiB; it never logs the token or a frame), and `tauri-plugin-updater` in `apps/berth/src-tauri/src/update.rs`, which reads `latest.json` in kl-ledge/berth's latest release and downloads the installer it names (ADR 0014). A debug build never checks for updates. The house's position sent to adsb.lol is rounded to 0.01° by `berth_core::aircraft::point_url`; adsbdb.com receives airline callsigns only (`route_url` refuses anything else). Nothing is sent while no Aircraft tile is placed.
- A new command must be added to the allow-list in `src-tauri/build.rs` and to a capability. Dragging and `close_settings` stay on the settings window (`capabilities/settings.json`). Tile windows do not get them.
- Autostart writes one value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`: `Berth`, or `Berth-dev` in a debug build. A debug build deletes that value and does not create it unless `BERTH_AUTOSTART_DEBUG=1`. Do not set that variable except for the autostart bench, and do not write the installed name `Berth` from a debug build.
- `BERTH_BENCH_INJECTED_AS_PHYSICAL=1` makes a debug build's Win+arrow hook read injected keys, from every program, as physical. Use it for the keyboard bench only (`docs/recette/README.md`). A release build ignores it and does not contain its name.
- Settings and the guard marker are per-user files. Debug builds use `Berth-dev` so a bench does not touch an installed Berth. Keep that split.
- `unsafe` stays in `berth-shell` with a `# Safety` comment. Do not add it to silence a compiler error elsewhere.
- Crates and npm packages are private (`publish = false`, `"private": true`). Do not publish them.
- Do not commit `.berth-win.env` or credentials. Captures stay local: `.gitignore` keeps the images under `docs/` and `tools/render/` out of git, and an image asset added elsewhere is tracked, so check it shows no one's screen.

## Commits and pull requests

History uses Conventional Commits in English, lowercase type, no scope: `feat:`, `docs:`, `chore:`. Match that. Subject line says what changed. The `commit-msg` hook enforces it with commitlint (`@commitlint/config-conventional`, plus `scope-empty` as an error; `subject-case` is off so a subject may open on a proper noun; `body-max-line-length` is off because bodies carry long paths and URLs; local merges written `Merge <branch>: …` are ignored, other merges follow commitlint's default ignores).. Older commits with a scope (`fix(placement): …`) predate the rule and would now be rejected.

Fill `.github/pull_request_template.md`. Linux CI (`.github/workflows/ci.yml`) runs on pull requests and on pushes to `main`; Windows CI (`.github/workflows/ci-windows.yml`) runs on those that change Rust. A release pull request also builds the installer (`build-windows.yml`). `release.yml` runs on a tag or by hand, not on pull requests. In the PR body, say what you ran and what you could not run (Windows tests, `tools/check.sh`, the bench, the release workflow). Do not claim the full gate passed if `berth-win` never ran.

One concern per PR. Do not mix a drive-by reformat or a refactor into a behavior change.

## Releasing

The steps are in [CONTRIBUTING.md](CONTRIBUTING.md#releasing): follow them in order. In short: a branch `chore/release-vX.Y.Z` with `pnpm release-version X.Y.Z` and, if there are features, the « Quoi de neuf »; one pull request; `pnpm release-merge <number>` once every check passed; then the tag. A pushed final tag is the deployment: `release.yml` signs the installer that the release pull request built and publishes it, and every installed Berth is offered it.

- One pull request per release, never a separate one for the « Quoi de neuf ».
- Keep the branch name's prefix `chore/release-v`: without it the installer is not built, and nothing can be published.
- Merge the release pull request with `pnpm release-merge <number>`, never with GitHub's button or `gh pr merge`. If it refuses, do what it says: do not go around it.
- Merge nothing else into `main` from the moment the release pull request's checks start until it is merged: they would have to run again.
- Rehearse `release.yml` before the tag when it or `tools/release/` changed since the last release (`gh workflow run release.yml --ref main`: it signs and publishes nothing).
- Never move or delete a tag already pushed. A release that failed for good is replaced by the next version.

## Do

- Read the spec, the nearest mockup, and the nested `AGENTS.md` before editing.
- Keep a change inside the crate that already owns that decision.
- Add a migration arm when `SETTINGS_VERSION` changes. Add the snapshot field in Rust and in `packages/widgets/src/snapshot.ts` together.
- Run the Linux commands in the table for any core or TypeScript change before finishing.

## Do not

- Do not put Win32, `unsafe`, or Tauri types in `berth-core` or `packages/widgets`.
- Do not hide the taskbar, call `SetWindowRgn`, or parent a window to the desktop.
- Do not store shell state in React, `localStorage`, or a module global.
- Do not copy `berth-trial` / `quai-spike`, and do not add a bar or a dock that the current task did not ask for.
- Do not weaken CSP, widen Tauri capabilities, or register autostart under a new registry name.
- Do not add a dependency for something the standard library or the existing crates already do.
- Do not edit `pnpm-lock.yaml` or `Cargo.lock` by hand. One exception: `pnpm release-version` rewrites the version line of the `berth`, `berth-core` and `berth-shell` entries of `Cargo.lock`, the same lines cargo would write. Nothing else may touch the lockfile.
