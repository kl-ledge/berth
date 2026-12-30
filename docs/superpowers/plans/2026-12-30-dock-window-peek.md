# Dock window peek — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Hovering a card of the dock's preview panel shows that window at its real size and place; the panel opens from one window.

**Architecture:** `berth-core` decides when a peek shows, changes and hides, and where the picture goes (pure). `berth-shell::Peek` is an empty native window (`Plate`) with a full-size `Thumbnail`. `preview/peek.rs` holds the state on the main thread; the view only reports the hovered card.

**Tech Stack:** Rust (berth-core, berth-shell, Tauri app), React/TypeScript, Vitest.

**Spec:** `docs/superpowers/specs/2026-12-30-dock-window-peek-design.md`

## Global Constraints

- Never activate, move, restore or reorder the source window during a hover. No focus taken.
- 250 ms before the first peek, at once from one card to the next, 100 ms of grace between two cards.
- Under the docks, their plates, the bars and the panel, all topmost: the peek stands at the top of the non-topmost band, and has no owner (leaving the topmost band would take the bars' owner with it).
- No pixel or title read, kept or logged. Code in English, no scope in commit subjects, no new dependency.

## Review Focus

- The pending UAC prompt has one window: it must still open no panel (task 1).
- The peeked window closes, or its title changes, while the pointer stays still: the first hides the peek, the second keeps it (tasks 1 and 3).
- A minimized window on a screen whose work area starts under the bar: `rcNormalPosition` is in workspace coordinates (task 2).
- A maximized window must not spill onto the next screen (tasks 1 and 2).
- A click before the 250 ms, or on a card whose picture Windows refused: activation works as before (task 3).

### Task 1: decisions in berth-core

**Files:** create `crates/berth-core/src/dock/peek.rs`; modify `dock/mod.rs`, `dock/preview.rs`.

**Interfaces:** produces
- `PeekTracker` (`Default`) with `hover(now: u64, window: Option<isize>) -> PeekStep`, `tick(now) -> PeekStep`, `close() -> PeekStep`, `deadline() -> Option<u64>`, `shown() -> Option<isize>`; `PeekStep { Keep, Show(isize), Hide }`; `PEEK_OPEN_MS = 250`, `PEEK_LEAVE_MS = 100`.
- `picture_rect(outer: Rect, source: (i32, i32), maximized: bool) -> Rect`: DWM's picture may leave the invisible resize borders out. Within 64 px of `outer` it keeps its own size, centred across, on the top edge (centred down too when maximized); else `outer`.
- `PreviewTracker::icon` counts an app from one window.

- [ ] Failing tests: first show at 250 ms; a sweep shows nothing; card to card at once; the gap shorter than 100 ms keeps it; leaving hides at 100 ms; close hides once; the three cases of `picture_rect`; one window opens the panel, zero does not.
- [ ] `cargo test -p berth-core dock::`: fail, implement, pass. Commit.

### Task 2: the native window

**Files:** create `crates/berth-shell/src/peek.rs`; modify `plate.rs` (`show_over_windows`), `thumbnail.rs` (`show_at`, with an opacity), `window_place.rs` (`resting_place`), `lib.rs`.

**Interfaces:** produces
- `resting_place(window) -> Option<RestingPlace { rect, maximized, work }>`: where it stands, or would reopen (`GetWindowPlacement`, `WPF_RESTORETOMAXIMIZED`).
- `Peek::open(source: WindowHandle) -> io::Result<Peek>`, `Peek::draw(&self, opacity: u8) -> io::Result<()>`; dropping it removes it. Main thread only.

- [ ] Windows tests: a peek stands on its source's rectangle, is not topmost, takes no activation and goes with its drop; a stale source is refused; the workspace offset is added (pure function).
- [ ] `tools/win/berth-win cargo test -p berth-shell peek`: pass. Commit.

### Task 3: wiring in the app

**Files:** create `apps/berth/src-tauri/src/preview/peek.rs`; modify `preview.rs`, `preview/opening.rs`, `preview/content.rs`, `commands/preview.rs`, `main.rs`, `build.rs`, `capabilities/preview.json`, `ipc.ts`, `ipc.test.ts`, `PreviewWindow.tsx` and its test.

**Interfaces:** command `preview_peek(id: Option<u32>)`, synchronous so that messages keep their order on the main thread; `intents.previewPeek(id: number | null)`. In `preview::peek`: `hover(app, Option<WindowHandle>)`, `listed(app, &[WindowHandle])`, `close(app)`, `commit(app, WindowHandle)`.

- [ ] View tests: entering a card or a list row sends its id, leaving sends `null`. `keeps_open(1)` is true.
- [ ] Implement: 120 ms fade-in unless motion is `None`; on a click the picture stays until the window is in front, 600 ms at most; the UAC prompt counts for no window.
- [ ] Vitest, `tsc`, ESLint, Prettier; Windows clippy and tests. Commit.

### Task 4: documentation

- [ ] ADR 0022, `AGENTS.md` next ADR number, the three READMEs, « Dock » of the desktop spec, a note in ADR 0016. Then `tools/check.sh`. Commit.
