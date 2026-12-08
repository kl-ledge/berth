//! Explorer's taskbar window, and telling a real Explorer restart from a mere
//! `TaskbarCreated` broadcast.
//!
//! Reads only: it neither hides nor restores the taskbar (that is [`crate::NativeTaskbar`]).

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, GetShellWindow, GetWindowThreadProcessId,
};

/// Explorer's own `Shell_TrayWnd` (as a raw `HWND`): the one owned by the process of the
/// shell's desktop window. Other processes register that class too: Berth's tray host, or a
/// second Berth or probe. Without a shell window, the first one not of this process.
pub(crate) fn explorer_tray() -> Option<isize> {
    // SAFETY: takes no arguments.
    let shell = owner_pid(unsafe { GetShellWindow() });
    let is_explorer = |pid: u32| match shell {
        Some(shell) => pid == shell,
        None => pid != 0 && pid != std::process::id(),
    };
    let mut after = None;
    loop {
        // SAFETY: static class name, no window name; returns an error when none is left.
        let found =
            unsafe { FindWindowExW(None, after, w!("Shell_TrayWnd"), PCWSTR::null()) }.ok()?;
        if owner_pid(found).is_some_and(is_explorer) {
            return Some(found.0 as isize);
        }
        after = Some(found);
    }
}

/// Whether this process owns a `Shell_TrayWnd` (the tray spy, ADR 0006), which this
/// process's own `SHAppBarMessage` calls may reach instead of Explorer's.
pub(crate) fn own_tray_exists() -> bool {
    let mut after = None;
    loop {
        // SAFETY: static class name, no window name; returns an error when none is left.
        let Ok(found) =
            (unsafe { FindWindowExW(None, after, w!("Shell_TrayWnd"), PCWSTR::null()) })
        else {
            return false;
        };
        if owner_pid(found) == Some(std::process::id()) {
            return true;
        }
        after = Some(found);
    }
}

/// The process owning `window`; `None` for a null or stale handle.
fn owner_pid(window: HWND) -> Option<u32> {
    if window.is_invalid() {
        return None;
    }
    let mut pid = 0u32;
    // SAFETY: `pid` is a valid out-pointer; a stale handle leaves it at 0.
    unsafe { GetWindowThreadProcessId(window, Some(&mut pid)) };
    (pid != 0).then_some(pid)
}

/// Whether Explorer's taskbar changed between two readings of [`explorer_tray`], which is
/// what a restart of Explorer does.
///
/// `TaskbarCreated` alone proves nothing: Berth broadcasts it itself (tray host, native
/// taskbar), and Windows broadcasts it when the primary screen's scale changes.
/// Source: <https://learn.microsoft.com/windows/win32/shell/taskbar#taskbar-creation-notification>
/// A taskbar that disappears is not yet a restart: the restart is seen when it comes back.
/// A handle value carries a reuse counter, so a new taskbar does not get the old value.
pub(crate) fn is_restart(previous: Option<isize>, now: Option<isize>) -> bool {
    now.is_some() && now != previous
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_explorer_tray_is_not_a_restart() {
        assert!(!is_restart(Some(1), Some(1)));
        assert!(is_restart(Some(1), Some(2)));
        assert!(is_restart(None, Some(2)));
        assert!(!is_restart(Some(1), None));
    }

    #[test]
    fn explorer_tray_belongs_to_the_shell_process() {
        // SAFETY: takes no arguments.
        let shell = owner_pid(unsafe { GetShellWindow() });
        let tray = explorer_tray();
        assert!(tray.is_none_or(|tray| owner_pid(HWND(tray as *mut _)) != Some(std::process::id())));
        if let (Some(shell), Some(tray)) = (shell, tray) {
            assert_eq!(owner_pid(HWND(tray as *mut _)), Some(shell));
        }
    }
}
