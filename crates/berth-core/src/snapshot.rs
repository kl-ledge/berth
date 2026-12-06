//! The typed snapshot the core publishes to the views.
//!
//! Views render it and send intents back; they keep no state of their own.
//! The JSON shape is the contract with the TypeScript side.

use serde::{Deserialize, Serialize};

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
    /// Berth version string.
    pub app_version: String,
}
