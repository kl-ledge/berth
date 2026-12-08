//! The window subclass of an app bar: it hands the system's notices to the bar's owner,
//! keeps the window on its pinned origin, and forwards what the system needs to keep app
//! bars in order. It decides no rectangle.

use std::rc::Rc;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Shell::{
    DefSubclassProc, ABM_ACTIVATE, ABM_REMOVE, ABM_WINDOWPOSCHANGED, ABN_FULLSCREENAPP,
    ABN_POSCHANGED,
};
use windows::Win32::UI::WindowsAndMessaging::{
    SWP_NOMOVE, WINDOWPOS, WM_ACTIVATE, WM_NCDESTROY, WM_WINDOWPOSCHANGED, WM_WINDOWPOSCHANGING,
};

use super::{app_bar_message, bar_data, geometry, unhook, AppBarNotice, Subclass};

/// Reads the callback message's notification code (`wParam`) and argument (`lParam`).
/// `ABN_STATECHANGE` and `ABN_WINDOWARRANGE` are of no use to Berth and give `None`.
/// Source: <https://learn.microsoft.com/windows/win32/shell/application-desktop-toolbars#appbar-notification-messages>
pub(super) fn decode_notice(code: usize, lparam: isize) -> Option<AppBarNotice> {
    match u32::try_from(code).ok()? {
        ABN_POSCHANGED => Some(AppBarNotice::PosChanged),
        ABN_FULLSCREENAPP => Some(AppBarNotice::FullscreenApp { open: lparam != 0 }),
        _ => None,
    }
}

/// # Safety
/// Installed by [`AppBar::register`]; Windows calls it on the window's thread with a
/// pointer from `Rc::into_raw` as `data`, whose strong count lasts while the subclass is
/// installed.
pub(super) unsafe extern "system" fn subclass_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _: usize,
    data: usize,
) -> LRESULT {
    let data = data as *const Subclass;
    // A count of our own for this call: `on_notice` may drop the bar, which removes the
    // subclass and releases its count, while this frame still reads the state.
    // SAFETY: see the function's contract above; the new count is released when `state`
    // goes out of scope.
    let state = unsafe {
        Rc::increment_strong_count(data);
        Rc::from_raw(data)
    };
    if msg == state.callback_message {
        if let Some(notice) = decode_notice(wparam.0, lparam.0) {
            (state.on_notice)(notice);
        }
        return LRESULT(0);
    }
    if msg == WM_WINDOWPOSCHANGING {
        // SAFETY: for this message `lParam` points to the WINDOWPOS of the coming change,
        // which the procedure may edit.
        // Source: <https://learn.microsoft.com/windows/win32/winmsg/wm-windowposchanging>
        let pos = unsafe { &mut *(lparam.0 as *mut WINDOWPOS) };
        let moves = !pos.flags.contains(SWP_NOMOVE);
        if let Some((x, y)) = geometry::pinned_origin(moves, state.origin.get()) {
            (pos.x, pos.y) = (x, y);
        }
    }
    // The system needs these two to keep autohide bars on the same edge in order.
    // Source: <https://learn.microsoft.com/windows/win32/shell/application-desktop-toolbars#appbar-size-and-position>
    let forward = match msg {
        WM_ACTIVATE => Some(ABM_ACTIVATE),
        WM_WINDOWPOSCHANGED => Some(ABM_WINDOWPOSCHANGED),
        WM_NCDESTROY => {
            // The subclass must go before the window does.
            // Source: <https://learn.microsoft.com/windows/win32/controls/subclassing-overview>
            unhook(hwnd, &state);
            Some(ABM_REMOVE)
        }
        _ => None,
    };
    if let Some(message) = forward {
        app_bar_message(message, &mut bar_data(hwnd, state.edge));
    }
    // SAFETY: forwards the arguments Windows gave us unchanged.
    unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
}
