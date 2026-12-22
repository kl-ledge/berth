# 0020 — Each screen's apps in its own dock

Status: built on 2026-12-22. Nothing was measured on the owner's Windows yet: the cases to check there are in `docs/recette/dock-apps-per-screen.md`. Extends ADR 0015 (a dock on every screen); keeps the UAC rule of ADR 0019. Spec: `docs/superpowers/specs/2026-12-22-dock-apps-per-screen-design.md`; mockup: `docs/mockups/berth-dock-screens.html`.

## Context

With a dock on every screen (ADR 0015), every dock shows the same apps. The owner wants the dock of a secondary screen to show what is open on that screen, and the primary screen's dock to keep showing everything. Pinned apps stay on every dock. A click on a pinned app that is open only on another screen brings its window to the front there, and opens no new one.

Two things were missing. The core knew how many windows an app had, not where they were. And a click, the previews and the menu acted on all of an app's windows, whichever dock they came from.

## Decision

- **Setting.** `dockApps`, `"all"` (the default, and what any other value reads as) or `"screen"`, in settings schema 19 (`berth_core::dock::DockApps`). The Dock page shows it as « Applications ouvertes », « Toutes » / « Celles de l’écran », only with a dock on every screen. The choice is kept when the docks go back to the primary screen.
- **One rule, `DockScope`** (`crates/berth-core/src/dock/scope.rs`). `Core::dock_scope(monitor)` answers `Screen(monitor)` for a connected secondary screen when the setting asks for it, and `All` in every other case: the primary dock, a caller that names no monitor, a monitor that is gone. The scope decides both sides:
  - *what the dock shows*: the pinned apps, then the unpinned apps with a window on its screen. The open dot, the mark of the app in front and the attention badge follow the same windows, and so does the return of a hidden dock;
  - *what the dock acts on* (`DockScope::aim`): the app's windows on its screen, or all of them when it has none there. The click, the previews and the menu's window list use it.
- **Why one rule.** With two, an icon could say one thing and its click do another. A pure function in `berth-core` is also tested without Windows. Filtering in each view was rejected: clicks and previews are handled in Rust, so the rule would exist twice.
- **From a secondary dock, a click never minimizes a window on another screen, and « Fermer » never closes one.** The click only brings it forward. « Fermer » closes the windows on the dock's screen, and is not offered when there are none. The cross of a preview closes the window it is on, wherever that window is: the user picked that one, by its picture and its title. The primary dock acts on every window, as before.
- **« Fermer » closes nothing once the dock's screen is gone** (`Core::dock_close_scope`). A gone monitor has the scope `All`, harmless to show or bring forward, but its menu may still be open and would close the app on every screen. A change of screens also closes an open menu, whatever it is about: a secondary screen that becomes the primary would otherwise turn « Fermer » into « close everything » under the user's pointer.
- **The full list stays in `dock.items`.** The snapshot gains `dock.screens`, one list per dock that filters, empty otherwise. `dock.items` is what the primary dock draws, and what any dock without its own list falls back to, so nothing changes with « Toutes ». The menu also needs it: it tells an app open on another screen from a closed one.
- **The pending UAC prompt is the exception** (ADR 0019). It shows on every dock, brings every dock back, and opens from any of them, whatever screen its window is on. Missing it is the fault ADR 0019 corrected.
- **The screen of a window** comes from `MonitorFromWindow` (`berth_shell::window_screen`): the screen that holds most of it. For a minimized window, Windows uses its rectangle before it was minimized ([documentation](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-monitorfromwindow)). A window whose screen is unknown shows on the primary dock only.
- **A reading follows a change of screen, not a move.** `ShellEvent::ForegroundMoved` comes at every step of a drag. The app compares the window's screen with the one last read (`dock/running/screens.rs`) and reads the windows again only when it differs. `DisplaysChanged` asks for two readings: one at once, and one more a second later (`refresh_and_settle`), since Windows moves background windows after the event and reports none of it. The second is a one-shot, not a repeating timer. The shell's events skip Berth's own windows, so the settings window reports its own moves. No timer watches the windows.

## Consequences

- During a drag, the icon changes dock once most of the window is on the other screen, not when the button is released.
- If a program moves its own window while it is in the background, no event reports it. The icon stays on the old dock until the next reading (another window comes to the front, opens or closes). The same would hold for a window Windows moves more than a second after a change of screens; the delay is a choice, not a measurement.
- A secondary dock is as wide as its own list, so docks may differ in width. A minimizing window's flight aims at the slots of each dock's own list (`Core::dock_targets`).
- An app with windows on two screens is on both docks, and each acts on its own windows.
- Pinned apps, their order, the separators, the size and the gap stay common to every dock.
- The rule and the views are tested. The wiring to Windows is compiled and linted only: the acceptance list covers it.
