//! Opens a page of the Windows Settings app by its `ms-settings:` URI.
//!
//! It does not decide which page a click opens beyond the fixed mapping of
//! [`SettingsPage`], and it never waits for the Settings app.

use crate::shell_open::shell_open;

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
        }
    }
}

/// Opens `page` in the Settings app, through the shell, without waiting; a refusal is
/// logged.
pub fn open_settings_page(page: SettingsPage) {
    shell_open(page.uri(), "settings");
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
    }
}
