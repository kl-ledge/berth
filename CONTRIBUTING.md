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

- Linux, or any OS: `berth-core` (fmt, clippy, tests, docs) and all the TypeScript (tsc, ESLint, Prettier, Vitest, TypeDoc). The CI runs these on every pull request, with `cargo-deny` and `pnpm audit`. A pull request that changes Rust also runs fmt, clippy and the tests of the whole workspace on Windows (`ci-windows.yml`).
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

1. On an up-to-date `main`, run `pnpm release-version <x.y.z>` (above the current version; a `-rc.1` suffix makes a GitHub pre-release).
2. Read the new section of `CHANGELOG.md` and fix any line that would not make sense to a reader.
3. Commit `chore: release vX.Y.Z` and get it onto `main`.
4. `git tag -a vX.Y.Z -m "Berth X.Y.Z"` on that commit, then `git push origin vX.Y.Z`. The tag runs `release.yml`, which checks that it matches `tauri.conf.json`, builds the installer on Windows and publishes the GitHub release.

Never edit a version by hand: `pnpm release-version --check` (in CI) fails when the files disagree.

## Pull requests

- Conventional Commits in English, lowercase type, no scope (`feat:`, `fix:`, `docs:`, `chore:`, `ci:`, `test:`). commitlint checks it in the `commit-msg` hook; `pnpm exec commitlint --from origin/main` checks a whole branch.
- One concern per pull request.
- Run `pnpm format` before committing TypeScript, JavaScript, JSON, CSS, HTML or YAML; `pnpm format:check` is what the CI and the hook run. Markdown is not formatted.
- A commit that only reformats stays alone, and its full hash goes into `.git-blame-ignore-revs` once it is on `main`. To have `git blame` skip those commits locally, run once `git config blame.ignoreRevsFile .git-blame-ignore-revs`.
- Fill the template: what ran, and what did not (Windows tests, `tools/check.sh`, the bench).
- A reviewer reads every pull request; wait for the review before merging.
