//! The pending UAC prompt: the window `consent.exe` puts on the desktop when an elevation
//! is asked for on behalf of a window that is not in front.
//!
//! Windows does not show the prompt then: it waits behind this window, whose only purpose
//! is a flashing taskbar button; activating it opens the prompt on the secure desktop.
//! `consent.exe` runs as SYSTEM, so this process cannot read its executable: the window is
//! recognised by its class, measured on 2026-12-19 (spec
//! `docs/superpowers/specs/2026-12-19-dock-attention-design.md`).

use windows::core::PCWSTR;
use windows::Win32::System::SystemInformation::GetSystemDirectoryW;
use windows::Win32::UI::Shell::{
    SHDefExtractIconW, SHGetStockIconInfo, SHGSI_ICONLOCATION, SHSTOCKICONINFO, SIID_SHIELD,
};
use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, SwitchToThisWindow, HICON};

use crate::image::icon_png;

use crate::fullscreen::class_name;
use crate::WindowHandle;

/// The class of the window that stands for a pending UAC prompt.
const INTERIM_CLASS: &str = "$$$Secure UAP Dummy Window Class For Interim Dialog";

/// Whether `window` stands for a pending UAC prompt.
pub fn is_elevation_prompt(window: WindowHandle) -> bool {
    is_elevation_prompt_class(&class_name(window.hwnd()))
}

/// Opens the pending UAC prompt `window` stands for, as Alt+Tab does; [`crate::activate`]
/// calls it for such a window.
///
/// The window waits minimized. Plain activation restores a minimized window with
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

/// Windows' shield, the mark of an elevation, as PNG, `px` pixels square: the icon of the
/// pending UAC prompt in the dock (`consent.exe`'s own icon is another one). `None` when
/// Windows gives none.
/// Source: <https://learn.microsoft.com/windows/win32/api/shellapi/nf-shellapi-shgetstockiconinfo>
pub fn shield_icon_png(px: u32) -> Option<Vec<u8>> {
    let mut info = SHSTOCKICONINFO {
        cbSize: size_of::<SHSTOCKICONINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: `info` is a writable SHSTOCKICONINFO whose `cbSize` is set.
    unsafe { SHGetStockIconInfo(SIID_SHIELD, SHGSI_ICONLOCATION, &mut info) }.ok()?;
    let mut icon = HICON::default();
    // The location names a resource (imageres.dll); extracting it there gives the size asked,
    // where SHGSI_ICON gives only the small and large system sizes.
    // Source: <https://learn.microsoft.com/windows/win32/api/shlobj_core/nf-shlobj_core-shdefextracticonw>
    // SAFETY: `szPath` is NUL-terminated by Windows and outlives the call; `icon` is a
    // valid out-pointer.
    unsafe {
        SHDefExtractIconW(
            PCWSTR(info.szPath.as_ptr()),
            info.iIcon,
            0,
            Some(&mut icon),
            None,
            px,
        )
    }
    .ok()
    .ok()?;
    let png = icon_png(icon);
    // SAFETY: the icon was created by SHDefExtractIconW for us and is destroyed once.
    let _ = unsafe { DestroyIcon(icon) };
    png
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
    fn the_shield_is_a_png_of_the_size_asked() {
        let png = shield_icon_png(128).expect("Windows has a shield icon");
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        let side = u32::from_be_bytes(png[16..20].try_into().unwrap());
        assert_eq!(side, 128);
    }

    #[test]
    fn consent_lives_in_system32() {
        assert!(consent_path()
            .to_lowercase()
            .ends_with(r"\system32\consent.exe"));
    }
}
