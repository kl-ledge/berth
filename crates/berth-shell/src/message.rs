//! Native message box, for the few messages shown before any Berth window exists.

use windows::core::HSTRING;
use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONINFORMATION, MB_OK};

/// Shows `text` in a native message box titled `title`, and waits until it is closed.
pub fn show_message(title: &str, text: &str) {
    // SAFETY: both strings are valid NUL-terminated UTF-16 buffers that outlive the call;
    // no owner window is given.
    unsafe {
        MessageBoxW(
            None,
            &HSTRING::from(text),
            &HSTRING::from(title),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}
