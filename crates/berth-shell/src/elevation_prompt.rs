//! The pending UAC prompt: the window `consent.exe` puts on the desktop when an elevation
//! is asked for on behalf of a window that is not in front.
//!
//! Windows does not show the prompt then: it waits behind this window, whose only purpose
//! is a flashing taskbar button; activating it opens the prompt on the secure desktop.
//! `consent.exe` runs as SYSTEM, so this process cannot read its executable: the window is
//! recognised by its class, measured on 2026-12-19 (spec
//! `docs/superpowers/specs/2026-12-19-dock-attention-design.md`).

use windows::Win32::System::SystemInformation::GetSystemDirectoryW;
use windows::Win32::UI::WindowsAndMessaging::SwitchToThisWindow;

use crate::fullscreen::class_name;
use crate::WindowHandle;

/// The class of the window that stands for a pending UAC prompt.
const INTERIM_CLASS: &str = "$$$Secure UAP Dummy Window Class For Interim Dialog";

/// Whether `window` stands for a pending UAC prompt.
pub fn is_elevation_prompt(window: WindowHandle) -> bool {
    is_elevation_prompt_class(&class_name(window.hwnd()))
}

/// Opens the pending UAC prompt `window` stands for, as Alt+Tab does.
///
/// The window waits minimized. [`crate::activate`] restores a minimized window with
/// `ShowWindowAsync`, a message that UIPI drops on its way to a SYSTEM window, then gives
/// it the foreground: Windows accepts, and the prompt stays pending. `SwitchToThisWindow`
/// restores and activates it, and the prompt opens on the secure desktop (bench of
/// 2026-12-19, `probe --prompt`). Like any foreground change, it works for the process
/// that received the last input, such as the dock after its click.
/// Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-switchtothiswindow>
pub fn open_elevation_prompt(window: WindowHandle) {
    // SAFETY: a window handle by value; Windows ignores a stale one.
    unsafe { SwitchToThisWindow(window.hwnd(), true) };
}

/// Whether a window class is the pending UAC prompt's.
pub(crate) fn is_elevation_prompt_class(class: &str) -> bool {
    class == INTERIM_CLASS
}

/// Full path of `consent.exe`, the program of the UAC prompt, built from the system
/// folder rather than read from its process.
/// Source: <https://learn.microsoft.com/windows/win32/api/sysinfoapi/nf-sysinfoapi-getsystemdirectoryw>
pub fn consent_path() -> String {
    let mut buffer = [0u16; 260];
    // SAFETY: `buffer` is writable for its length, which the binding passes.
    let len = unsafe { GetSystemDirectoryW(Some(&mut buffer)) } as usize;
    let dir = if len == 0 || len > buffer.len() {
        r"C:\Windows\System32".to_owned()
    } else {
        String::from_utf16_lossy(&buffer[..len])
    };
    format!(r"{dir}\consent.exe")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_interim_class_is_the_prompt_and_nothing_else() {
        assert!(is_elevation_prompt_class(
            "$$$Secure UAP Dummy Window Class For Interim Dialog"
        ));
        assert!(!is_elevation_prompt_class(
            "$$$Secure UAP Dummy Window Class"
        ));
        assert!(!is_elevation_prompt_class("Notepad"));
    }

    #[test]
    fn consent_lives_in_system32() {
        assert!(consent_path()
            .to_lowercase()
            .ends_with(r"\system32\consent.exe"));
    }
}
