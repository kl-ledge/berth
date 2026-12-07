//! The typed snapshot the core publishes to the views.
//!
//! Views render it and send intents back; they keep no state of their own.
//! The JSON shape is the contract with the TypeScript side.

use serde::{Deserialize, Serialize};

use crate::bar::{StatusView, TrayView};
use crate::layout::{InstanceId, Size, WidgetKind};
use crate::media::MediaState;
use crate::settings::{Place, Surface};
use crate::weather::WeatherView;

/// The user settings the views may display.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsView {
    /// Tile surface style.
    pub surface: Surface,
    /// Widget scale in percent.
    pub widget_pct: u16,
    /// Whether the layout is locked.
    pub locked: bool,
    /// Whether Berth starts with Windows.
    pub autostart: bool,
    /// Weather location, when chosen.
    pub place: Option<Place>,
    /// Top bar scale in percent.
    pub bar_pct: u16,
    /// Whether a fullscreen window hides the bar on its monitor.
    pub fullscreen_hides_bar: bool,
}

/// The application in front, as the bar names it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveApp {
    /// Name shown in the bar.
    pub name: String,
    /// Identifier of the rendered icon, when one has been produced.
    pub icon_id: Option<String>,
}

/// What the top bar shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BarView {
    /// The application in front; `None` means the desktop.
    pub app: Option<ActiveApp>,
    /// Notification area icons, split for display.
    pub tray: TrayView,
    /// Volume, network and battery.
    pub status: StatusView,
}

/// One widget tile as a view needs it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TileView {
    /// Instance identifier.
    pub id: InstanceId,
    /// Widget kind.
    pub kind: WidgetKind,
    /// Current size.
    pub size: Size,
    /// Every size the tile could take where it is shown, its own included.
    pub can_grow: Vec<Size>,
}

/// Everything the views render.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    /// User settings.
    pub settings: SettingsView,
    /// Shown tiles, by instance id.
    pub tiles: Vec<TileView>,
    /// Weather state.
    pub weather: WeatherView,
    /// Now-playing state, when a media session exists.
    pub media: Option<MediaState>,
    /// Top bar state.
    pub bar: BarView,
    /// Berth version string.
    pub app_version: String,
}
