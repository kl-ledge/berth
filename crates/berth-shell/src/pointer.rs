//! What the mouse does now: which button is held, and which window is under the pointer.
//!
//! It reads the state Windows keeps; it hooks nothing.

use windows::Win32::Foundation::POINT;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_LBUTTON, VK_MBUTTON, VK_RBUTTON,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetAncestor, GetCursorPos, GetSystemMetrics, WindowFromPoint, GA_ROOT, SM_SWAPBUTTON,
};

use crate::WindowHandle;

/// A mouse button by its role, whichever side the user gave it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    /// The one that clicks and drags.
    Primary,
    /// The wheel.
    Middle,
    /// The one that opens context menus.
    Secondary,
}

/// Whether `button` is held now, swapped buttons honoured.
///
/// GetAsyncKeyState reads the physical buttons: with the buttons swapped, the primary one
/// is `VK_RBUTTON`. The most significant bit means "down".
/// Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-getasynckeystate>
/// `SM_SWAPBUTTON` is nonzero when the meanings of the left and right buttons are swapped.
/// Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-getsystemmetrics>
pub fn button_down(button: Button) -> bool {
    // SAFETY: both calls take integers only.
    unsafe {
        let swapped = GetSystemMetrics(SM_SWAPBUTTON) != 0;
        let key = match button {
            Button::Middle => VK_MBUTTON,
            _ if swapped != (button == Button::Secondary) => VK_RBUTTON,
            _ => VK_LBUTTON,
        };
        GetAsyncKeyState(i32::from(key.0)) < 0
    }
}

/// Whether `window` is the top-level window the pointer is on: `false` where another window
/// covers it, unlike [`crate::under_pointer`], and for a stale handle.
///
/// `WindowFromPoint` may ask the window under the pointer, of any application, what it has
/// there (`WM_NCHITTEST`) and wait for the answer: not for the main thread, nor under a lock.
/// Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-windowfrompoint>
pub fn pointer_over(window: WindowHandle) -> bool {
    let mut point = POINT::default();
    // SAFETY: `point` is a valid out-pointer owned by this frame; the other calls take values.
    let root = unsafe {
        if GetCursorPos(&mut point).is_err() {
            return false;
        }
        // The view's own window is a child of the tile, in another process.
        GetAncestor(WindowFromPoint(point), GA_ROOT)
    };
    !root.is_invalid() && root == window.hwnd()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desktop_layer::tests::{destroy, test_window};

    #[test]
    fn a_stale_handle_is_not_under_the_pointer() {
        assert!(!pointer_over(WindowHandle(0)));
    }

    #[test]
    fn a_hidden_window_is_not_under_the_pointer() {
        let (x, y) = crate::cursor_position();
        let window = test_window(0, (x - 50, y - 50, 100, 100));
        assert!(!pointer_over(window));
        destroy(window);
    }
}
