# 0019 — Attention in the dock and the pending UAC prompt

Status: built on 2026-12-19, shipped in 0.20.0, bench run on 2026-12-20; the bench cases are in `docs/recette/dock-attention.md`. Builds on ADR 0005 (the native taskbar hidden), ADR 0007 (the dock window) and ADR 0015 (a dock on every screen). Spec: `docs/superpowers/specs/2026-12-19-dock-attention-design.md`; mockup: `docs/mockups/berth-dock-attention.html`.

## Context

With the native taskbar hidden, two of its signals had no place left:

- **A window asking for attention.** An application calls `FlashWindowEx` (a finished download, a call, an installer waiting); the taskbar flashes its button. Berth ignored it.
- **A pending UAC prompt.** When elevation is asked on behalf of a window that is not in front (`wsl --update` from a terminal left behind, an installer, `winget`), Windows does not show the prompt. `consent.exe` leaves a minimized interim window on the default desktop, class `$$$Secure UAP Dummy Window Class For Interim Dialog`, titled « … demande votre autorisation », whose only purpose is a flashing taskbar button; activating it opens the prompt on the secure desktop. The dock dropped it: `consent.exe` runs as SYSTEM, `OpenProcess` is refused (error 5), and the dock lists only windows whose executable it can read. The prompt waited unseen until it timed out: on 2026-12-19 a `wsl --update` installer waited 12 minutes and failed 4 s after Berth was quit.

## Decision

- **The prompt is recognised by its window class** and listed as `%SystemRoot%\System32\consent.exe`, a path built, not read (`berth_shell::is_elevation_prompt`, `consent_path`). Its name is its window's title; its icon is Windows' stock shield (`SHGetStockIconInfo(SIID_SHIELD)`, extracted at the dock's 128 px), not `consent.exe`'s own.
- **The prompt is opened with `SwitchToThisWindow(hwnd, TRUE)`** (`berth_shell::open_elevation_prompt`), which `berth_shell::activate` calls for that window, so the dock click, its window list, the preview and the search all open it. Measured on 2026-12-19 with `probe --prompt`, after a click on the probe's own box as the dock gets one: the interim window is minimized; `activate` answered `true` but left the prompt pending, since its restore goes through `ShowWindowAsync`, a message UIPI drops on its way to a SYSTEM window; `SwitchToThisWindow` opened the prompt at once.
- **The prompt is an entry, not an app:** never launched, minimized, pinned, moved nor closed; its menu holds its header and its windows only. It always asks for attention while it exists.
- **`HSHELL_FLASH` is relayed.** The shell hook window Berth already has receives `HSHELL_REDRAW | HSHELL_HIGHBIT` (0x8006) with the window in lParam; it becomes `ShellEvent::Attention`, credited to the end of the window's owner chain walked with `GW_OWNER`. Not `GetAncestor(GA_ROOTOWNER)`: it follows `GetParent`, which gives the owner of a `WS_POPUP` window only, so an owned overlapped dialog (a Windows Forms one on the bench) stood for itself. A flash of the window in front or of a Berth window is ignored.
- **Attention ends when its window comes to the front or is destroyed** (`IsWindow` false), never on a plain `HSHELL_REDRAW`: Windows sends that one for a title change, which an application makes as it flashes (« (3) Teams »). Leaving the list (cloaked, another virtual desktop) ends nothing. A flash for a window the dock does not list yet is kept, and the badge shows once the window is listed.
- **Visibility.** Any pending attention brings back a dock its « Masquer le dock » mode hides (a maximized window, « Fenêtre qui le touche », « Toujours »); before a fullscreen window only the pending prompt does, so that a chat flashing does not cover a film or a game. When attention ends the usual rule applies again: the dock hides unless the pointer revealed it from the bottom edge. With a dock on every screen, each dock follows the rule; a dock that shows only its screen's apps comes back for their windows and for the prompt (ADR 0020).
- **The badge** is a 10 px disc in the accent (`var(--at-coral)`, which follows « Couleur d'accent ») on the icon's top-right corner, 4 px outward, ringed with the card; it beats (scale 1 → 1.35 → 1, 1.1 s) only under full motion. Screen readers hear « demande votre attention ».

## Consequences

- Windows does not send `HSHELL_FLASH` for every `FlashWindowEx`: on the bench the first flash just after the window lost the foreground sent none, the next ones did. Applications flash repeatedly, so the badge still comes, a flash late at worst.
- Windows sends no `HSHELL_FLASH` for a window without a taskbar button: an owned dialog with `ShowInTaskbar` false flashed 8 times on the bench and the shell hook received nothing, so no badge. An owned dialog with its own button is credited to its main window.
- A fullscreen window passing behind another still counts as fullscreen until it is closed, minimized or stops covering the screen (`berth_core::bar::Fullscreen`), so a badge brings the dock back only then.
- A badge stays until its window comes in front, even after the application stopped flashing: the taskbar's orange button does the same.
- The interim window's class name is undocumented. If Windows changes it, the prompt drops out of the dock again, as before this ADR; the probe (`--prompt`) is the way to see it.
