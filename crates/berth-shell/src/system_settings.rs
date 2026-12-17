//! Opens a page of the Windows Settings app by its `ms-settings:` URI.
//!
//! It does not decide which page a click opens beyond the fixed mapping of
//! [`SettingsPage`], and it never waits for the Settings app.

use windows::core::HSTRING;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

use crate::log::log_line;

/// A page of the Windows Settings app that the control center opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsPage {
    /// Sound (`ms-settings:sound`).
    Sound,
    /// Volume mixer (`ms-settings:apps-volume`).
    VolumeMixer,
    /// Network status (`ms-settings:network-status`).
    Network,
    /// Bluetooth and devices (`ms-settings:bluetooth`).
    Bluetooth,
    /// Notifications (`ms-settings:notifications`).
    Notifications,
    /// Power and battery (`ms-settings:powersleep`).
    Power,
}

impl SettingsPage {
    /// The page's URI.
    /// Source: <https://learn.microsoft.com/windows/apps/develop/launch/launch-settings-app#ms-settings-uri-scheme-reference>
    pub fn uri(self) -> &'static str {
        match self {
            SettingsPage::Sound => "ms-settings:sound",
            SettingsPage::VolumeMixer => "ms-settings:apps-volume",
            SettingsPage::Network => "ms-settings:network-status",
            SettingsPage::Bluetooth => "ms-settings:bluetooth",
            SettingsPage::Notifications => "ms-settings:notifications",
            SettingsPage::Power => "ms-settings:powersleep",
        }
    }
}

/// Opens `page` in the Settings app, through the shell, without waiting; a refusal is
/// logged.
pub fn open_settings_page(page: SettingsPage) {
    let uri = HSTRING::from(page.uri());
    // SAFETY: `uri` and the verb are NUL-terminated strings that outlive the call; no
    // owner window.
    let result = unsafe {
        ShellExecuteW(
            None,
            windows::core::w!("open"),
            &uri,
            None,
            None,
            SW_SHOWNORMAL,
        )
    };
    // ShellExecuteW reports success with a value above 32.
    // Source: <https://learn.microsoft.com/windows/win32/api/shellapi/nf-shellapi-shellexecutew>
    if result.0 as isize <= 32 {
        log_line(&format!(
            "settings: {} not opened ({})",
            page.uri(),
            result.0 as isize
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_page_maps_to_its_settings_uri() {
        assert_eq!(SettingsPage::Sound.uri(), "ms-settings:sound");
        assert_eq!(SettingsPage::VolumeMixer.uri(), "ms-settings:apps-volume");
        assert_eq!(SettingsPage::Network.uri(), "ms-settings:network-status");
        assert_eq!(SettingsPage::Bluetooth.uri(), "ms-settings:bluetooth");
        assert_eq!(
            SettingsPage::Notifications.uri(),
            "ms-settings:notifications"
        );
        assert_eq!(SettingsPage::Power.uri(), "ms-settings:powersleep");
    }
}
