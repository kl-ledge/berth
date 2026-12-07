//! Commands of the top bar itself: its panel, its scale, fullscreen and the Settings pages
//! of its status group.

use berth_core::core::Refusal;
use berth_shell::SettingsPage;
use serde::Deserialize;
use tauri::{AppHandle, WebviewWindow};

use crate::app;
use crate::bar;

/// Opens or closes the panel area of the calling bar window; another window's call
/// finds no bar under its label and changes nothing.
#[tauri::command]
pub async fn bar_panel(app: AppHandle, window: WebviewWindow, open: bool) {
    let label = window.label().to_owned();
    bar::later(&app, move |_| bar::set_panel(&label, open));
}

/// Whether Windows' acrylic is behind the calling bar window now; `false` for any other
/// window. Synchronous, so that Tauri runs it on the main thread, where the bars live.
#[tauri::command]
pub fn bar_glass(window: WebviewWindow) -> bool {
    bar::glass_of(window.label())
}

/// Sets the top bar scale in percent (snapped and clamped by the core); the reserved
/// space follows.
#[tauri::command]
pub async fn set_bar_pct(app: AppHandle, pct: u16) -> Result<(), Refusal> {
    app::intent(&app, |core| {
        core.set_bar_pct(pct);
        Ok(())
    })
}

/// Chooses whether a fullscreen window hides the bar on its monitor.
#[tauri::command]
pub async fn set_fullscreen_hides_bar(app: AppHandle, on: bool) -> Result<(), Refusal> {
    app::intent(&app, |core| {
        core.set_fullscreen_hides_bar(on);
        Ok(())
    })
}

/// A pictogram of the status group, as the view sends it: `"sound"`, `"network"` or
/// `"battery"`; anything else is rejected by deserialisation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum StatusTarget {
    /// The volume pictogram.
    Sound,
    /// The network pictogram.
    Network,
    /// The battery pictogram.
    Battery,
}

impl From<StatusTarget> for SettingsPage {
    fn from(target: StatusTarget) -> SettingsPage {
        match target {
            StatusTarget::Sound => SettingsPage::Sound,
            StatusTarget::Network => SettingsPage::Network,
            StatusTarget::Battery => SettingsPage::Battery,
        }
    }
}

/// Opens the Windows Settings page of a status pictogram (the owner's choice until lot 4's
/// control center, ADR 0005), without waiting for it.
#[tauri::command]
pub async fn open_status_settings(target: StatusTarget) {
    berth_shell::open_settings_page(target.into());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_targets_map_to_their_settings_page() {
        let parse = |s: &str| serde_json::from_str::<StatusTarget>(s).ok();
        assert_eq!(
            parse(r#""sound""#).map(SettingsPage::from),
            Some(SettingsPage::Sound)
        );
        assert_eq!(
            parse(r#""network""#).map(SettingsPage::from),
            Some(SettingsPage::Network)
        );
        assert_eq!(
            parse(r#""battery""#).map(SettingsPage::from),
            Some(SettingsPage::Battery)
        );
    }

    #[test]
    fn unknown_status_targets_are_rejected() {
        let parse = |s: &str| serde_json::from_str::<StatusTarget>(s).ok();
        assert_eq!(parse(r#""bluetooth""#), None);
        assert_eq!(parse(r#""Sound""#), None);
        assert_eq!(parse("1"), None);
    }
}
