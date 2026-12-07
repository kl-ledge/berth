//! Hidden windows that only receive messages, and the loop that serves them.
//!
//! The hotkey, the event listener, the clipboard and the tray spy each create one on a
//! thread of their own. It decides nothing about the messages: the window procedure the
//! caller gives does.

use std::io;

use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Foundation::{ERROR_CLASS_ALREADY_EXISTS, HINSTANCE, HWND};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DispatchMessageW, GetMessageW, RegisterClassW, TranslateMessage, HWND_MESSAGE,
    MSG, WINDOW_EX_STYLE, WINDOW_STYLE, WNDCLASSW, WNDPROC,
};

/// Runs the calling thread's message loop until `WM_QUIT` or an error.
pub(crate) fn pump() {
    let mut msg = MSG::default();
    loop {
        // SAFETY: `msg` is a valid MSG owned by this frame.
        // GetMessageW returns -1 on error, which must end the loop rather than spin.
        // Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-getmessagew>
        let got = unsafe { GetMessageW(&mut msg, None, 0, 0) }.0;
        if got == 0 || got == -1 {
            return;
        }
        // SAFETY: `msg` was just filled by GetMessageW.
        unsafe {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

/// Creates a message-only window of `class` on the calling thread: it gets no broadcast
/// and is never seen. `proc` registers `class` first; `None` uses a system class such as
/// `STATIC` as it is.
/// Source: <https://learn.microsoft.com/windows/win32/winmsg/window-features#message-only-windows>
///
/// # Errors
/// When the class cannot be registered (other than already registered) or the window
/// cannot be created.
pub(crate) fn message_only(
    class: &'static HSTRING,
    title: &'static HSTRING,
    proc: WNDPROC,
) -> io::Result<HWND> {
    create(
        class,
        title,
        proc,
        WINDOW_EX_STYLE::default(),
        WINDOW_STYLE::default(),
        Some(HWND_MESSAGE),
    )
}

/// Creates a top-level window of `class` on the calling thread, with these styles, never
/// shown: unlike a message-only one it gets the broadcasts sent to top-level windows.
/// `proc` as for [`message_only`].
///
/// # Errors
/// As [`message_only`].
pub(crate) fn top_level(
    class: &'static HSTRING,
    title: &'static HSTRING,
    proc: WNDPROC,
    ex_style: WINDOW_EX_STYLE,
    style: WINDOW_STYLE,
) -> io::Result<HWND> {
    create(class, title, proc, ex_style, style, None)
}

fn create(
    class: &'static HSTRING,
    title: &'static HSTRING,
    proc: WNDPROC,
    ex_style: WINDOW_EX_STYLE,
    style: WINDOW_STYLE,
    parent: Option<HWND>,
) -> io::Result<HWND> {
    let class = PCWSTR(class.as_ptr());
    // SAFETY: `class` and `title` are static NUL-terminated strings; `wc` lives across
    // RegisterClassW, and `proc` is a window procedure for the program's lifetime.
    unsafe {
        let instance = HINSTANCE(GetModuleHandleW(None)?.0);
        if proc.is_some() {
            let wc = WNDCLASSW {
                lpfnWndProc: proc,
                hInstance: instance,
                lpszClassName: class,
                ..Default::default()
            };
            if RegisterClassW(&wc) == 0 {
                let error = io::Error::last_os_error();
                if error.raw_os_error() != Some(ERROR_CLASS_ALREADY_EXISTS.0 as i32) {
                    return Err(error);
                }
            }
        }
        Ok(CreateWindowExW(
            ex_style,
            class,
            PCWSTR(title.as_ptr()),
            style,
            0,
            0,
            0,
            0,
            parent,
            None,
            Some(instance),
            None,
        )?)
    }
}
