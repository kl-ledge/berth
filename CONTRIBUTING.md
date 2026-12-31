# Contributing

Berth is a personal Windows 11 shell. Read [`AGENTS.md`](AGENTS.md) first: it holds the architecture boundaries, the code style and the commands. The spec and the ADRs under `docs/` record what is already decided.

## Setup

```sh
pnpm install --frozen-lockfile
pnpm exec playwright install chromium   # once, for tools/render
```

Node 22 (`.nvmrc`) and pnpm from `packageManager` (Corepack). Rust follows `rust-toolchain.toml`.

Git hooks are opt-in. After `pnpm install`, run once per clone:

```sh
git config core.hooksPath .githooks
```

The scripts in `.githooks/` run `lefthook.yml` with the worktree's own `node_modules/.bin/lefthook`. The setting covers every worktree of the clone: a worktree whose branch has no `.githooks/` runs no hook, and one that has it but no `node_modules` refuses the commit until you run `pnpm install` there. Do not run `lefthook install`: it writes into `.git/hooks`, which all worktrees share. The `pre-commit` hook checks rustfmt when `cargo` is on `PATH`, ESLint and `prettier --check` on staged TypeScript and JavaScript files (Prettier also on staged JSON, CSS, HTML and YAML), and `tsc` when TypeScript files are staged. The `commit-msg` hook runs commitlint on the message. The hooks run only Linux checks; `tools/check.sh` stays the full pre-commit gate. In an emergency, skip the hooks for one command with `LEFTHOOK=0 git commit …`, and run the checks before pushing.

## What runs where

- Linux, or any OS: `berth-core` (fmt, clippy, tests, docs) and all the TypeScript (tsc, ESLint, Prettier, Vitest, TypeDoc). The CI runs these on every pull request, with `cargo-deny` and `pnpm audit`. A pull request that changes Rust also runs clippy, the tests of the whole workspace and Vitest on Windows (`ci-windows.yml`).
- Windows only: the app crate `berth` and the real `berth-shell`. From WSL, `tools/win/berth-win` mirrors the tree to Windows and runs cargo, pnpm or tauri there. `tools/check.sh` is the full gate and needs it.

## Bench

Windows behaviour is checked with `tools/win-test/bt` on the owner's machine. It moves the real pointer and sends real keys, so:

1. Tell the person at the machine before starting, and do not run it unattended.
2. Use a debug build (`tools/win/berth-win tauri build --debug`, then `run`). It has its own identity (`Berth-dev`) and leaves the installed Berth alone.
3. Run `bt fg` before any `bt key`, act only on windows the bench created, and put the foreground window back at the end.
4. Stop with `tools/win/berth-win stop`, then run the same debug `berth.exe --restore` to give the native taskbar back.
5. Write the result in `docs/recette/`.

Useful commands: `bt mon` (monitors), `bt wins <process>` (windows of a process), `bt fg` (foreground window), `bt shot <name> x y w h` (capture), `bt click x y`, `bt drag x1 y1 x2 y2`, `bt key <hex codes>`.

## Releasing

1. On an up-to-date `main`, list the features since the previous final release, with the same range and filter `pnpm release-version` uses for the Features section of a final release:

   ```sh
   git log "$(git describe --tags --abbrev=0 --match 'v[0-9]*' --exclude 'v*-*')"..HEAD --format=%s | grep '^feat'
   ```

   If it prints a line, the release presents its features with a video first: see « New features: the video and « Quoi de neuf » » below. If it prints nothing (fixes and chores only), there is no video.
2. On a branch `chore/release-vX.Y.Z` from `main`, run `pnpm release-version <x.y.z>` (above the current version; a `-rc.1` suffix makes a GitHub pre-release), then add the video, its source and its French notes if step 1 asks for them. The branch's name matters: it is what builds the installer.
3. Read the new section of `CHANGELOG.md` and fix any line that would not make sense to a reader: this section, as merged, is the release's notes, on the GitHub release and in `latest.json` (`tools/release/release-notes.mjs`). When it has a Features section, check that the French notes cover every line of it, and nothing else.
4. Open one pull request, `chore: release vX.Y.Z`. Its body says either « Features: none, no video » or « Features: yes », with the video's path. CI, CI Windows and Build Windows (the installer, unsigned) run side by side on it.
5. Once they all pass, merge it with `pnpm release-merge <number>`, not with GitHub's button: it squashes only if the three ran on the very tree `main` will hold, without which nothing can be published. If it refuses because `main` moved, merge `main` into the branch and wait for the checks again.
6. Only if this prints something, the release's own tools changed since the last version and are tried before the tag:

   ```sh
   git switch main && git pull
   git diff --stat "$(git describe --tags --abbrev=0)" -- .github/workflows/release.yml tools/release
   ```

   Run `gh workflow run release.yml --ref main` and wait for it to pass: it signs the installer with the real key and publishes nothing. If it fails, do not tag: fix it in a pull request from a branch `chore/release-vX.Y.Z-fix`, merged like step 5, and rehearse again.
7. Tag that commit, without waiting for `main`'s checks: `git tag -a vX.Y.Z -m "Berth X.Y.Z"`, then `git push origin vX.Y.Z`. [`release.yml`](.github/workflows/release.yml) checks that the tag matches `tauri.conf.json` and that the three workflows passed on this tree, then signs and publishes the installer the pull request built. Nothing is built or tested again. Never move a tag already pushed: fix, and release the next version.

Never edit a version by hand: `pnpm release-version --check` (in CI) fails when the files disagree.

### New features: the video and « Quoi de neuf »

A final release with at least one `feat:` commit since the previous final `v*` tag (a non-empty Features section in what `pnpm release-version` writes) ships a short motion-design video of the new features. The first time Berth starts after that version is installed, a « Quoi de neuf » window lists the features and plays the video.

The window is built: `build.rs` lists `apps/berth/public/whats-new/*.json` as the releases it knows, and it can be reopened from the About page (« Quoi de neuf »). Its behaviour is in [`docs/superpowers/specs/2026-12-18-whats-new-design.md`](docs/superpowers/specs/2026-12-18-whats-new-design.md). `publicNotes.test.ts` fails a notes file that is invalid, not named `<x.y.z>.json` after its `version`, or whose newest `video` is missing.

- **Which releases.** Final releases with features. Fix-only and chore-only releases have none. A `-rc` pre-release does not need one: it is not on the update feed (no `latest.json`, ADR 0014) and is installed by hand. The final release that follows needs it, covering everything since the previous final tag, as its CHANGELOG section does. It may already come with the `-rc`, so the candidate carries it.
- **Length and content.** 15 to 45 seconds, one scene per feature, in the order of the Features section. No narration and no audio track. On-screen text in French, like every string a person sees. It shows the real UI: the built views (`pnpm --filter @berth/app build`) or a motion mockup in the style of `docs/mockups/motion-menus/` (same tokens, same durations and curves as `Spec.dc.html`). Fictional data only: no capture of a real desktop, wallpaper, window title or account (see the captures rule in `AGENTS.md`).
- **Format and budget.** WebM, VP8, 1280×720, 30 fps, no audio, **3 MB at most**. The file is embedded in `berth.exe` with the rest of the views, so it weighs on the installer and on every update download. WebM/VP8 plays in WebView2 without the Windows media codecs, which N editions lack. Never VP9: on some graphics cards (seen on an RX 7900 XTX) WebView2 fails to decode it, which no runner shows.
- **How it is made.** The scene is a page under `docs/mockups/whats-new/<x.y.z>/scene.html` that exposes `render(t)` (the frame at `t` seconds) and `DURATION`. `node tools/render/whats-new.cjs <x.y.z>` steps it frame by frame at 30 fps in Playwright's Chromium (already a dev dependency; Node 22, `pnpm exec playwright install chromium` once), so no frame drops on a loaded machine, then encodes WebM VP8 with `ffmpeg` and fails above the budget; `frame=<seconds>` writes one frame as a PNG to look at a moment. Fonts come from the built app, offline, as `tools/render/mockup.cjs` does. `ffmpeg` must be on the machine that renders; it is not a repository dependency.
- **Where it lives.**
  - Source: `docs/mockups/whats-new/<x.y.z>/` — the scene page(s) and a `README.md` with the command that renders it. Rendered frames stay local (`.gitignore` keeps images under `docs/` out of git).
  - Output: `apps/berth/public/whats-new/<x.y.z>.webm`, copied by Vite into `dist/` and served from `'self'`; the CSP already allows it, and nothing is streamed (the webview has no network).
  - Notes: `apps/berth/public/whats-new/<x.y.z>.json` — `{ "version": "<x.y.z>", "video": "<x.y.z>.webm", "poster": 1.6, "features": [{ "title": "…", "text": "…" }] }`, in French, one entry per line of the Features section, rewritten for a reader, each `text` one to three sentences. The notes are bundled into the app's JavaScript at build time, not fetched: the CSP's `connect-src` allows only the IPC. `poster` is the second of the video shown as a still when it does not play by itself (default 0): pick one where the feature is readable, within the video's length (the CHANGELOG stays English).
  - Naming: the version without `v`, as in `tauri.conf.json`.
- **One video in the bundle.** A new feature release deletes the previous `.webm` from `apps/berth/public/whats-new/` (its source and git history keep it) and keeps every `.json`, which are small. A fix-only release changes nothing there.
- **Not on the GitHub release.** The video ships only inside the app; `release.yml` does not attach it (owner's decision, 2026-12-18).
- **Check before the pull request.** The file plays in Chromium, lasts 15–45 s, is under 3 MB (`stat -c %s`), and its text has no typo. Say in the pull request how it was rendered.

## Pull requests

- Conventional Commits in English, lowercase type, no scope (`feat:`, `fix:`, `docs:`, `chore:`, `ci:`, `test:`). commitlint checks it in the `commit-msg` hook; `pnpm exec commitlint --from origin/main` checks a whole branch.
- One concern per pull request.
- Run `pnpm format` before committing TypeScript, JavaScript, JSON, CSS, HTML or YAML; `pnpm format:check` is what the CI and the hook run. Markdown is not formatted.
- A commit that only reformats stays alone, and its full hash goes into `.git-blame-ignore-revs` once it is on `main`. To have `git blame` skip those commits locally, run once `git config blame.ignoreRevsFile .git-blame-ignore-revs`.
- Fill the template: what ran, and what did not (Windows tests, `tools/check.sh`, the bench).
- A reviewer reads every pull request; wait for the review before merging.
