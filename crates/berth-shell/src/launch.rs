//! Starts a launch target the way Explorer does: an executable path, a shortcut, or
//! `shell:AppsFolder\<AUMID>` for a Store application.
//!
//! It waits for the shell to hand the request over, not for the started process, whose id it
//! does not learn; the dock sees the new window through the window list.

use std::io;

use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::UI::Shell::{
    ShellExecuteExW, SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

use crate::com::Com;

/// Opens `target` with the shell's "open" verb and returns once the shell has handed it
/// over; it may take a moment, so call it off the main thread.
///
/// Microsoft asks callers to join an STA without OLE1 DDE, and to pass `SEE_MASK_NOASYNC`
/// when the thread may leave COM or end right after, as this one leaves COM on return.
/// Source: <https://learn.microsoft.com/windows/win32/api/shellapi/nf-shellapi-shellexecuteexw>
///
/// # Errors
/// `InvalidInput` for an empty target; otherwise the error the shell reports (no such
/// file, no association, access denied). No error dialog is shown.
pub fn launch(target: &str) -> io::Result<()> {
    if target.is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "empty target"));
    }
    let _com = Com::sta();
    let file = HSTRING::from(target);
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
        lpVerb: w!("open"),
        lpFile: PCWSTR(file.as_ptr()),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    // SAFETY: `info` is a valid SHELLEXECUTEINFOW of the size given; its strings outlive
    // the call.
    unsafe { ShellExecuteExW(&mut info) }.map_err(io::Error::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_or_missing_target_fails_without_launching() {
        assert_eq!(launch("").unwrap_err().kind(), io::ErrorKind::InvalidInput);
        assert!(launch(r"C:\no\such\berth-target.exe").is_err());
    }
}
