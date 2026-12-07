//! Clicks on a notification icon, sent to the application that owns it as the shell would.
//!
//! The messages and their packing follow the `Shell_NotifyIcon` documentation; what is sent
//! for each click, and `AllowSetForegroundWindow` first, follow YASB and ManagedShell.
//! Source: <https://learn.microsoft.com/windows/win32/api/shellapi/ns-shellapi-notifyicondataw>

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::Shell::{NIN_SELECT, NOTIFYICON_VERSION, NOTIFYICON_VERSION_4};
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, GetWindowThreadProcessId, SendNotifyMessageW, WM_CONTEXTMENU,
    WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_RBUTTONDOWN, WM_RBUTTONUP,
};

use super::data::make_long;
use super::TrayClick;

/// Sends `click` at `at` to the icon `uid` of `window`, whose callback message is
/// `callback` and protocol `version`.
///
/// The owner may open a menu or a window: it is first allowed to take the foreground,
/// which Windows otherwise refuses to a process that did not get the last input.
/// `SendNotifyMessageW` never waits on the application.
/// Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-allowsetforegroundwindow>
pub(super) fn send(
    window: isize,
    uid: u32,
    callback: u32,
    version: u32,
    click: TrayClick,
    at: (i32, i32),
) {
    let hwnd = HWND(window as *mut _);
    let mut pid = 0u32;
    // SAFETY: `pid` is a valid out-pointer; a stale handle leaves it at 0.
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    if pid == 0 {
        return;
    }
    // SAFETY: plain integer argument.
    let _ = unsafe { AllowSetForegroundWindow(pid) };
    for message in click_messages(click, version) {
        let (wparam, lparam) = pack(version, uid, message, at);
        // SAFETY: integers only; posting to a window that is gone fails.
        let _ = unsafe { SendNotifyMessageW(hwnd, callback, WPARAM(wparam), LPARAM(lparam)) };
    }
}

/// The mouse messages one click sends, in order, for an icon of protocol `version`.
/// From version 3 on, the shell adds `NIN_SELECT` after a left click and
/// `WM_CONTEXTMENU` after a right one.
pub(super) fn click_messages(click: TrayClick, version: u32) -> Vec<u32> {
    let notices = version >= NOTIFYICON_VERSION;
    match click {
        TrayClick::Left if notices => vec![WM_LBUTTONDOWN, WM_LBUTTONUP, NIN_SELECT],
        TrayClick::Left => vec![WM_LBUTTONDOWN, WM_LBUTTONUP],
        TrayClick::Right if notices => vec![WM_RBUTTONDOWN, WM_RBUTTONUP, WM_CONTEXTMENU],
        TrayClick::Right => vec![WM_RBUTTONDOWN, WM_RBUTTONUP],
        TrayClick::Double => vec![WM_LBUTTONDBLCLK],
    }
}

/// `wParam` and `lParam` of the callback message `message` for icon `uid` of protocol
/// `version`, clicked at `at` (physical pixels).
///
/// Version 4: `wParam = MAKELONG(x, y)`, `lParam = MAKELONG(message, uid)`. Before:
/// `wParam = uid`, `lParam = message`. Both words are 16 bits wide, as the application
/// reads them back with `GET_X_LPARAM`, `LOWORD` and `HIWORD`.
pub(super) fn pack(version: u32, uid: u32, message: u32, at: (i32, i32)) -> (usize, isize) {
    if version >= NOTIFYICON_VERSION_4 {
        let point = make_long(at.0 as u16, at.1 as u16);
        let what = make_long(message as u16, uid as u16);
        (point as usize, what as isize)
    } else {
        (uid as usize, message as isize)
    }
}
