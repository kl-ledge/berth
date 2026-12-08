# 0005 — Top bar: app bars and the native taskbar

Status: app bars (lot 2 task 4) and the native taskbar (lot 2 task 5) written; neither bench has been run yet. The section « The status group opens Settings pages » is superseded by ADR 0008.

## Context

Berth's top bar must hold space the way the Windows taskbar does: a maximized window stops below it, on every screen. Windows offers one documented way for a third-party window to reserve screen space: register it as an application desktop toolbar ("app bar") with `SHAppBarMessage`. A hand-made work area (`SystemParametersInfo(SPI_SETWORKAREA)`) applies to the primary screen only, and Explorer rewrites it whenever it recomputes its own bars.

Sources: Microsoft Learn, « Using Application Desktop Toolbars » (<https://learn.microsoft.com/windows/win32/shell/application-desktop-toolbars>), and for the technique only (no code copied, `CLAUDE.md` rule 10), ManagedShell `AppBarManager.cs`, YASB and Seelen UI.

## Decision — app bars (`berth-shell::appbar`)

- Each bar window is registered on the top edge (`ABE_TOP`) with `ABM_NEW`. Its callback message is `RegisterWindowMessageW("BerthAppBar")`.
- `AppBar::set_rect(rect)`:
  1. `ABM_QUERYPOS` with the wanted rectangle;
  2. the requested height is put back below the returned top, because the system adjusts "purely by rectangle subtraction" and does not keep the size;
  3. `ABM_SETPOS`;
  4. the window is placed on the rectangle that `ABM_SETPOS` returned, which `set_rect` also returns.
- The window is subclassed (`SetWindowSubclass`) on its own thread:
  - the callback message gives `AppBarNotice::PosChanged` (`ABN_POSCHANGED`, `wParam` 1) or `FullscreenApp { open }` (`ABN_FULLSCREENAPP`, `wParam` 2, `lParam` non-zero when a fullscreen application opens); `ABN_STATECHANGE` and `ABN_WINDOWARRANGE` are dropped;
  - `WM_ACTIVATE` sends `ABM_ACTIVATE` and `WM_WINDOWPOSCHANGED` sends `ABM_WINDOWPOSCHANGED`, as the documentation requires;
  - `WM_NCDESTROY` sends `ABM_REMOVE` and removes the subclass, so that a bar window destroyed before its `AppBar` does not keep its reserve.
- Dropping the `AppBar` sends `ABM_REMOVE`, then removes the subclass. `AppBar::reregister` sends `ABM_REMOVE` then `ABM_NEW`, for after an Explorer restart; the caller then calls `set_rect` again (or `reserve`, for a window placed apart from its strip).
- Origin pin (both edges). Windows moves an app bar window out of the space it reserves: a top bar on its first show and when its own reservation grows (lot 2 acceptance run: y = 40, then y = 60), the bottom dock on its first show (lot 3 bench: placed at y = 2075, found at y = 1990). `AppBar::place(rect)` moves the window (twice, for `WM_DPICHANGED`) and records its origin; on every later `WM_WINDOWPOSCHANGING` that moves the window, the subclass puts that origin back, while the size may change (a bar's panel). `set_rect` is `reserve` then `place` on the granted rectangle; the dock, narrower than its strip, calls `reserve` and `place` apart, on its rest or hover rectangle. Bars and the dock are also placed again right after being shown.
- `AppBar` is neither `Send` nor `Sync`: a subclass cannot be installed or removed from another thread (<https://learn.microsoft.com/windows/win32/controls/subclassing-overview>). Every call happens on the bar window's thread.
- Rectangles are in physical pixels. ManagedShell, YASB and Seelen UI do this, but no documentation says so. The bench below must confirm it on both screens.
- The bar window does not get `WS_EX_TOOLWINDOW`. ManagedShell reports that this style stops `WM_DPICHANGED` on Windows 11. Task 10 keeps the bar out of Alt+Tab another way.
- The height is `round(32 × screen scale × bar_pct / 100)` (`berth-core::bar::bar_height`). At 100 % that is 40 px on the primary screen (3840 × 2160 at 125 %) and 48 px on the portrait screen (2160 × 3840 at 150 %, at x = −2160).

## Bench (task 4, step 3)

Baseline read before any app bar (`bt mon`, read only, 2026-12-06), with the native taskbar visible:

```
\\.\DISPLAY2 bornes [0,0 3840x2160] travail [0,0 3840x2100] principal=True
\\.\DISPLAY1 bornes [-2160,0 2160x3840] travail [-2160,0 2160x3768] principal=False
```

Scenario:

1. `tools/win/berth-win cargo run -p berth-shell --example probe -- --appbar`, then `bt mon`.
   - Expected: on the primary screen, work area at y = 40 (`travail [0,40 3840x2060]`); on the portrait screen, at y = 48 (`travail [-2160,48 2160x3720]`). The probe prints the granted rectangles `(0, 0, 3840, 40)` and `(-2160, 0, 2160, 48)`, and `bt wins probe` shows the two windows at `[0,0 3840x40]` and `[-2160,0 2160x48]`.
   - Measured: measured with Berth itself rather than the probe, at the lot 2 acceptance run (`docs/recette/lot-2.md`, line 1): work areas `[0,40 3840x2120]` and `[-2160,48 2160x3792]`, bars at `[0,0 3840x40]` and `[-2160,0 2160x48]`. No screen returned logical pixels.
   - If one screen returns a scaled rectangle (logical pixels), record it here and convert with that screen's scale in `set_rect`.
2. Open Notepad and move it to each screen in turn. On each: `bt maximize <hwnd>`, `bt wins notepad`, then `bt close <hwnd>` at the end.
   - Expected: the DWM frame (`cadre`) of the maximized Notepad starts at y = 40 on the primary screen and at y = 48 on the portrait screen.
   - Measured: not measured with Notepad. The owner's window, sized to the work area, started at y = 40 on the primary screen; the portrait screen was not looked at with a maximized window.
3. Let the probe end (30 s; it drops each `AppBar`, so `ABM_REMOVE`), then `bt mon` again.
   - Expected: the work areas return to the baseline above.
   - Measured: the work areas return to the baseline when Berth quits, is killed (the guard) or is restored (recette lines 30 to 32).
4. Notices printed by the probe during steps 1 to 3 (`PosChanged` when the other bar registers or leaves; `FullscreenApp` only if a fullscreen application opens).
   - Measured: `PosChanged` arrives when a menu opens or closes and after an Explorer restart; each is followed by a short burst of `set_rect`, then nothing (recette lines 3 and 15). `FullscreenApp` arrives for F11 in Edge and a fullscreen video (lines 12 and 13).

## Decision — the native taskbar (`berth-shell::taskbar`)

Sources, for the technique only: Seelen UI `taskbar/application` and ManagedShell `ExplorerHelper.cs`. Neither documents why each step is needed; the bench below measures what we rely on.

- **Which windows.** `EnumWindows`, classes `Shell_TrayWnd` (primary) and `Shell_SecondaryTrayWnd` (other screens), owned by another process: Berth's own notification-area window registers `Shell_TrayWnd` too and must never be hidden or shown by this code. The list is made again at every pass, because Explorer recreates its windows when it restarts.
- **Hiding** (`NativeTaskbar::hide`, which also returns whether auto-hide was already on):
  1. `ABM_GETSTATE`; if `ABS_AUTOHIDE` is off, `ABM_SETSTATE(ABS_AUTOHIDE)` once, on the primary taskbar. The state is shared by every taskbar. Without it a hidden taskbar may keep its reserved space; this is not documented, and the bench checks the work area.
  2. If a taskbar has the focus, it goes to `GetShellWindow()`: Explorer keeps a focused taskbar visible.
  3. `ShowWindowAsync(SW_HIDE)` on every visible taskbar. The asynchronous call never waits on Explorer's thread.
- **Hiding again** (target: visible less than one second each time). A thread of its own (`taskbar/watch.rs`):
  - a WinEvent hook on `EVENT_OBJECT_SHOW` (out of context, skipping this process), filtered on `OBJID_WINDOW` and the two classes, hides at once. SHOW and not CREATE: Seelen UI notes that changing a taskbar while Explorer creates it can crash Explorer;
  - each show restarts a series of checks, the pauses between them being 0, 50 ms nine times, 250, 500, 1000 and 2000 ms (checks at 0, 50 … 450, 700, 1200, 2200 and 4200 ms), because Explorer may show the taskbar again just after it was hidden;
  - a 500 ms sweep catches what the hook would miss;
  - `NativeTaskbar::hide_again`, for `ShellEvent::ExplorerRestarted`, turns auto-hide on again if the new Explorer lacks it, hides, and restarts the checks.
  Each re-hide is logged (`taskbar: hid N bar(s) …, X ms after the last show event`).
- **Giving back** (`restore_native_taskbar(autohide)`, also run when `NativeTaskbar` is dropped): `ABM_SETSTATE` to the original state (`ABS_AUTOHIDE` or `ABS_ALWAYSONTOP`), then `ShowWindowAsync(SW_SHOWNORMAL)` on every taskbar. Seelen UI does not restore the original state; Berth does, because turning auto-hide on is Berth's change.
- **Guard actions** (`RestoreAction`, ADR 0003), serialized `{ "action": "showNativeTaskbar", "autohide": false }`, `{ "action": "removeAppBars", "windows": [ … ] }`, `{ "action": "rebroadcastTaskbarCreated" }`:
  - `ShowNativeTaskbar { autohide }` runs `restore_native_taskbar`;
  - `RemoveAppBars { windows }` sends `ABM_REMOVE` for each registered bar window: a bar window destroyed with its process may otherwise keep its reserved space (the bench checks it);
  - `RebroadcastTaskbarCreated` sends `SendNotifyMessageW(HWND_BROADCAST, TaskbarCreated)`, so that applications give their notification icons back to Explorer.
  The same list may be applied twice (by the next start and by the crashed run's guard), so each action is safe to repeat: showing a shown taskbar and setting the state it already has change nothing, `ABM_REMOVE` of a window the system no longer lists does nothing, and applications that get `TaskbarCreated` twice add an icon they already have.
- **`berth.exe --restore`** exits before Tauri starts. It is the benches' stop command and the owner's last resort. It applies and removes the marker of a Berth that no longer runs (ADR 0003), which holds the auto-hide state from before Berth, and also the marker of an owner Windows will not report on (access denied): every action is idempotent, and refusing would leave the taskbar hidden. Without any marker it applies `ShowNativeTaskbar { autohide: false }` then `RebroadcastTaskbarCreated`, assuming auto-hide was off, which is the owner's setting (`bt taskbars`, 2026-12-06: `masquage automatique=False`). While a Berth known to run owns the marker it does nothing and logs it: that Berth would hide the taskbar again, and showing every `Shell_TrayWnd` would also show that Berth's tray window. Stop Berth first (`taskkill`), then run it.

## Bench (task 5, step 4)

Baseline read before any hiding (`bt taskbars`, read only, 2026-12-06):

```
masquage automatique=False
0x1c0c0a pid 11720 [-2160,3768 2160x72] … vis=True top=True … classe=Shell_SecondaryTrayWnd
0x10148 pid 11720 [0,2100 3840x60] … vis=True top=True … classe=Shell_TrayWnd
```

Scenario (the probe and `bt` move nothing by themselves, but steps 3 and 4 press keys: warn the owner first):

1. `bt taskbars` before: note visibility and auto-hide (above).
2. `tools/win/berth-win cargo run -p berth-shell --example probe -- --hide-taskbar`; then `bt taskbars` and `bt mon`.
   - Expected: `vis=False` on both taskbars; on the primary screen the work area equals the bounds (`travail [0,0 3840x2160]`, no 60 px reserve at the bottom), and likewise on the portrait screen.
   - Measured: with Berth running, `vis=False` on both taskbars and no 60 px reserve at the bottom: work areas `[0,40 3840x2120]` and `[-2160,48 2160x3792]` (recette line 1).
3. During `bt watchbar 20`: `bt key 5B` (Start), wait 2 s, `bt key 1B`; Win+D twice (`bt key 5B 44`); F11 in an Edge window opened for the test.
   - Expected: `plus longue` under 1000 ms; each appearance in the probe's output with its delay.
   - Measured: re-hidden in 10 to 30 ms after each appearance, Win+D included (recette line 10); F11 in Edge (line 12). The Start menu was not pressed at the acceptance run.
4. Whether the Start menu opens; then Win+A and Win+N, each opened then closed by Escape after `bt fg`. These are unverified facts of the spec and the research.
   - Measured: Win+A opens Quick Settings, at the bottom of the screen, far from the bar (owner's observation; decision 5 below). The Start menu and Win+N were not measured.
5. Probe ends (60 s): `bt taskbars` → back to the baseline, auto-hide included.
   - Measured: back to the baseline, auto-hide off, after « Quitter Berth » (recette line 30).
6. `probe --hide-taskbar`, then `taskkill /F` of the probe, then `berth.exe --restore` → taskbar back, auto-hide off.
   - Measured: with the installed Berth: `taskkill /F` → the guard restores (line 31); `berth.exe --restore` with no marker → taskbar shown, auto-hide off (line 32).

### The status group opens Settings pages (owner's decision, 2026-12-07)

> Superseded by ADR 0008 (lot 4): the status group is now one button that opens the control center; `open_status_settings` and `SettingsPage::Battery` are gone. The control center's links « Mélangeur de volume » and « Paramètres du son » still open the Windows pages (`ms-settings:apps-volume`, `ms-settings:sound`), and its Réseau chip opens `ms-settings:network-status`. The text below is kept as the record of lot 2.

Until task 12's bench, the status group pressed Win+A for Windows' Quick Settings. At the lot 2 acceptance run (2026-12-07), with every native taskbar hidden, Win+A did open them, but at the bottom of the screen, where the hidden taskbar would be, far from the bar at the top. The owner chose (decision 5 of lot 2): until lot 4's control center, each pictogram of the status group is its own button and opens its Windows Settings page through the shell, without any key sent:

- volume → `ms-settings:sound`;
- network → `ms-settings:network-status`;
- battery, when shown → `ms-settings:batterysaver`.

`berth_shell::open_settings_page(SettingsPage)` calls `ShellExecuteW("open", uri)` and logs a refusal; the command `open_status_settings(target)` takes `"sound"`, `"network"` or `"battery"` and rejects anything else by deserialisation. The Win+A path is removed. Scenario: click each pictogram of the bar (`bt click`), `bt wins SystemSettings` shows the Settings window on the right page (capture), then close it.

Not covered by a bench yet: `RemoveAppBars` after a killed process (task 10 writes it), and the guard applying the taskbar actions after a crash (task 10 writes them into the marker).

## Consequences

- Task 10 creates one `AppBar` per bar window, on the thread that owns the window (Tauri's main thread). Because the value is not `Send`, it cannot sit in Tauri's managed state as is.
- Task 10 calls `set_rect` only when the wanted rectangle changes (plan Review Focus 3). Reserving space changes the work area, which fires `DisplaysChanged`; without that rule, the bar would be placed again in a loop.
- The guard sends `ABM_REMOVE` for every registered bar window when Berth dies, since the process can no longer do it; task 10 writes `RemoveAppBars { windows }` into the marker each time its bars change.
- Task 10 hides the taskbar with `NativeTaskbar::hide`, writes `ShowNativeTaskbar { autohide }` with the returned state, and calls `hide_again` on `ExplorerRestarted`. A `RebroadcastTaskbarCreated` sent while Berth runs (the guard of an older run, or `--restore` meeting a marker it cannot read) is not taken for an Explorer restart: `explorer::is_restart` compares Explorer's taskbar handle before and after the broadcast, and it has not changed. A taskbar that broadcast's sender shows again is hidden by the taskbar watch.
- `RemoveAppBars` names windows by raw handle. If a handle value was reused by another program's app bar after Berth's window died, that bar is removed too; the window is short-lived between a crash and the guard's run, so this is accepted.
- `SHAppBarMessage` is synchronous and takes no timeout: it is the one exception to the rule that a call into another application never waits without a bound. Explorer answers it, so a hung Explorer blocks the calling thread until Explorer answers or dies. The callers are the main thread (`AppBar` register, `set_rect`, remove, on Tauri's thread), the taskbar watch thread (`ABM_GETSTATE`/`ABM_SETSTATE` on a re-hide or an Explorer restart), the guard process and `--restore` (`ABM_SETSTATE`, `ABM_REMOVE`), and the event listener's thread at the session's end (the clean exit). No core lock is held across these calls, so a stall freezes that thread's work (bars, re-hiding, the exit) without deadlocking the rest; Windows ends a session-end handler that does not return in time. There is no asynchronous form of the call; moving it to a worker would only move the wait. While the tray spy is up, Berth's own calls do not go through `SHAppBarMessage` but are sent to Explorer with `SendMessageTimeoutW` (1000 ms, `SMTO_ABORTIFHUNG`), see ADR 0006: those are bounded.
- A check of the watch that hides a taskbar also turns auto-hide back on when it is off: quitting Berth and starting it again at once lets the old run turn auto-hide off after the new run hid the taskbar, and a hidden taskbar without auto-hide keeps its reserved strip. The state from before Berth stays in the marker.
- Turning auto-hide on is a session-wide change Windows keeps in the registry. A Berth killed without its guard leaves it on until the next start or `--restore`.
- An `AppBar` may be dropped from inside its own notice callback, for example when task 10 clears a bar on `PosChanged`. The subclass state is an `Rc`. The installed subclass owns one strong count, released when the subclass is removed (on drop or on `WM_NCDESTROY`). The subclass procedure takes another count for the length of each call.
