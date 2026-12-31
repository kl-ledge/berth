//! The typed snapshot the core publishes to the views.
//!
//! Views render it and send intents back; they keep no state of their own.
//! The JSON shape is the contract with the TypeScript side.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::appearance::accent::{AccentChoice, AccentView};
use crate::bar::{BarPanelView, MonitorBrightness, StatusView, TrayView};
use crate::dock::{DockApps, DockScreens, DockView};
use crate::external::bar::BarState;
use crate::external::life::State;
use crate::external::{Access, SettingSpec, Values};
use crate::layout::{InstanceId, Size, WidgetKind};
use crate::media::MediaState;
use crate::settings::{
    DockHide, Motion, Place, Surface, ThemeChoice, Transparency, WornTransparency,
};
use crate::update::UpdateView;
use crate::weather::WeatherView;

/// The user settings the views may display.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsView {
    /// The surface Berth's windows wear, derived from `worn.windows` (0 opaque, else glass).
    pub surface: Surface,
    /// The theme of Berth's windows.
    pub theme: ThemeChoice,
    /// The accent colour chosen.
    pub accent: AccentChoice,
    /// The free colour behind the « Personnalisée » accent, as `#rrggbb`.
    pub accent_custom: String,
    /// The transparency as stored: the mode, the common value and each part's own.
    pub transparency: Transparency,
    /// The transparency each part wears, the mode applied.
    pub worn: WornTransparency,
    /// How much Berth's windows move.
    pub motion: Motion,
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
    /// Dock scale in percent.
    pub dock_pct: u16,
    /// Gap between dock icons in pixels.
    pub dock_gap: u16,
    /// Whether dock icons grow under the pointer.
    pub dock_magnify: bool,
    /// Whether the dock shows on the primary screen only or on every screen.
    pub dock_screens: DockScreens,
    /// Which open apps each screen's dock shows.
    pub dock_apps: DockApps,
    /// When the dock steps aside.
    pub dock_hide: DockHide,
    /// Whether Berth registers its global search shortcut.
    pub search_hotkey: bool,
    /// Margin around windows placed by Berth in pixels.
    pub window_gap: u16,
    /// The aircraft widget's settings, without its key.
    pub aircraft: crate::aircraft::AircraftSettingsView,
    /// The League of Legends widget's settings.
    pub lol: crate::lol::LolSettings,
    /// The Mercedes me account's settings, without the VINs.
    pub mercedes: crate::mercedes::MercedesSettingsView,
    /// Widgets shown in the middle of the top bar, in bar order.
    pub bar_widgets: Vec<WidgetKind>,
    /// The file manager behind the Files slot and the search's "show in folder".
    pub file_manager: crate::files::FileManager,
    /// Whether the Files slot is in the dock.
    pub files_in_dock: bool,
}

/// Whether the search shortcut is registered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HotkeyState {
    /// Registered and working.
    Active,
    /// Another program already holds the shortcut.
    Taken,
    /// Not registered: disabled by the user or not yet attempted.
    Off,
}

/// What the search settings page shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchView {
    /// State of the global shortcut.
    pub hotkey: HotkeyState,
}

/// The application in front, as the bar names it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveApp {
    /// Name shown in the bar.
    pub name: String,
    /// Identifier of the rendered icon, when one has been produced.
    pub icon_id: Option<String>,
    /// Whether it is Windows' Start menu, or its search: a name only, no application to
    /// act on.
    pub start_menu: bool,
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
    /// One entry per connected monitor, in monitor order.
    pub brightness: Vec<MonitorBrightness>,
    /// The open bar panel, so that its button shows pressed; `None` while none is.
    pub panel: Option<BarPanelView>,
}

/// One widget tile as a view needs it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TileView {
    /// Instance identifier.
    pub id: InstanceId,
    /// Widget kind.
    pub kind: WidgetKind,
    /// The size shown, which may not be the stored one (a small screen, a size the widget
    /// no longer allows).
    pub size: Size,
    /// The sizes the pill and the menu offer, in order.
    pub sizes: Vec<Size>,
    /// Those of `sizes` with room where the tile is shown.
    pub can_grow: Vec<Size>,
    /// Whether the resize handle shows: several sizes, and the layout not locked.
    pub resizable: bool,
}

/// What the views dress themselves with, resolved from the settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotAppearance {
    /// The accent in both themes, resolved with the Windows palette when it is the choice.
    pub accent: AccentView,
    /// The accent the « Windows » choice would give each theme, read from Windows whatever
    /// the choice, for the Windows swatch; `None` when Windows gave no palette.
    pub system_accent: Option<SystemAccent>,
}

/// The Windows accent as each theme would wear it, as `#rrggbb` strings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemAccent {
    /// The accent of the light theme.
    pub light: String,
    /// The accent of the dark theme.
    pub dark: String,
}

/// The smallest and the largest size of a widget that takes every size between them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SizeRange {
    /// The fewest columns and rows.
    pub min: Size,
    /// The most columns and rows.
    pub max: Size,
}

/// An installed widget in the top bar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExternalBar {
    /// What its line shows, in a few words.
    pub hint: String,
    /// The line, or why there is none.
    pub state: BarState,
    /// How many times it asked for the eye.
    pub flashes: u32,
    /// How many times its view was loaded again with the same files: asked by the person, back
    /// in the bar, or allowed again. The view's lines come with it.
    pub attempt: u32,
}

/// One installed widget, or a folder that could not be read as one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExternalView {
    /// The folder's name, the widget's kind when `error` is `None`.
    pub id: String,
    /// Name shown; the folder's name in error.
    pub name: String,
    /// One-line description; empty in error.
    pub description: String,
    /// The author's version label.
    pub version: Option<String>,
    /// The author's name.
    pub author: Option<String>,
    /// SVG path on a 24 × 24 box.
    pub icon: Option<String>,
    /// The sizes the pill and the menu offer; empty in error.
    pub sizes: Vec<Size>,
    /// The ends of its sizes; `None` when it lists them, and in error.
    pub size_range: Option<SizeRange>,
    /// Settings, in the order declared.
    pub settings: Vec<SettingSpec>,
    /// Ids of the settings not to show now, for the value of another.
    pub hidden: Vec<String>,
    /// A sentence shown under the settings.
    pub note: Option<String>,
    /// What it asks to be allowed; `None` when it needs no agreement, and in error.
    pub access: Option<Access>,
    /// Whether it may run: it asks nothing, or the person agreed to all it asks.
    pub allowed: bool,
    /// Whether it waits for a new agreement, the person having allowed an earlier version:
    /// its settings and secrets are kept meanwhile. `false` in error.
    pub allowed_before: bool,
    /// Whether that earlier one said the same version: the widget was replaced or changed.
    pub replaced: bool,
    /// Whether Windows keeps a key or an account under its name, even one that `settings` no
    /// longer has, and in error too.
    pub keeps_secrets: bool,
    /// What its program does; `None` when it has none, and in error.
    pub program: Option<State>,
    /// Its line in the top bar; `None` when it gives none, and in error.
    pub bar: Option<ExternalBar>,
    /// The value of every setting, defaults filled in, for the settings page. A line of the
    /// program has none.
    pub values: Values,
    /// The values as the widget itself receives them: its places resolved, or `null` until the
    /// person agrees. A view is never given `values`.
    pub given: Values,
    /// The French line saying why the folder is not a widget.
    pub error: Option<String>,
    /// Changes when the folder's files do.
    pub revision: u32,
}

/// Everything the views render.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    /// User settings.
    pub settings: SettingsView,
    /// The colours the views wear.
    pub appearance: SnapshotAppearance,
    /// Shown tiles, by instance id.
    pub tiles: Vec<TileView>,
    /// Weather state.
    pub weather: WeatherView,
    /// Now-playing state, when a media session exists.
    pub media: Option<MediaState>,
    /// Top bar state.
    pub bar: BarView,
    /// Dock state.
    pub dock: DockView,
    /// Search state.
    pub search: SearchView,
    /// Per-widget data, by kind; each widget owns the shape of its entry.
    pub widgets: BTreeMap<WidgetKind, serde_json::Value>,
    /// Installed widgets, by name; folders in error last.
    pub external: Vec<ExternalView>,
    /// Berth version string.
    pub app_version: String,
    /// Where Berth's own update stands.
    pub update: UpdateView,
    /// The version « Voir » opens in the « Quoi de neuf » window, when notes exist.
    pub whats_new: Option<String>,
}
