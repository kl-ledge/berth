//! Dark mode, read and switched through the user's theme values in the registry.
//!
//! "Dark" follows `AppsUseLightTheme`; switching writes it and `SystemUsesLightTheme`
//! together, like the Settings app's single choice, then tells running windows. It does not
//! touch the accent color or the high-contrast themes. A change made in Settings reaches the
//! watcher as the `WM_SETTINGCHANGE` broadcast its window receives.

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::System::Registry::{
    RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_DWORD, RRF_RT_REG_DWORD,
};
use windows::Win32::UI::WindowsAndMessaging::{
    SendMessageTimeoutW, HWND_BROADCAST, SMTO_ABORTIFHUNG, WM_SETTINGCHANGE,
};

use crate::log::log_line;

const PERSONALIZE: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");
const APPS_LIGHT: PCWSTR = w!("AppsUseLightTheme");
const SYSTEM_LIGHT: PCWSTR = w!("SystemUsesLightTheme");

/// Whether apps use the dark theme; `None` when the value cannot be read.
pub(super) fn read() -> Option<bool> {
    let mut data = 0u32;
    let mut size = size_of::<u32>() as u32;
    // SAFETY: `data` and `size` live across the call and match RRF_RT_REG_DWORD.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            PERSONALIZE,
            APPS_LIGHT,
            RRF_RT_REG_DWORD,
            None,
            Some((&mut data as *mut u32).cast()),
            Some(&mut size),
        )
    };
    dark_from_registry(status.is_ok().then_some(data))
}

/// Switches apps and the system to the dark theme (`true`) or back, then broadcasts
/// `WM_SETTINGCHANGE` with "ImmersiveColorSet", the notice Settings sends, so that running
/// apps repaint. A failed write is logged.
///
/// The broadcast runs on a short-lived thread of its own and is not waited for: each window
/// may take up to one second (`SMTO_ABORTIFHUNG` only skips hung ones), and neither the
/// status thread nor Berth's exit should wait on other applications. Source:
/// <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-sendmessagetimeoutw>
pub(super) fn set(dark: bool) {
    let light = u32::from(!dark);
    if let Err(error) = write(APPS_LIGHT, light) {
        log_line(&format!("status: theme not set: {error}"));
        return;
    }
    // Apps already follow the new value, so they are told even when the system value
    // (taskbar, Start) fails: without the notice they would keep the old theme until the
    // next one.
    if let Err(error) = write(SYSTEM_LIGHT, light) {
        log_line(&format!("status: system theme not set: {error}"));
    }
    let broadcast = std::thread::Builder::new()
        .name("berth-shell-theme-notice".into())
        .spawn(broadcast_theme_change);
    if let Err(error) = broadcast {
        log_line(&format!("status: theme change not broadcast: {error}"));
    }
}

/// Writes the DWORD `data` to `value` under the Personalize key.
fn write(value: PCWSTR, data: u32) -> windows::core::Result<()> {
    // SAFETY: `data` is a DWORD that lives across the call; the strings are static.
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            PERSONALIZE,
            value,
            REG_DWORD.0,
            Some((&data as *const u32).cast()),
            size_of::<u32>() as u32,
        )
    }
    .ok()
}

/// Tells every top-level window that the theme changed; blocks until each one answered or
/// timed out.
fn broadcast_theme_change() {
    // SAFETY: the lParam points to a static wide string, alive for the whole call. This
    // thread has no window, so nothing of Berth's is re-entered; the status window gets the
    // message on its own thread, whose procedure only posts a notice.
    unsafe {
        SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            WPARAM(0),
            LPARAM(w!("ImmersiveColorSet").as_ptr() as isize),
            SMTO_ABORTIFHUNG,
            1000,
            None,
        )
    };
}

/// Whether the theme is dark, from `AppsUseLightTheme` (0 is dark); `None` when the value
/// is missing.
pub(super) fn dark_from_registry(apps_light: Option<u32>) -> Option<bool> {
    apps_light.map(|light| light == 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apps_light_zero_is_dark() {
        assert_eq!(dark_from_registry(Some(0)), Some(true));
        assert_eq!(dark_from_registry(Some(1)), Some(false));
        assert_eq!(dark_from_registry(None), None);
    }
}
