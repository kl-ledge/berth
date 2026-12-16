//! Opens a URI with the application Windows associates with it.
//!
//! It does not choose or check the URI: its callers hold fixed lists.

use windows::core::{w, HSTRING};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

use crate::log::log_line;

/// Opens `uri` through the shell, without waiting; a refusal is logged after `prefix`,
/// the caller's own log prefix.
pub(crate) fn shell_open(uri: &str, prefix: &str) {
    let target = HSTRING::from(uri);
    // SAFETY: `target` and the verb are NUL-terminated strings that outlive the call; no
    // owner window.
    let result = unsafe { ShellExecuteW(None, w!("open"), &target, None, None, SW_SHOWNORMAL) };
    // ShellExecuteW reports success with a value above 32.
    // Source: <https://learn.microsoft.com/windows/win32/api/shellapi/nf-shellapi-shellexecutew>
    if result.0 as isize <= 32 {
        log_line(&format!(
            "{prefix}: {uri} not opened ({})",
            result.0 as isize
        ));
    }
}
