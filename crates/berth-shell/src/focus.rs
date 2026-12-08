//! The foreground window: reading which window has it, and handing it back to one.
//!
//! Decides nothing: the caller chooses which window gets the foreground, and when.

use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindowThreadProcessId, IsWindow, IsWindowVisible, SetForegroundWindow,
};

use crate::WindowHandle;

/// The window that has the foreground now; `None` while no window has it, as during a
/// switch between windows.
pub fn foreground_window() -> Option<WindowHandle> {
    // SAFETY: takes no arguments.
    let hwnd = unsafe { GetForegroundWindow() };
    (!hwnd.is_invalid()).then_some(WindowHandle(hwnd.0 as isize))
}

/// Whether `window` is a live window of this process.
pub fn is_own_window(window: WindowHandle) -> bool {
    window_process(window) == Some(std::process::id())
}

/// The id of the process that owns `window`; `None` for a window that no longer exists.
pub fn window_process(window: WindowHandle) -> Option<u32> {
    let mut pid = 0u32;
    // SAFETY: `pid` is a valid out-pointer; a stale handle makes the call return 0 and
    // leaves `pid` at 0, which is no process.
    unsafe { GetWindowThreadProcessId(window.hwnd(), Some(&mut pid)) };
    (pid != 0).then_some(pid)
}

/// Gives the foreground to `window`; returns whether Windows accepted. A window that no
/// longer exists, or is hidden (a closed settings window), is left alone (`false`).
///
/// Windows grants the request only to a process allowed to set the foreground: mainly
/// the process that owns the foreground window now, or the one that received the last
/// input event; otherwise the target's taskbar button flashes instead. Call it while one
/// of this process's windows has the foreground, before hiding it.
/// Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-setforegroundwindow>
///
/// A handle value can be reused by a new window once the old one is destroyed; the call
/// then goes to that window.
pub fn give_foreground(window: WindowHandle) -> bool {
    let hwnd = window.hwnd();
    // SAFETY: the calls take a window handle by value and touch no memory of ours.
    unsafe {
        IsWindow(Some(hwnd)).as_bool()
            && IsWindowVisible(hwnd).as_bool()
            && SetForegroundWindow(hwnd).as_bool()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desktop_layer::tests::{destroy, test_window};

    #[test]
    fn a_window_of_this_process_is_own() {
        let window = test_window(0, (0, 0, 10, 10));
        let own = is_own_window(window);
        destroy(window);
        assert!(own);
    }

    #[test]
    fn a_window_names_its_process_and_a_stale_one_none() {
        let window = test_window(0, (0, 0, 10, 10));
        let pid = window_process(window);
        destroy(window);
        assert_eq!(pid, Some(std::process::id()));
        assert_eq!(window_process(window), None);
    }

    #[test]
    fn a_window_of_another_process_is_not_own() {
        // The shell's desktop window belongs to Explorer (or does not exist at all).
        let shell = shell_window();
        assert!(shell.is_none_or(|w| !is_own_window(w)));
    }

    #[test]
    fn a_destroyed_window_never_gets_the_foreground() {
        let window = test_window(0, (0, 0, 10, 10));
        destroy(window);
        assert!(!give_foreground(window));
        assert!(!is_own_window(window));
    }

    #[test]
    fn a_hidden_window_never_gets_the_foreground() {
        let window = test_window(0, (0, 0, 10, 10));
        let given = give_foreground(window);
        destroy(window);
        assert!(!given);
    }

    fn shell_window() -> Option<WindowHandle> {
        // SAFETY: takes no arguments.
        let hwnd = unsafe { windows::Win32::UI::WindowsAndMessaging::GetShellWindow() };
        (!hwnd.is_invalid()).then_some(WindowHandle(hwnd.0 as isize))
    }
}
