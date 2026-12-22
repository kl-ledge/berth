# 0015 — A dock on every screen

Status: written. Not measured on the bench yet (see « To measure »). Extends ADR 0007, 0011, 0012 and 0013, which describe one dock on the primary screen; each of their decisions now holds for each dock.

Extended by ADR 0020: a setting lets each secondary dock show, and act on, only the open apps of its screen; what follows on the shared list and the menu holds without it.

## Context

The dock stood on the primary screen only (lot 3, plan option A). The owner asked for a setting: the dock on the primary screen, or on every screen. The top bar already has one window per monitor (`bar-<n>`, ADR 0005).

## Decision

- **Setting.** `dockScreens`, `"primary"` (the default, and what any other value reads as) or `"all"`, in settings schema 9 (`berth_core::dock::DockScreens`). The Dock page shows it as a two-segment choice, « Écran principal » / « Tous les écrans ». A file without the field (schema 8 and older) keeps one dock on the primary screen.
- **One placement per screen.** `Core::dock_layouts` returns a `DockPlacement` per monitor that has a dock, the primary first. Every dock has the same apps, order, separators, size, gap and magnifier: the snapshot's `dock` is shared, and each dock view renders it.
- **One window per dock**, labelled `dock-<n>` like the bars (monitor ids are not valid labels; the number counts up). The capability `dock` names `dock-*`; no other window label starts with `dock-` (the menu window is `menu`). `dock::sync_docks` closes the windows of monitors that lost their dock (a screen gone, or the setting back to the primary), then brings each dock in line with its placement through the unchanged `dock_changes`. Each window has its own glass plate, shell report, slide and click-through; `dock_shell` and `dock_glass` name the calling window, and `dock-glass` goes to that window only. `dock-menu` goes to every dock: only the one under the pointer shows a name pill.
- **Visibility per screen.** A fullscreen window hides the dock of its screen only, as it hides that screen's bar. A maximized window hides the dock of its screen only (ADR 0011). The reveal is now held per monitor (`dock_revealed: Option<MonitorId>`): one window leads at a time, so one dock at most is revealed and watched, and `Core::dock_reveal` names it (`DockReveal { monitor, revealed }`). The screen the window in front is maximized on is watched first, so a reveal left on another screen never keeps its dock out of reach; a revealed dock is watched otherwise. A screen without a dock is never watched, and a reveal whose screen loses its dock (the setting, a screen unplugged) is forgotten.
- **Free zone and tiles.** Every placement function takes the docks' strips (`&[Rect]`) in place of one optional strip. `placement::free_zone` stops a screen's zone above the strip that lies on that screen (the highest, should two overlap it) and ignores the others, so window placement, the Ctrl drop zones and the tile grid of each screen stop above its own dock.
- **One cursor watch, one slide ticker** serve every dock: the watch checks the cursor against each shell and posts while any dock is shown; the ticker steps each dock still on its way and stops once all have arrived.

## Consequences

- With « Tous les écrans », N screens give N dock web views and, under a glass surface, N plates. Each reads the snapshot on its own.
- A slide spills below its screen's bottom edge (ADR 0012); with a dock on a screen that has another screen under it, that spill crosses onto the screen below for up to 200 ms, as it already could for the primary.
- A dock menu opens on the screen under the cursor, as before; nothing in the menu depends on which dock opened it.
- To measure on the bench (125 % primary and 150 % portrait): switching the setting both ways while Berth runs (windows open and close, no stray plate); a dock per screen at the right scale, under opaque and glass; clicks through the margin of each dock; a maximized window on the portrait screen hides only its dock, and the bottom edge of that screen brings it back; a fullscreen window on one screen; unplugging and plugging a screen with « Tous les écrans »; the Win+arrows and the Ctrl drop zones on the portrait screen stopping above its dock.
