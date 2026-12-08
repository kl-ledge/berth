# 0006 — Notification area through a `Shell_TrayWnd` spy window

Status: written (lot 2 task 6); the bench has not been run yet.

## Context

Berth's top bar shows the notification icons ("tray") itself, while the native taskbar is hidden (ADR 0005). Windows offers no API that lists another application's notification icons. Applications register them with `Shell_NotifyIcon`, which looks up the window of class `Shell_TrayWnd` and sends it the icon as `WM_COPYDATA`. The only way to receive icons is to be that window, or a window found before it.

The lot 1 trial (`berth-trial`, read, not copied) measured that a spy window of that class, after a `TaskbarCreated` broadcast, receives about 18 icons with their images.

Sources, technique only (no code copied, `CLAUDE.md` rule 10): Zebar `crates/systray-util`, YASB `systray_monitor.py`, ManagedShell `TrayService.cs`. The payload layouts are undocumented; these three projects agree on them.

## Decision

- **The spy** (`berth-shell::tray`, a thread of its own, `berth-shell-tray`):
  - a window of class `Shell_TrayWnd` registered in Berth's process, extended styles `WS_EX_TOOLWINDOW | WS_EX_TOPMOST`, never shown, empty title;
  - a 100 ms timer puts it back at `HWND_TOPMOST` (`SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE`), so that the `FindWindow("Shell_TrayWnd")` of applications, which follows the z-order, finds it before Explorer's;
  - at start, `SendNotifyMessageW(HWND_BROADCAST, TaskbarCreated)`, so that every application sends its icons again;
  - on drop (`TrayHost`), the window is destroyed and `TaskbarCreated` is broadcast again, so that the applications give their icons to Explorer alone.
  - The thread joins the MTA: icons are encoded as PNG by WinRT (`Windows.Graphics.Imaging`) on it.
- **`WM_COPYDATA`, by `dwData`** (`tray/data.rs`, pure, tested on byte buffers):
  - `1` = `Shell_NotifyIcon`. The payload is `dwSignature` (`0x34753423`), `dwMessage` (`NIM_*`), then a `NOTIFYICONDATAW` whose handles (`hWnd`, `hIcon`, `hBalloonIcon`) are 32 bits wide even in a 64-bit process. It is read byte by byte at fixed offsets, from a buffer of at least 960 bytes (up to the end of `guidItem`), never transmuted. Handles are sign-extended, as Windows does for handles shared by 32- and 64-bit processes.
    - `NIM_ADD`, `NIM_MODIFY` and `NIM_SETVERSION` give `TrayEvent::Upsert`; `NIM_DELETE` gives `Remove` (only for a known icon); `NIM_SETFOCUS` and unknown messages give nothing.
    - A field counts only when its flag is set: `NIF_MESSAGE`, `NIF_ICON`, `NIF_TIP` (carriage returns removed), `NIF_GUID`, `NIF_STATE` (`NIS_HIDDEN`, only when the state mask holds it, gives `visible = false`). Fields left out keep the value the icon had. The version (`NIM_SETVERSION`) counts when it is between 1 and 4.
    - An icon is named by `(hWnd, uID)` (`TrayIconId`). The executable path is read once, when an icon is first seen (`GetWindowThreadProcessId`, `QueryFullProcessImageNameW`).
    - The image is read while the application waits for the answer, so its icon handle is still valid: `GetIconInfo`, `GetDIBits` in 32-bit top-down rows for the colour and the mask, BGR to RGB, alpha from the mask when every alpha is zero, PNG through WIC (`image.rs`, shared with the media cover). Monochrome icons (no colour bitmap) and icons over 256 px give no image.
  - `3` = icon position (`NIN_POPUPOPEN` placement). The spy has no icon rectangle: it answers a square of 16 px × the scale of the screen under the cursor, centred on the cursor, top-left for message 1 and bottom-right for message 2, packed `MAKELONG(x, y)`, as YASB does. Not passed on.
  - `0` = `SHAppBarMessage` (see below) and any other value: passed on unchanged.
- **Passing on to Explorer** (`tray/relay.rs`):
  - Explorer's own tray is the first `Shell_TrayWnd` found by `FindWindowExW` that does not belong to Berth's process.
  - `WM_COPYDATA` goes on synchronously with `SendMessageTimeoutW(SMTO_ABORTIFHUNG, 1000 ms)`, with the `wParam` and `COPYDATASTRUCT` received; the system copies the data again into Explorer's process. Explorer's answer is returned unchanged. With no Explorer tray, or no answer in time (logged `tray: Explorer did not answer …`), the spy answers 1 for an icon call (it holds the icon) and 0 for anything else.
  - Messages from `WM_USER` up are passed on with `PostMessageW`, except `TaskbarCreated`: every top-level window gets that broadcast, the spy included, and Explorer must not receive its own announcement back.
  - The icon is read before the message goes to Explorer, and reported after Explorer answered.
  - So the native taskbar keeps its icons while the spy runs, and has them when it is given back.
- **App bar messages through the spy.** `SHAppBarMessage` also looks up a `Shell_TrayWnd` window and sends it `WM_COPYDATA` with `dwData` 0. While the spy exists, the app bar calls of other applications, and Berth's own (task 4's `ABM_NEW`, `ABM_QUERYPOS`, `ABM_SETPOS`, `ABM_REMOVE`; task 5's `ABM_GETSTATE`, `ABM_SETSTATE`), may reach the spy instead of Explorer. They take the `Forward` path: passed on synchronously, Explorer's result returned unchanged, at most 1000 ms of waiting if Explorer hangs. The decision (`CopyData::of(0) == Forward`) is tested purely.
  - Another process's calls: the payload (64 bytes: an `APPBARDATA` with a 32-bit `hWnd`, `dwMessage`, a 64-bit shared memory handle, a process id) carries a handle that `SHAppBarMessage` made *for the process of the window it found*, the spy's, and that process's id; Explorer opens it there, so forwarding the bytes unchanged works (bench: `probe --tray` and `probe --appbar` in two processes reserve 40 and 48 px).
  - Berth's own calls do **not** survive the forward (lot 2 bench, finding B4). When the window found belongs to the calling process, `SHAppBarMessage` puts a pointer into the caller in place of the handle (measured: a value like `0x15BEE2FC0A0` pointing at the mapped block). Explorer cannot open it: it answers 1 to `ABM_QUERYPOS` and `ABM_SETPOS` but reserves nothing, so the work areas stayed full screen. So while Berth's process owns a `Shell_TrayWnd` (`explorer::own_tray_exists`), Berth's app bar calls (`appbar::app_bar_message`, used by `AppBar` and the native taskbar code) build that payload themselves and send it to Explorer's own taskbar, with the rect in memory made by `SHAllocShared` for Explorer's process and read back with `SHLockShared`, as `SHAppBarMessage` does for another process. If Explorer does not answer within 1000 ms, the request is not cancelled and Explorer may still open the handle later, so the shared rect is deliberately leaked (never read nor freed: a freed, reused handle would let Explorer write into unrelated memory), the call returns 0 and the caller keeps the asked rect. Without the spy (the guard, a probe), `SHAppBarMessage` is called as before. The packing is tested on the bytes captured on the bench.
- **Clicks** (`TrayHost::click`, `tray/click.rs`): `AllowSetForegroundWindow(pid)` first (the application may open a menu or a window), then `SendNotifyMessageW(hWnd, uCallbackMessage, …)` per message, which never waits on the application.
  - Version 4: `wParam = MAKELONG(x, y)`, `lParam = MAKELONG(message, uID)`. Before version 4: `wParam = uID`, `lParam = message`.
  - Left: `WM_LBUTTONDOWN`, `WM_LBUTTONUP`, then `NIN_SELECT` from version 3. Right: `WM_RBUTTONDOWN`, `WM_RBUTTONUP`, then `WM_CONTEXTMENU` from version 3. Double: `WM_LBUTTONDBLCLK`.
  - An icon that never gave `NIF_MESSAGE` cannot be clicked; the request is logged and dropped.
- **Re-entry.** While the spy waits on Explorer, its thread still serves the messages sent to it, so the window procedure may run again inside itself. No `RefCell` borrow is held across the forward or the event callback.
- **`TrayHost::recollect`** makes the spy window again, then broadcasts `TaskbarCreated`, and logs `tray: icons asked for again, spy is (not) the first Shell_TrayWnd`. 5 s later it drops the icons no application sent since the restart (`TrayHost::mark_restart`, called at once on `ExplorerRestarted`) and logs `tray: after the restart, N icon(s) gone […], M kept without answering Berth […]`.
  - It no longer forgets every icon first. Integration bench 2 lost one hidden icon of 12 at the first restart, and for good: its application answered Explorer's own `TaskbarCreated` (it was in the list at 5 s) but not Berth's broadcast, so a forget-all removed it. An icon sent at any time since the restart now counts as alive (`berth-core::bar::restart::Sweep`).
  - After an Explorer restart the app asks only once Explorer has left its new taskbar alone for 2 s (`NativeTaskbar::since_last_show`), at the latest after 15 s (`tray::recollect_due`). The integration bench found the first version, a fixed 1 s wait, lost 13 icons of 17 for good: Explorer was still showing its new taskbar (134 log lines over 6 s, the last one after the broadcast), and the applications' answers went to Explorer's window instead of the spy. Nothing asked again afterwards.
  - A new window is put above every other topmost window, Explorer's new taskbar included, so it is the first `Shell_TrayWnd` at the broadcast; the 100 ms timer only puts it back afterwards.
  - While a sweep is under way, each icon call is one log line (`tray: restart call …`), at most 200 per sweep. The rules themselves are pure, in `berth-core::bar::restart`. The shell measures windows, process ids and its own clock, and writes the log.
  - Every 60 s, icons whose owner window is gone are dropped (`stale`, `IsWindow`), unless a sweep is active — the sweep's own `gone` list uses that same function. A killed application no longer waits for the next Explorer restart to leave the list.
  - Every call for a known icon reads the owner process id (`GetWindowThreadProcessId`, no `OpenProcess`). A different process under the same window handle drops the old entry. An unreadable owner never does.
  - An icon re-added with a callback before the restart was seen is held out only when that add is at most 3 s old (`EARLY_WINDOW_MS`) and a silent twin of the same identity is older than the add. A clickable icon that has been listed for longer stays.
  - One second ask, for a listed icon known at the restart that its application removed or hid during the sweep and did not send again. The B0 trace (`docs/recette/tray-restart-12.md`) showed `msrdc.exe` (« Bureau à distance ») sending `NIM_DELETE` after Berth's broadcast and never `NIM_ADD`, while the other applications remove then add within 50 ms. Such an icon stays listed (its `NIM_DELETE` is passed on to Explorer but does not remove Berth's entry; a hidden one stays hidden). When the sweep ends, those whose owner window lives get the registered `TaskbarCreated` posted to that window only, not broadcast (the others already answered), and the log says `tray: asked for again a second time […]`; a gone owner window drops the icon at once. 5 s later a final check drops the icons still not sent (`tray: after asking a second time, not sent again, dropped […]`). There is no third ask and no sweep after it; calls in that stretch are traced as `AfterAskingAgain`. A new restart during the final check carries those icons into its own sweep. The decisions are `Sweep::left`, `Sweep::finish` (`Swept::retry`) and `Sweep::finish_retry` in `berth-core`.

## Bench (task 6, step 4)

Not run: the spy is a desktop effect (every application sends its icons to it). The owner runs it, warned first.

1. Native taskbar visible (`bt taskbars`: `vis=True`). `tools/win/berth-win cargo run -p berth-shell --example probe -- --tray`.
   - Expected: about as many icons as the trial (≈ 18), each with a PNG size; images in `%TEMP%\berth-trial\test\tray\`.
   - Read three of the PNGs with the Read tool: readable, transparent background.
   - Measured: « à mesurer ».
2. `probe --tray --click discord right`, then `bt fg` within the 5 s the probe waits.
   - Expected: the foreground window is Discord's menu. Close it with `bt key 1B` (Escape).
   - Measured: « à mesurer ».
3. During and after step 1: `bt shot tray 3200 2100 640 60` (the right end of the native taskbar on the primary screen).
   - Expected: the native notification area keeps its icons during and after the probe.
   - Measured: « à mesurer ».
4. App bars through the spy: start `probe --tray`, and within its 10 s start `probe --appbar`; then `bt mon` while both run.
   - Expected: the work areas of ADR 0005 step 1 (`travail [0,40 3840x2060]`, `[-2160,48 2160x3720]`); the run log has no `tray: Explorer did not answer` line.
   - Measured: « à mesurer ».

Not covered by this bench: an Explorer restart while the spy runs (integration bench, scenario C3), and a hung Explorer (covered only by the unit test `forward_never_waits_more_than_the_timeout`, on a test window).

## Consequences

- While Berth runs, every application's notification and app bar calls pass through Berth's tray thread. If that thread stalls, applications wait up to their own `SendMessage` timeout. The thread does nothing slow besides reading and encoding one icon per call and waiting at most 1000 ms on Explorer.
- Explorer never loses an icon while Berth runs, so giving the taskbar back (`--restore`, the guard) needs no replay; the `TaskbarCreated` broadcast on drop and the guard's `RebroadcastTaskbarCreated` (ADR 0005) cover a spy that died with Berth.
- The start and stop broadcasts reach Berth's own event listener as `ShellEvent::ExplorerRestarted`. Task 10 must expect one such event right after `TrayHost::spawn` (re-registering the app bars and hiding the taskbar again is harmless, but should not loop).
- A low-integrity application cannot send `WM_COPYDATA` to the spy (UIPI); the window does not call `ChangeWindowMessageFilterEx`. Such icons still reach Explorer only if the application finds Explorer's window. Not seen in the trial.
- Every message at `WM_USER` and above, except `TaskbarCreated`, is forwarded to Explorer's taskbar by `PostMessage` (`tray/data.rs`, `forwards_posted`), never by `SendMessage`, so the spy never waits on Explorer inside an application's call. A sender that *sends* such a message therefore gets 0, not Explorer's answer. No application of the bench relied on the answer; one that does would misbehave while Berth runs.
- The app pins and orders icons by a `TrayKey`: the GUID when the icon has one, otherwise the executable path and `uID`. Two instances of the same executable that use the same `uID` without a GUID share one key: pinning one pins both, and they sort together.
- Icons are named by `(hWnd, uID)`; an application that identifies its icon by GUID alone, changing window, would appear twice until it deletes the old one.
- `TrayIconId.window` is a raw handle, valid only while the application's window lives.
- The app (task 12, `apps/berth/src-tauri/src/tray.rs`) keeps the callback to a channel send: it runs inside the application's `WM_COPYDATA`, so taking the core lock there, or touching an app bar (`SHAppBarMessage` reaches this same thread), could block the application or deadlock. A worker thread applies the events and takes the core lock.
