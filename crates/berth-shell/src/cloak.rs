//! Cloaking: a window on screen for Windows and for itself, which the user does not see.

use windows::core::BOOL;
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_CLOAK};

use crate::WindowHandle;

/// Cloaks `window`, or takes the cloak off. DWM still composes a cloaked window, so that one
/// shown cloaked draws its first frame unseen. A window of this process only.
///
/// # Errors
///
/// Returns the `DwmSetWindowAttribute` failure.
/// Source: <https://learn.microsoft.com/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute>
pub fn set_cloaked(window: WindowHandle, on: bool) -> windows::core::Result<()> {
    let on = BOOL::from(on);
    // SAFETY: DWM reads a BOOL, of the size passed, from a value that lives for the call.
    unsafe {
        DwmSetWindowAttribute(
            window.hwnd(),
            DWMWA_CLOAK,
            (&raw const on).cast(),
            std::mem::size_of_val(&on) as u32,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desktop_layer::tests::test_window;
    use crate::task_windows::is_cloaked;
    use windows::Win32::UI::WindowsAndMessaging::DestroyWindow;

    #[test]
    fn a_window_is_cloaked_then_seen_again() {
        let window = test_window(0, (0, 0, 10, 10));
        set_cloaked(window, true).unwrap();
        assert!(is_cloaked(window.hwnd()));
        set_cloaked(window, false).unwrap();
        assert!(!is_cloaked(window.hwnd()));
        // SAFETY: the window made above, on this thread.
        unsafe { DestroyWindow(window.hwnd()) }.unwrap();
    }
}
