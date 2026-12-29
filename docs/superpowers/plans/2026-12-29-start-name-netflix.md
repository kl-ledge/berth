# « Démarrer » in the bar and the Netflix icon — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Name the Start menu « Démarrer » in the top bar, and show Netflix's icon where the music widget has no cover.

**Architecture:** Rust classifies the window in front (desktop, Start menu, application) and publishes the Start menu as an `ActiveApp` with `start_menu: true` and no action target. The Netflix rule lives in the music widget's views, on data the snapshot already carries.

**Tech Stack:** Rust (berth-core, berth-shell, Tauri app), React/TypeScript, Vitest.

**Spec:** `docs/superpowers/specs/2026-12-29-start-name-netflix-design.md`

## Global Constraints

- Shown text is French, code and comments English. Commits: Conventional Commits, no scope.
- `SearchHost.exe` and `StartMenuExperienceHost.exe` both read « Démarrer »; no « Fenêtre », no « Aide », nothing to click.
- Netflix: title exactly « Netflix », empty artist, no cover. A cover always wins.
- No network request, no change to the media contract.

## Review Focus

- The Start menu opened over an application whose menu is open: the application's panels must not be drawn for the Start menu (task 1, `panelOf`).
- The same application coming back after the Start menu: its name and icon return (task 1, Rust).
- Berth started while the Start menu is open: same classification as a later change (task 1, one shared function).
- A cover announced but not fetched yet: grey square, not the Netflix icon (task 2).
- A song by an artist called « Netflix », or titled « Netflix » with an artist: grey square (task 2).

### Task 1: « Démarrer » in the bar

**Files:** `crates/berth-shell/src/{fullscreen,lib}.rs`, `crates/berth-core/src/{snapshot.rs,core/bar_tests.rs}`, `apps/berth/src-tauri/src/foreground.rs` and `foreground/tests.rs`, `packages/widgets/src/{snapshot,barGuards}.ts`, `apps/berth/src/views/bar/{LeftMenus,icons}.tsx`, `apps/berth/src/views/panel/content.tsx`, and their tests.

**Interfaces:** `berth_shell::is_start_menu(window: WindowHandle) -> bool`; `ActiveApp.start_menu: bool` (JSON `startMenu`); `Active::record_start_menu(&mut self, initial: bool) -> Option<Option<ActiveApp>>`; `WindowsLogo()` in `icons.tsx`.

- [x] Tests first. Rust: after an editor, `record_start_menu(false)` gives `ActiveApp { name: "Démarrer", icon_id: None, start_menu: true }`, `window`, `pid` and `icon` are `None`, the old window list is stale, a second call gives `None`, and the editor recorded again is given back with its icon. View: « Démarrer » is text, not a button; no « Fenêtre » nor « Aide »; `app_icon` is not called; the Berth menu has no neighbour. `isSnapshot` refuses a missing `startMenu`. `panelOf` draws none of the three application panels.
- [x] Run Vitest: the new tests fail.
- [x] Implement; `foreign` and `start` share one classification.
- [x] Vitest, `tsc`, then `cargo test` and `clippy` on Windows: pass.
- [x] Commit `feat: name the Start menu « Démarrer » in the top bar`.

### Task 2: the Netflix icon

**Files:** create `packages/widgets/src/music/NetflixIcon.tsx` and `isNetflix.ts`; modify `Music.tsx`, `MusicBar.tsx`, `Music.test.tsx`, `barViews.test.tsx`.

**Interfaces:** `isNetflix(media: MediaState | null): boolean`; `NetflixIcon({ size, radius }: { size: number; radius: number })`, `aria-hidden`, `data-testid="netflix-icon"`.

- [x] Tests first: the icon and no placeholder in the three sizes and the bar for `{ title: "Netflix", artist: "", artId: null }`; the placeholder and no icon with an artist, with another title, or with an `artId` still being fetched; the `<img>` once fetched.
- [x] Run Vitest: the new tests fail.
- [x] Implement, with the mockup's drawing.
- [x] Vitest, `tsc`, ESLint, Prettier: pass.
- [x] Commit `feat: show the Netflix icon in the music widget when Netflix plays`.

### Task 3: whole check

- [x] `tools/check.sh`'s steps, all green; render the bar on « Démarrer » and look at it.
- [x] One fresh reviewer on the whole branch; fix what is real.
