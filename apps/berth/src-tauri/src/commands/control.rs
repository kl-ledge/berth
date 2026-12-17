//! Commands of the control center: volume, audio output, Bluetooth, dark mode, the
//! brightness of the calling bar's screen, and the Windows Settings pages it links to.
//!
//! The system switches are handed to berth-shell's `StatusWatcher` and the brightness to
//! [`brightness`], which run them on their own threads: no command waits for the system,
//! and the new state comes back through the next reading, never as a return value.

use berth_shell::{Control, SettingsPage, StatusWatcher};
use serde::Deserialize;
use tauri::{AppHandle, Manager, WebviewWindow};

use crate::bar;
use crate::brightness;
use crate::panel;

/// Sets the default output's volume; over 100 counts as 100.
#[tauri::command]
pub async fn set_volume(app: AppHandle, percent: u8) {
    control(&app, Control::SetVolume(percent.min(100)));
}

/// Makes the output with endpoint id `id` the default one; an unknown id is ignored.
#[tauri::command]
pub async fn set_audio_output(app: AppHandle, id: String) {
    control(&app, Control::SetOutput(id));
}

/// Switches the Bluetooth radio on or off; a refusal is only logged.
#[tauri::command]
pub async fn set_bluetooth(app: AppHandle, on: bool) {
    control(&app, Control::SetBluetooth(on));
}

/// Switches apps and the system to the dark theme or back.
#[tauri::command]
pub async fn set_dark_mode(app: AppHandle, on: bool) {
    control(&app, Control::SetDarkMode(on));
}

/// Sets the brightness of the calling bar's screen (the screen of the bar the panel
/// window hangs from), in percent. Nothing happens for another window, nor for a
/// screen not read yet or that does not answer.
#[tauri::command]
pub async fn set_brightness(app: AppHandle, window: WebviewWindow, percent: u8) {
    let label = window.label().to_owned();
    bar::later(&app, move |app| {
        if let Some(monitor) = panel::monitor_of(&label) {
            brightness::set(app, &monitor, percent);
        }
    });
}

/// Reads the brightness of the calling bar's (or panel's) screen again; the snapshot carries the answer.
#[tauri::command]
pub async fn read_brightness(app: AppHandle, window: WebviewWindow) {
    let label = window.label().to_owned();
    bar::later(&app, move |app| {
        if let Some(monitor) = panel::monitor_of(&label) {
            brightness::read(app, [monitor]);
        }
    });
}

/// A Windows Settings page the control center links to, as the view names it:
/// `"sound"`, `"volumeMixer"`, `"network"`, `"bluetooth"`, `"notifications"` or `"power"`;
/// anything else is rejected by deserialisation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SystemPage {
    /// Sound.
    Sound,
    /// Volume mixer.
    VolumeMixer,
    /// Network status.
    Network,
    /// Bluetooth and devices.
    Bluetooth,
    /// Notifications.
    Notifications,
    /// Power and battery.
    Power,
}

impl From<SystemPage> for SettingsPage {
    fn from(page: SystemPage) -> SettingsPage {
        match page {
            SystemPage::Sound => SettingsPage::Sound,
            SystemPage::VolumeMixer => SettingsPage::VolumeMixer,
            SystemPage::Network => SettingsPage::Network,
            SystemPage::Bluetooth => SettingsPage::Bluetooth,
            SystemPage::Notifications => SettingsPage::Notifications,
            SystemPage::Power => SettingsPage::Power,
        }
    }
}

/// Opens `page` in the Windows Settings app, without waiting for it.
#[tauri::command]
pub async fn open_system_page(page: SystemPage) {
    berth_shell::open_settings_page(page.into());
}

/// Hands `control` to the status watcher; without one (it failed to start, which is
/// logged) the control center has nothing to act on.
fn control(app: &AppHandle, control: Control) {
    if let Some(watcher) = app.try_state::<StatusWatcher>() {
        watcher.control(control);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use berth_shell::SettingsPage;

    fn parse(s: &str) -> Option<SystemPage> {
        serde_json::from_str::<SystemPage>(s).ok()
    }

    #[test]
    fn system_pages_map_to_their_settings_page() {
        let pages = [
            (r#""sound""#, SettingsPage::Sound),
            (r#""volumeMixer""#, SettingsPage::VolumeMixer),
            (r#""network""#, SettingsPage::Network),
            (r#""bluetooth""#, SettingsPage::Bluetooth),
            (r#""notifications""#, SettingsPage::Notifications),
            (r#""power""#, SettingsPage::Power),
        ];
        for (text, page) in pages {
            assert_eq!(parse(text).map(SettingsPage::from), Some(page), "{text}");
        }
    }

    #[test]
    fn unknown_system_pages_are_rejected() {
        assert_eq!(parse(r#""battery""#), None);
        assert_eq!(parse(r#""Sound""#), None);
        assert_eq!(parse("1"), None);
    }
}
