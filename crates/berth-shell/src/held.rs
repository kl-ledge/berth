//! Whether the user holds a window now: moving or sizing it, or pointing at it. Each answer
//! is a few calls that read state Windows keeps and send no message, so a frozen
//! application costs nothing.

use windows::Win32::Foundation::{POINT, RECT};
use windows::Win32::UI::WindowsAndMessaging::{
    GetAncestor, GetCursorPos, GetGUIThreadInfo, GetWindowRect, GetWindowThreadProcessId,
    IsWindowVisible, GA_ROOT, GUITHREADINFO, GUI_INMOVESIZE,
};

use crate::WindowHandle;

/// Whether the user is moving or sizing `window` now: its thread is in a move or size loop
/// (`GUI_INMOVESIZE`) for that window. `false` for a stale handle.
/// Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-getguithreadinfo>,
/// <https://learn.microsoft.com/windows/win32/api/winuser/ns-winuser-guithreadinfo>
pub fn in_move_size(window: WindowHandle) -> bool {
    // SAFETY: a window handle by value; a stale handle gives thread 0.
    let thread = unsafe { GetWindowThreadProcessId(window.hwnd(), None) };
    if thread == 0 {
        return false;
    }
    let mut info = GUITHREADINFO {
        cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: `info` is a valid out-pointer owned by this frame, its size set as required.
    if unsafe { GetGUIThreadInfo(thread, &mut info) }.is_err() {
        return false;
    }
    if !info.flags.contains(GUI_INMOVESIZE) || info.hwndMoveSize.is_invalid() {
        return false;
    }
    // SAFETY: a window handle by value.
    let root = unsafe { GetAncestor(info.hwndMoveSize, GA_ROOT) };
    root == window.hwnd() || info.hwndMoveSize == window.hwnd()
}

/// Whether the pointer is over `window`'s rectangle and the window is shown. Whether
/// another window covers it there is not checked: `WindowFromPoint` would tell, but it may send
/// `WM_NCHITTEST` to the window's application and wait for it, which this must not do.
/// `false` for a stale handle.
/// Source: <https://learn.microsoft.com/windows/win32/inputdev/wm-nchittest>
pub fn under_pointer(window: WindowHandle) -> bool {
    let hwnd = window.hwnd();
    // SAFETY: a window handle by value; a stale handle answers false.
    if !unsafe { IsWindowVisible(hwnd) }.as_bool() {
        return false;
    }
    let mut rect = RECT::default();
    let mut point = POINT::default();
    // SAFETY: valid out-pointers owned by this frame; a stale handle fails.
    let read = unsafe { GetWindowRect(hwnd, &mut rect).and_then(|()| GetCursorPos(&mut point)) };
    read.is_ok()
        && point.x >= rect.left
        && point.x < rect.right
        && point.y >= rect.top
        && point.y < rect.bottom
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desktop_layer::tests::{destroy, test_window};

    #[test]
    fn a_stale_handle_is_not_held() {
        assert!(!in_move_size(WindowHandle(0)));
        assert!(!under_pointer(WindowHandle(0)));
    }

    #[test]
    fn a_window_nobody_moves_is_not_in_a_move_loop() {
        let window = test_window(0, (0, 0, 100, 100));
        assert!(!in_move_size(window));
        destroy(window);
    }

    #[test]
    fn a_hidden_window_under_the_cursor_is_not_pointed_at() {
        let (x, y) = crate::cursor_position();
        let window = test_window(0, (x - 50, y - 50, 100, 100));
        assert!(!under_pointer(window));
        destroy(window);
    }
}
