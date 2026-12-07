//! Whether a click on one of Berth's windows activates it.
//!
//! A window with `WS_EX_NOACTIVATE` stays out of the foreground when clicked, so the
//! user's window keeps the keyboard; the top bar drops the style while a panel is open,
//! for the keyboard of its menus. This module never decides when.

use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_APPWINDOW, WS_EX_NOACTIVATE,
};

use crate::WindowHandle;

/// Adds `WS_EX_NOACTIVATE` to `window` (`no_activate == true`), also removing
/// `WS_EX_APPWINDOW`, or removes it.
///
/// The style only stops clicks from activating the window; showing it must still avoid
/// activation (see [`crate::show`]). Without `WS_EX_APPWINDOW`, an owned window stays out
/// of the taskbar and of Alt+Tab.
/// Source: <https://learn.microsoft.com/windows/win32/winmsg/extended-window-styles>
pub fn set_no_activate(window: WindowHandle, no_activate: bool) {
    let hwnd = window.hwnd();
    // SAFETY: style reads and writes on a window handle touch no memory of ours; a stale
    // handle fails, or affects whatever window now has this value.
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, no_activate_style(style, no_activate));
    }
}

/// Extended style with `WS_EX_NOACTIVATE` added (and `WS_EX_APPWINDOW` removed) or removed.
fn no_activate_style(style: isize, no_activate: bool) -> isize {
    let no_activate_bit = WS_EX_NOACTIVATE.0 as isize;
    if no_activate {
        (style | no_activate_bit) & !(WS_EX_APPWINDOW.0 as isize)
    } else {
        style & !no_activate_bit
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desktop_layer::tests::{destroy, test_window};
    use windows::Win32::UI::WindowsAndMessaging::WS_EX_TOPMOST;

    #[test]
    fn no_activate_style_drops_appwindow_and_keeps_the_rest() {
        let style = (WS_EX_APPWINDOW.0 | WS_EX_TOPMOST.0) as isize;
        assert_eq!(
            no_activate_style(style, true) as u32,
            WS_EX_TOPMOST.0 | WS_EX_NOACTIVATE.0
        );
        let style = (WS_EX_NOACTIVATE.0 | WS_EX_TOPMOST.0) as isize;
        assert_eq!(no_activate_style(style, false) as u32, WS_EX_TOPMOST.0);
    }

    #[test]
    fn set_no_activate_adds_then_removes_the_style() {
        let window = test_window(WS_EX_APPWINDOW.0, (0, 0, 10, 10));
        set_no_activate(window, true);
        // SAFETY: reads a style of a live window.
        let on = unsafe { GetWindowLongPtrW(window.hwnd(), GWL_EXSTYLE) } as u32;
        set_no_activate(window, false);
        // SAFETY: as above.
        let off = unsafe { GetWindowLongPtrW(window.hwnd(), GWL_EXSTYLE) } as u32;
        destroy(window);
        assert_eq!(
            on & (WS_EX_NOACTIVATE.0 | WS_EX_APPWINDOW.0),
            WS_EX_NOACTIVATE.0
        );
        assert_eq!(off & WS_EX_NOACTIVATE.0, 0);
    }
}
