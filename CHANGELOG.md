# Changelog

Newest first. `pnpm release-version <x.y.z>` adds a section from the Conventional Commit subjects since the last tag; edit it before the release commit if a line needs it.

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
