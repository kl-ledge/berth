//! Session actions the bar offers: the Recycle Bin, lock, sleep, restart and shut down.
//!
//! Restart and shut down always ask first. Nothing here decides when an action is
//! offered; the caller does.

use windows::core::{w, HSTRING};
use windows::Win32::Foundation::{CloseHandle, HANDLE, LUID};
use windows::Win32::Security::{
    AdjustTokenPrivileges, LookupPrivilegeValueW, SE_PRIVILEGE_ENABLED, TOKEN_ADJUST_PRIVILEGES,
    TOKEN_PRIVILEGES,
};
use windows::Win32::System::Power::SetSuspendState;
use windows::Win32::System::Shutdown::{
    ExitWindowsEx, LockWorkStation, EWX_REBOOT, EWX_SHUTDOWN, EXIT_WINDOWS_FLAGS,
    SHTDN_REASON_FLAG_PLANNED,
};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows::Win32::UI::Shell::{
    SHEmptyRecycleBinW, SHQueryRecycleBinW, ShellExecuteW, SHQUERYRBINFO,
};
use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_SHUTTINGDOWN, SW_SHOWNORMAL};

use crate::message::ask;
use crate::WindowHandle;

/// Whether this Windows session is ending: log off, restart or shut down.
/// Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-getsystemmetrics>
#[must_use]
pub fn session_is_ending() -> bool {
    // SAFETY: takes an integer only.
    unsafe { GetSystemMetrics(SM_SHUTTINGDOWN) != 0 }
}

/// What the user asks of the session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionAction {
    /// Open the Recycle Bin in Explorer.
    OpenRecycleBin,
    /// Empty the Recycle Bin; Windows shows its own confirmation.
    EmptyRecycleBin,
    /// Lock the workstation.
    Lock,
    /// Put the computer to sleep.
    Sleep,
    /// Restart Windows, after a confirmation.
    Restart,
    /// Shut Windows down, after a confirmation.
    ShutDown,
}

/// Whether the Recycle Bin holds nothing; `true` too when Windows cannot say, as there is
/// then nothing to offer to empty.
pub fn recycle_bin_is_empty() -> bool {
    let mut info = SHQUERYRBINFO {
        cbSize: size_of::<SHQUERYRBINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: `info` is a writable SHQUERYRBINFO whose `cbSize` is set; no root path means
    // every drive.
    let queried = unsafe { SHQueryRecycleBinW(None, &mut info) };
    queried.is_err() || info.i64NumItems == 0
}

/// Performs `action`. Restart and shut down ask "Berth" for confirmation first, in a box
/// owned by `owner` (see [`ask`]), and do nothing when it is cancelled or when the shutdown
/// privilege cannot be enabled.
pub fn run_session_action(action: SessionAction, owner: Option<WindowHandle>) {
    match action {
        SessionAction::OpenRecycleBin => {
            // SAFETY: static strings; no owner window.
            unsafe {
                ShellExecuteW(
                    None,
                    w!("open"),
                    w!("explorer.exe"),
                    w!("shell:RecycleBinFolder"),
                    None,
                    SW_SHOWNORMAL,
                );
            }
        }
        // Without SHERB_NOCONFIRMATION, Windows asks before it deletes anything.
        // Source: <https://learn.microsoft.com/windows/win32/api/shellapi/nf-shellapi-shemptyrecyclebinw>
        // SAFETY: no owner, no root path (every drive), no flags.
        SessionAction::EmptyRecycleBin => unsafe {
            let _ = SHEmptyRecycleBinW(None, None, 0);
        },
        // SAFETY: no arguments.
        SessionAction::Lock => unsafe {
            let _ = LockWorkStation();
        },
        // SAFETY: no pointers; hibernate = false, force = false, wake events enabled.
        SessionAction::Sleep => unsafe {
            SetSuspendState(false, false, false);
        },
        SessionAction::Restart | SessionAction::ShutDown => {
            if let (Some(question), Some(flags)) = (confirmation(action), exit_flags(action)) {
                if ask(owner, "Berth", question) && enable_shutdown_privilege() {
                    // SAFETY: no pointers.
                    let _ = unsafe { ExitWindowsEx(flags, SHTDN_REASON_FLAG_PLANNED) };
                }
            }
        }
    }
}

/// The question to ask before `action`, if it needs one.
fn confirmation(action: SessionAction) -> Option<&'static str> {
    match action {
        SessionAction::Restart => Some("Redémarrer maintenant ?"),
        SessionAction::ShutDown => Some("Éteindre maintenant ?"),
        _ => None,
    }
}

/// The `ExitWindowsEx` flags of a restart or a shutdown.
fn exit_flags(action: SessionAction) -> Option<EXIT_WINDOWS_FLAGS> {
    match action {
        SessionAction::Restart => Some(EWX_REBOOT),
        SessionAction::ShutDown => Some(EWX_SHUTDOWN),
        _ => None,
    }
}

/// Enables `SE_SHUTDOWN_NAME` in this process's token: `ExitWindowsEx` needs it to restart
/// or shut down.
/// Source: <https://learn.microsoft.com/windows/win32/shutdown/how-to-shut-down-the-system>
fn enable_shutdown_privilege() -> bool {
    let mut token = HANDLE::default();
    // SAFETY: the pseudo handle needs no closing; `token` is a valid out-pointer.
    let opened =
        unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES, &mut token) };
    if opened.is_err() {
        return false;
    }
    let mut luid = LUID::default();
    // SAFETY: `luid` is a valid out-pointer; the name is a static string.
    let found =
        unsafe { LookupPrivilegeValueW(None, &HSTRING::from("SeShutdownPrivilege"), &mut luid) };
    let enabled = found.is_ok() && {
        let mut privileges = TOKEN_PRIVILEGES {
            PrivilegeCount: 1,
            ..Default::default()
        };
        privileges.Privileges[0].Luid = luid;
        privileges.Privileges[0].Attributes = SE_PRIVILEGE_ENABLED;
        // AdjustTokenPrivileges succeeds even when it assigned nothing: the last error
        // (ERROR_NOT_ALL_ASSIGNED) tells, which `Ok` alone does not.
        // Source: <https://learn.microsoft.com/windows/win32/api/securitybaseapi/nf-securitybaseapi-adjusttokenprivileges>
        // SAFETY: `token` is open with TOKEN_ADJUST_PRIVILEGES; `privileges` is a valid
        // TOKEN_PRIVILEGES with one entry.
        unsafe {
            AdjustTokenPrivileges(token, false, Some(&privileges), 0, None, None).is_ok()
                && windows::Win32::Foundation::GetLastError().0 == 0
        }
    };
    // SAFETY: opened above, closed once.
    let _ = unsafe { CloseHandle(token) };
    enabled
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_session_that_goes_on_is_not_ending() {
        assert!(!session_is_ending());
    }

    #[test]
    fn only_restart_and_shut_down_ask_first() {
        assert_eq!(
            confirmation(SessionAction::Restart),
            Some("Redémarrer maintenant ?")
        );
        assert_eq!(
            confirmation(SessionAction::ShutDown),
            Some("Éteindre maintenant ?")
        );
        for action in [
            SessionAction::OpenRecycleBin,
            SessionAction::EmptyRecycleBin,
            SessionAction::Lock,
            SessionAction::Sleep,
        ] {
            assert_eq!(confirmation(action), None, "{action:?}");
            assert_eq!(exit_flags(action), None, "{action:?}");
        }
    }

    #[test]
    fn restart_reboots_and_shut_down_shuts_down() {
        assert_eq!(exit_flags(SessionAction::Restart), Some(EWX_REBOOT));
        assert_eq!(exit_flags(SessionAction::ShutDown), Some(EWX_SHUTDOWN));
    }

    #[test]
    fn the_recycle_bin_can_be_queried() {
        // Read-only: whatever it holds, the query must answer without panicking.
        let _ = recycle_bin_is_empty();
    }
}
