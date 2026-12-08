//! Native message boxes: for the few messages shown before any Berth window exists, and
//! for confirmations that must not depend on a Berth window.

use windows::core::HSTRING;
use windows::Win32::UI::WindowsAndMessaging::{
    MessageBoxW, IDOK, MB_ICONINFORMATION, MB_ICONQUESTION, MB_OK, MB_OKCANCEL, MB_SETFOREGROUND,
    MB_TOPMOST,
};

use crate::WindowHandle;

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

/// Asks a question in a native OK / Cancel box titled `title` and waits for the answer;
/// `true` only for OK.
///
/// `owner` should be the Berth window the request came from, such as the top bar: a box
/// owned by a topmost window is topmost and stays above it. Without an owner, the box
/// opened behind other windows on the bench (lot 2, finding B3): `MB_TOPMOST` and
/// `MB_SETFOREGROUND` are asked for too, but a process without the foreground right got
/// neither. The owner is disabled while the box is open.
/// Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-messageboxw>
pub fn ask(owner: Option<WindowHandle>, title: &str, text: &str) -> bool {
    // SAFETY: both strings are valid NUL-terminated UTF-16 buffers that outlive the call;
    // a stale owner handle only makes the box unowned.
    unsafe {
        MessageBoxW(
            owner.map(WindowHandle::hwnd),
            &HSTRING::from(text),
            &HSTRING::from(title),
            MB_OKCANCEL | MB_ICONQUESTION | MB_TOPMOST | MB_SETFOREGROUND,
        ) == IDOK
    }
}
