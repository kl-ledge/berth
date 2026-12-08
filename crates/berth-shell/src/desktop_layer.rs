//! Desktop layer: keeps widget windows on the desktop, behind ordinary windows.
//!
//! A widget is an ordinary top-level window held at the bottom of the z-order, never a
//! child of `Progman` or `WorkerW`: the trial showed such a child exists but is never
//! painted. While the desktop is in front (after Win+D) the caller lifts the widgets above
//! everything with [`set_layer`], then sends them back down. This module never decides
//! when; it never uses `SetWindowRgn` either.

use windows::Win32::Foundation::HWND;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowLongPtrW, GetWindowThreadProcessId, IsWindowVisible, SetWindowLongPtrW, SetWindowPos,
    ShowWindow, GWL_EXSTYLE, HWND_BOTTOM, HWND_NOTOPMOST, HWND_TOPMOST, SET_WINDOW_POS_FLAGS,
    SWP_ASYNCWINDOWPOS, SWP_HIDEWINDOW, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOOWNERZORDER, SWP_NOSIZE,
    SWP_NOZORDER, SWP_SHOWWINDOW, SW_HIDE, SW_SHOWNOACTIVATE, WS_EX_APPWINDOW, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW,
};

/// A top-level window, by its raw `HWND` value.
///
/// Kept as an integer so that it can cross threads (`HWND` is not `Send`) and so that this
/// crate does not depend on Tauri. From a Tauri window: `WindowHandle(window.hwnd()?.0 as isize)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowHandle(pub isize);

impl WindowHandle {
    pub(crate) fn hwnd(self) -> HWND {
        HWND(self.0 as *mut _)
    }
}

/// Makes `window` a desktop tile: a tool window that never takes activation and appears
/// neither in Alt+Tab nor in the taskbar.
///
/// A visible window is hidden while its style changes, then shown again without
/// activation: Windows only reconsiders the taskbar button when the window is shown.
/// Source: <https://learn.microsoft.com/windows/win32/shell/taskbar#managing-taskbar-buttons>
pub fn make_desktop_tile(window: WindowHandle) {
    let hwnd = window.hwnd();
    // SAFETY: style reads and writes on a window handle touch no memory of ours; a stale
    // handle fails, or affects whatever window now has this value.
    unsafe {
        let visible = IsWindowVisible(hwnd).as_bool();
        if visible {
            let _ = ShowWindow(hwnd, SW_HIDE);
        }
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, tile_ex_style(style));
        if visible {
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        }
    }
}

/// Extended style of a desktop tile, from the window's current one.
fn tile_ex_style(style: isize) -> isize {
    (style | (WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0) as isize) & !(WS_EX_APPWINDOW.0 as isize)
}

/// Moves and resizes `window` to `rect` = (x, y, width, height) in physical pixels,
/// without activating it or changing its place in the z-order.
///
/// Called from a thread that does not own the window, the request is posted to the owner
/// and this returns at once, without waiting for it to be applied.
pub fn place(window: WindowHandle, rect: (i32, i32, i32, i32)) {
    set_window_pos(window, None, rect, SWP_NOACTIVATE | SWP_NOZORDER);
}

/// Shows `window` without activating it or changing its place in the z-order.
///
/// A plain show activates the window, which takes the foreground from the user's window
/// even with `WS_EX_NOACTIVATE`: that style only stops clicks from activating it.
/// Source: <https://learn.microsoft.com/windows/win32/winmsg/extended-window-styles>
pub fn show(window: WindowHandle) {
    set_window_pos(
        window,
        None,
        (0, 0, 0, 0),
        SWP_SHOWWINDOW | SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER,
    );
}

/// Shows `window` like [`show`], then puts it on `rect` again: on its first show Windows
/// may move a window out of the space an app bar reserves, the window's own included
/// (lot 2 acceptance run: a bar placed at y = 0 became visible at y = 40).
pub fn show_at(window: WindowHandle, rect: (i32, i32, i32, i32)) {
    show(window);
    place(window, rect);
}

/// Hides `window` without moving it in the z-order; its size and position are kept.
pub fn hide(window: WindowHandle) {
    set_window_pos(
        window,
        None,
        (0, 0, 0, 0),
        SWP_HIDEWINDOW | SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER,
    );
}

/// Puts `windows` above every other window (`true`), or back to the bottom of the
/// z-order, behind ordinary windows (`false`).
///
/// Going down takes two steps: `HWND_BOTTOM` alone does not clear the topmost flag.
/// Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-setwindowpos>
///
/// Called from a thread that does not own a window (such as the
/// [`crate::EventListener`] callback), the request is posted to the owner and this returns
/// at once; the owner applies it the next time it handles its messages.
pub fn set_layer(windows: &[WindowHandle], above_everything: bool) {
    let steps: &[HWND] = if above_everything {
        &[HWND_TOPMOST]
    } else {
        &[HWND_NOTOPMOST, HWND_BOTTOM]
    };
    for window in windows {
        for &after in steps {
            restack(*window, after);
        }
    }
}

/// Moves `window` in the z-order only, after `after` (or one of the `HWND_*` markers).
pub(crate) fn restack(window: WindowHandle, after: HWND) {
    const FLAGS: SET_WINDOW_POS_FLAGS =
        SET_WINDOW_POS_FLAGS(SWP_NOACTIVATE.0 | SWP_NOMOVE.0 | SWP_NOSIZE.0 | SWP_NOOWNERZORDER.0);
    set_window_pos(window, Some(after), (0, 0, 0, 0), FLAGS);
}

/// SetWindowPos that never waits on another thread.
///
/// For a window of another thread SetWindowPos sends messages to that thread and blocks
/// until it handles them; with `SWP_ASYNCWINDOWPOS` the request is posted instead. The
/// owning thread keeps the synchronous call, so its own callers see the result at once.
/// Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-setwindowpos>
pub(crate) fn set_window_pos(
    window: WindowHandle,
    after: Option<HWND>,
    rect: (i32, i32, i32, i32),
    flags: SET_WINDOW_POS_FLAGS,
) {
    let (x, y, width, height) = rect;
    let hwnd = window.hwnd();
    // SAFETY: no pointer arguments (the process id out-parameter is omitted); a stale
    // handle fails, or affects whatever window now has this value.
    unsafe {
        let flags = if GetWindowThreadProcessId(hwnd, None) == GetCurrentThreadId() {
            flags
        } else {
            flags | SWP_ASYNCWINDOWPOS
        };
        let _ = SetWindowPos(hwnd, after, x, y, width, height, flags);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use windows::core::w;
    use windows::Win32::Foundation::RECT;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, GetWindowRect, WS_EX_TOPMOST, WS_POPUP,
    };

    /// A never-shown popup of the system STATIC class; destroy it with [`destroy`].
    ///
    /// Sets the DPI awareness first: other tests set it too, and a window created before
    /// that would report its rectangle in scaled coordinates afterwards.
    pub(crate) fn test_window(ex_style: u32, rect: (i32, i32, i32, i32)) -> WindowHandle {
        crate::init_dpi_awareness();
        let (x, y, width, height) = rect;
        // SAFETY: static strings, no parent; destroyed by the test on this thread.
        let hwnd = unsafe {
            CreateWindowExW(
                windows::Win32::UI::WindowsAndMessaging::WINDOW_EX_STYLE(ex_style),
                w!("STATIC"),
                w!("berth-shell test"),
                WS_POPUP,
                x,
                y,
                width,
                height,
                None,
                None,
                None,
                None,
            )
        }
        .expect("test window");
        WindowHandle(hwnd.0 as isize)
    }

    pub(crate) fn destroy(window: WindowHandle) {
        // SAFETY: created by `test_window` on this thread.
        let _ = unsafe { DestroyWindow(window.hwnd()) };
    }

    fn ex_style(window: WindowHandle) -> u32 {
        // SAFETY: reads a style of a live window.
        unsafe { GetWindowLongPtrW(window.hwnd(), GWL_EXSTYLE) as u32 }
    }

    #[test]
    fn tile_style_is_tool_and_noactivate_without_appwindow() {
        let style = tile_ex_style(WS_EX_APPWINDOW.0 as isize);
        assert_eq!(style as u32, WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0);
    }

    #[test]
    fn desktop_tile_leaves_alt_tab_and_taskbar() {
        let window = test_window(WS_EX_APPWINDOW.0, (0, 0, 10, 10));
        make_desktop_tile(window);
        let style = ex_style(window);
        destroy(window);
        assert_ne!(style & WS_EX_TOOLWINDOW.0, 0);
        assert_ne!(style & WS_EX_NOACTIVATE.0, 0);
        assert_eq!(style & WS_EX_APPWINDOW.0, 0);
    }

    #[test]
    fn place_sets_position_and_size() {
        let window = test_window(0, (0, 0, 10, 10));
        place(window, (120, 140, 284, 150));
        let mut r = RECT::default();
        // SAFETY: `r` is a valid out-pointer; the window is alive.
        unsafe { GetWindowRect(window.hwnd(), &mut r) }.expect("rect");
        destroy(window);
        assert_eq!(crate::monitors::rect_tuple(&r), (120, 140, 284, 150));
    }

    #[test]
    fn show_makes_visible_without_taking_the_foreground() {
        use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

        let window = test_window(0, (0, 0, 10, 10));
        // SAFETY: no arguments.
        let before = unsafe { GetForegroundWindow() };
        show(window);
        // SAFETY: as above; the window is alive.
        let (after, visible) = unsafe { (GetForegroundWindow(), IsWindowVisible(window.hwnd())) };
        destroy(window);
        assert!(visible.as_bool());
        assert_eq!(after, before);
    }

    #[test]
    fn show_at_shows_the_window_on_its_rectangle() {
        let window = test_window(0, (0, 0, 10, 10));
        show_at(window, (130, 150, 200, 60));
        let mut r = RECT::default();
        // SAFETY: `r` is a valid out-pointer; the window is alive.
        unsafe { GetWindowRect(window.hwnd(), &mut r) }.expect("rect");
        // SAFETY: the window is alive.
        let visible = unsafe { IsWindowVisible(window.hwnd()) };
        destroy(window);
        assert!(visible.as_bool());
        assert_eq!(crate::monitors::rect_tuple(&r), (130, 150, 200, 60));
    }

    #[test]
    fn hide_makes_a_shown_window_invisible() {
        let window = test_window(0, (0, 0, 10, 10));
        show(window);
        hide(window);
        // SAFETY: the window is alive.
        let visible = unsafe { IsWindowVisible(window.hwnd()) };
        destroy(window);
        assert!(!visible.as_bool());
    }

    #[test]
    fn layer_goes_above_everything_and_back() {
        let window = test_window(0, (0, 0, 10, 10));
        set_layer(&[window], true);
        let up = ex_style(window) & WS_EX_TOPMOST.0 != 0;
        set_layer(&[window], false);
        let down = ex_style(window) & WS_EX_TOPMOST.0 != 0;
        destroy(window);
        assert!(up);
        assert!(!down);
    }

    #[test]
    fn set_layer_from_another_thread_does_not_wait_for_the_owner() {
        use std::sync::mpsc;
        use std::time::Duration;

        let window = test_window(0, (0, 0, 10, 10));
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            set_layer(&[window], true);
            let _ = tx.send(());
        });
        // This thread owns the window and does not pump while it waits.
        let returned = rx.recv_timeout(Duration::from_millis(200)).is_ok();
        destroy(window);
        assert!(returned);
    }
}
