# 0001 — State in Rust, one window per widget

## Context

Berth draws widgets on the desktop of several monitors with different scales. The trial showed that a desktop child window does not render, and that a single large window cannot be dragged per tile or sit under other windows reliably.

## Decision

- A single Rust process owns all state (settings, layout). Views display snapshots and send intents.
- Each widget instance is its own ordinary window, held at the bottom of the z-order (never a desktop child window, never `SetWindowRgn`).
- Layout (grid, collisions, lock, monitor loss) lives in `berth-core::layout`, pure and testable without Windows.

## Consequences

- Moving a tile moves one small window; the grid snap is computed in Rust.
- Win32 code stays in `berth-shell`; Tauri commands stay thin.
- Many windows cost memory; acceptable for a personal shell with a handful of widgets.
