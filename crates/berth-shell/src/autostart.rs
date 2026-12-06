//! Start with Windows: the `Berth` value under
//! `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` (`Berth-dev` for a debug build,
//! so that a bench build never deletes the installed Berth's value).
//!
//! Touches that one value only, for the current user only; it never writes the Task
//! Manager's `StartupApproved` keys, so a user who turned Berth off there stays off.

use std::io;
use std::path::Path;

use crate::paths::APP_NAME;
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, WIN32_ERROR};
use windows::Win32::System::Registry::{
    RegDeleteKeyValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ,
};

const RUN_KEY: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");

/// Registers (`on`) or unregisters this executable to start when the user logs on.
///
/// # Errors
/// Fails when the executable path cannot be found or the registry refuses the change;
/// removing a value that is not there succeeds.
pub fn set_autostart(on: bool) -> io::Result<()> {
    let value_name = HSTRING::from(APP_NAME);
    let status = if on {
        let command = HSTRING::from(run_command(&std::env::current_exe()?));
        // REG_SZ data is UTF-16 including its terminating NUL, counted in bytes.
        // Source: <https://learn.microsoft.com/windows/win32/api/winreg/nf-winreg-regsetkeyvaluew>
        let bytes = (command.len() + 1) * size_of::<u16>();
        // SAFETY: `command` is a NUL-terminated UTF-16 buffer of `bytes` bytes that
        // outlives the call; the key and value names are NUL-terminated and outlive it too.
        unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                RUN_KEY,
                &value_name,
                REG_SZ.0,
                Some(command.as_ptr().cast()),
                bytes as u32,
            )
        }
    } else {
        // SAFETY: NUL-terminated key and value names that outlive the call.
        match unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, &value_name) } {
            ERROR_FILE_NOT_FOUND => WIN32_ERROR(0),
            status => status,
        }
    };
    status.ok().map_err(io::Error::from)
}

/// Command line stored in the value: the path in quotes, as Windows splits an unquoted
/// path with spaces at the first space.
fn run_command(exe: &Path) -> String {
    format!("\"{}\"", exe.display())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_command_quotes_the_path() {
        assert_eq!(
            run_command(Path::new(r"C:\Program Files\Berth\berth.exe")),
            r#""C:\Program Files\Berth\berth.exe""#
        );
    }
}
