//! Settings types, defaults, clamping and first-run layout.
//!
//! Disk access lives in `store`; this module is pure data.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::aircraft::AircraftSettings;
use crate::appearance::accent::{parse_hex, AccentChoice};
use crate::bar::TrayKey;
use crate::dock::{default_dock, DockApps, DockEntry, DockScreens};
use crate::external::Values;
use crate::files::FileManager;
use crate::layout::{Cell, Instance, InstanceId, MonitorId, Size, WidgetKind};
use crate::lol::LolSettings;
use crate::mercedes::MercedesSettings;
use crate::SETTINGS_VERSION;

use super::transparency::{SurfacePart, Transparency};

/// Smallest allowed widget scale, in percent.
pub const WIDGET_PCT_MIN: u16 = 75;
/// Largest allowed widget scale, in percent.
pub const WIDGET_PCT_MAX: u16 = 150;
/// Smallest allowed top bar scale, in percent.
pub const BAR_PCT_MIN: u16 = 75;
/// Largest allowed top bar scale, in percent.
pub const BAR_PCT_MAX: u16 = 150;

/// Smallest allowed dock scale, in percent.
pub const DOCK_PCT_MIN: u16 = 75;
/// Largest allowed dock scale, in percent.
pub const DOCK_PCT_MAX: u16 = 150;
/// Smallest allowed gap between dock icons, in pixels.
pub const DOCK_GAP_MIN: u16 = 4;
/// Largest allowed gap between dock icons, in pixels.
pub const DOCK_GAP_MAX: u16 = 24;

/// Smallest allowed margin around placed windows, in pixels.
pub const WINDOW_GAP_MIN: u16 = 0;
/// Largest allowed margin around placed windows, in pixels.
pub const WINDOW_GAP_MAX: u16 = 24;
/// Margin around placed windows by default, in pixels.
pub const WINDOW_GAP_DEFAULT: u16 = 10;

/// Errors raised while reading, writing or migrating settings.
#[derive(Debug, thiserror::Error)]
pub enum SettingsError {
    /// The file could not be read, written or renamed.
    #[error("settings file I/O failed: {0}")]
    Io(#[from] std::io::Error),
    /// The content is not valid settings JSON.
    #[error("settings JSON is invalid: {0}")]
    Json(#[from] serde_json::Error),
    /// No migration exists for this schema version.
    #[error("no migration from settings version {0}")]
    UnsupportedVersion(u32),
}

/// The theme Berth wears in its own windows, whatever Windows wears.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeChoice {
    /// Follows the Windows theme.
    #[default]
    Auto,
    /// Always light.
    Light,
    /// Always dark.
    Dark,
}

/// How much Berth's windows move.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Motion {
    /// As Windows says: CSS follows `prefers-reduced-motion`, the dock's slide follows
    /// Windows' « Animation effects ».
    #[default]
    System,
    /// No movement (slide, magnifier, reorder, rising name, sliding switch knob); the
    /// 150 ms fades and colour changes stay.
    Reduced,
    /// Everything is instant.
    None,
}

/// When the dock steps aside (« Masquer le dock »). A dock hidden this way comes back
/// while the pointer touches the bottom of its screen (`dock::reveal_step`); a fullscreen
/// window hides it whatever the mode, with no way back.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DockHide {
    /// « Fenêtre agrandie »: while the window in front is maximized on its screen, as
    /// before.
    #[default]
    Maximized,
    /// « Fenêtre qui le touche »: also while the window in front, not one of Berth's,
    /// crosses the dock's plate.
    Touching,
    /// « Toujours »: always, and its strip is left to the tiles and the placed windows.
    Always,
}

/// How Berth's windows are painted, derived from what the windows wear
/// ([`Settings::surface`]); never stored.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Surface {
    /// Solid card: a transparency of 0.
    #[default]
    Opaque,
    /// Blurred translucent card: above 0.
    Translucent,
}

impl Surface {
    /// The surface a transparency of `pct` percent gives: opaque at 0, glass above.
    pub fn of_pct(pct: u16) -> Surface {
        if pct == 0 {
            Surface::Opaque
        } else {
            Surface::Translucent
        }
    }

    /// Whether the card is glass: Windows' blur behind a see-through tint.
    pub fn is_glass(self) -> bool {
        self == Surface::Translucent
    }
}

/// The place weather is looked up for.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Place {
    /// City name.
    pub name: String,
    /// Region or country shown next to the name.
    pub region: String,
    /// Latitude in degrees.
    pub latitude: f64,
    /// Longitude in degrees.
    pub longitude: f64,
}

/// Everything Berth persists between runs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// Schema version of the file.
    pub version: u32,
    /// The theme of Berth's windows; Windows' own theme is never touched.
    pub theme: ThemeChoice,
    /// The accent colour of Berth's windows.
    pub accent: AccentChoice,
    /// The free colour behind the « Personnalisée » accent, as `#rrggbb`.
    pub accent_custom: String,
    /// How see-through each part is, from opaque (0) to no background (100).
    pub transparency: Transparency,
    /// How much Berth's windows move.
    pub motion: Motion,
    /// Widget scale in percent, within `75..=150`.
    pub widget_pct: u16,
    /// Whether the layout is locked against moves and removals.
    pub locked: bool,
    /// Whether Berth starts with Windows.
    pub autostart: bool,
    /// Weather location, when chosen.
    pub place: Option<Place>,
    /// Placed widget instances.
    pub instances: Vec<Instance>,
    /// Identifier the next added instance receives.
    pub next_id: u32,
    /// Top bar scale in percent, within `75..=150`.
    pub bar_pct: u16,
    /// Whether the top bar hides while a window is fullscreen.
    pub fullscreen_hides_bar: bool,
    /// Tray icons pinned to the bar, in bar order.
    pub tray_pinned: Vec<TrayKey>,
    /// Dock scale in percent, within `75..=150`.
    pub dock_pct: u16,
    /// Gap between dock icons in pixels, within `4..=24`.
    pub dock_gap: u16,
    /// Whether dock icons grow under the pointer.
    pub dock_magnify: bool,
    /// Pinned dock entries, in dock order.
    pub dock: Vec<DockEntry>,
    /// Whether the dock shows on the primary screen only or on every screen.
    pub dock_screens: DockScreens,
    /// Which open apps each screen's dock shows.
    pub dock_apps: DockApps,
    /// When the dock steps aside.
    pub dock_hide: DockHide,
    /// The file manager behind the dock's Files slot and "show in folder".
    pub file_manager: FileManager,
    /// Whether Berth registers its global search shortcut.
    pub search_hotkey: bool,
    /// Margin around windows placed by Berth in pixels, within `0..=24`.
    pub window_gap: u16,
    /// The aircraft widget's position, radius and adsb.lol key.
    pub aircraft: AircraftSettings,
    /// The League of Legends widget's ranked queue.
    pub lol: LolSettings,
    /// The Mercedes me account, its cars and the chosen one (no token).
    pub mercedes: MercedesSettings,
    /// Widgets shown in the middle of the top bar, in bar order, independent of the tiles.
    pub bar_widgets: Vec<WidgetKind>,
    /// The newest version whose « Quoi de neuf » was shown or skipped; `None` for a file written before schema 18.
    pub last_seen_version: Option<String>,
    /// Setting values of installed widgets, by widget id; kept while a widget is in error.
    pub external: BTreeMap<String, Values>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            version: SETTINGS_VERSION,
            theme: ThemeChoice::Auto,
            accent: AccentChoice::Coral,
            accent_custom: DEFAULT_ACCENT_CUSTOM.to_owned(),
            transparency: Transparency::default(),
            motion: Motion::System,
            widget_pct: 100,
            locked: false,
            autostart: true,
            place: None,
            instances: Vec::new(),
            next_id: 1,
            bar_pct: 100,
            fullscreen_hides_bar: true,
            tray_pinned: Vec::new(),
            dock_pct: 100,
            dock_gap: 12,
            dock_magnify: true,
            dock: default_dock(),
            dock_screens: DockScreens::Primary,
            dock_apps: DockApps::All,
            dock_hide: DockHide::Maximized,
            file_manager: FileManager::default(),
            search_hotkey: true,
            window_gap: WINDOW_GAP_DEFAULT,
            aircraft: AircraftSettings::default(),
            lol: LolSettings::default(),
            mercedes: MercedesSettings::default(),
            bar_widgets: Vec::new(),
            last_seen_version: None,
            external: BTreeMap::new(),
        }
    }
}

impl Settings {
    /// The surface Berth's menus and windows wear: opaque when theirs is at 0, glass otherwise.
    pub fn surface(&self) -> Surface {
        Surface::of_pct(self.transparency.of(SurfacePart::Windows))
    }

    /// The surface the windows of `part` are dressed in: opaque when it is bare (at 100),
    /// since Windows then has nothing to blur, else [`Settings::surface`].
    pub fn surface_of(&self, part: SurfacePart) -> Surface {
        if self.transparency.of(part) == 100 {
            Surface::Opaque
        } else {
            self.surface()
        }
    }

    /// Default settings with the five starter tiles on the `primary` monitor.
    pub fn first_run(primary: &MonitorId) -> Settings {
        let tiles = [
            (WidgetKind::from_static("clock"), Size::SMALL, 0, 0),
            (WidgetKind::from_static("calendar"), Size::SMALL, 1, 0),
            (WidgetKind::from_static("weather"), Size::WIDE, 0, 1),
            (WidgetKind::from_static("music"), Size::WIDE, 0, 2),
            (WidgetKind::from_static("calendar"), Size::WIDE, 0, 3),
        ];
        let instances: Vec<Instance> = tiles
            .into_iter()
            .zip(1u32..)
            .map(|((kind, size, col, row), id)| Instance {
                id: InstanceId(id),
                kind,
                size,
                monitor: primary.clone(),
                cell: Cell { col, row },
            })
            .collect();
        Settings {
            next_id: instances.len() as u32 + 1,
            instances,
            ..Settings::default()
        }
    }

    /// Returns the settings with the scale, gap and aircraft fields brought into their ranges,
    /// and the bar's widgets cleaned ([`bar_widgets`]).
    pub fn clamped(mut self) -> Settings {
        self.transparency = self.transparency.clamped();
        self.widget_pct = self.widget_pct.clamp(WIDGET_PCT_MIN, WIDGET_PCT_MAX);
        self.bar_pct = self.bar_pct.clamp(BAR_PCT_MIN, BAR_PCT_MAX);
        self.dock_pct = self.dock_pct.clamp(DOCK_PCT_MIN, DOCK_PCT_MAX);
        self.dock_gap = self.dock_gap.clamp(DOCK_GAP_MIN, DOCK_GAP_MAX);
        self.window_gap = self.window_gap.clamp(WINDOW_GAP_MIN, WINDOW_GAP_MAX);
        if parse_hex(&self.accent_custom).is_none() {
            self.accent_custom = DEFAULT_ACCENT_CUSTOM.to_owned();
        }
        self.aircraft = self.aircraft.clamped();
        self.bar_widgets = bar_widgets(self.bar_widgets);
        self
    }
}

/// The free accent colour until the user picks one: Berth's own coral.
pub const DEFAULT_ACCENT_CUSTOM: &str = "#d6543d";

/// The most widgets the top bar holds; past it the list is cut, which only a hand-edited
/// file reaches (the settings page offers fewer kinds).
pub const BAR_WIDGETS_MAX: usize = 8;

/// `kinds` without invalid names (a hand-edited file) or repeats, first one kept, cut at
/// [`BAR_WIDGETS_MAX`]. A kind no view knows is kept: the bar skips it, and a later build
/// may know it.
pub fn bar_widgets(kinds: Vec<WidgetKind>) -> Vec<WidgetKind> {
    let mut kept: Vec<WidgetKind> = Vec::new();
    for kind in kinds {
        if WidgetKind::parse(kind.as_str()).is_some() && !kept.contains(&kind) {
            kept.push(kind);
        }
    }
    kept.truncate(BAR_WIDGETS_MAX);
    kept
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{TransparencyMode, TransparencySlider};

    fn primary() -> MonitorId {
        MonitorId("primary".into())
    }

    #[test]
    fn first_run_has_five_tiles_on_primary() {
        let s = Settings::first_run(&primary());
        let got: Vec<_> = s
            .instances
            .iter()
            .map(|i| (i.id.0, i.kind.clone(), i.size, i.cell.col, i.cell.row))
            .collect();
        assert_eq!(
            got,
            vec![
                (1, WidgetKind::from_static("clock"), Size::SMALL, 0, 0),
                (2, WidgetKind::from_static("calendar"), Size::SMALL, 1, 0),
                (3, WidgetKind::from_static("weather"), Size::WIDE, 0, 1),
                (4, WidgetKind::from_static("music"), Size::WIDE, 0, 2),
                (5, WidgetKind::from_static("calendar"), Size::WIDE, 0, 3),
            ]
        );
        assert!(s.instances.iter().all(|i| i.monitor == primary()));
        assert_eq!(s.next_id, 6);
        assert_eq!(s.version, SETTINGS_VERSION);
        assert_eq!(s.widget_pct, 100);
        assert!(s.autostart && !s.locked && s.place.is_none());
    }

    #[test]
    fn wire_format_is_camel_case() {
        let json = serde_json::to_value(Settings::default()).unwrap();
        assert_eq!(json["widgetPct"], 100);
        assert!(
            json.get("surface").is_none(),
            "surface is derived, never written"
        );
        assert!(json["nextId"].is_number());
    }

    #[test]
    fn translucent_is_glass_opaque_is_not() {
        assert!(!Surface::Opaque.is_glass());
        assert!(Surface::Translucent.is_glass());
    }

    #[test]
    fn default_settings_are_opaque() {
        let s = Settings::default();
        assert_eq!(s.transparency, Transparency::default());
        assert_eq!(s.surface(), Surface::Opaque);
    }

    #[test]
    fn the_windows_alone_give_the_surface() {
        let at = |slider, pct| {
            let mut s = Settings::default();
            s.transparency.mode = TransparencyMode::Separate;
            s.transparency.set(slider, pct);
            s.surface()
        };
        assert_eq!(at(TransparencySlider::Windows, 0), Surface::Opaque);
        assert_eq!(at(TransparencySlider::Windows, 1), Surface::Translucent);
        assert_eq!(at(TransparencySlider::Windows, 100), Surface::Translucent);
        assert_eq!(at(TransparencySlider::Dock, 60), Surface::Opaque);
    }

    #[test]
    fn surface_of_a_bare_part_is_opaque_whatever_the_windows_wear() {
        use SurfacePart::{Dock, Topbar, Widgets};
        for windows in [0, 1, 100] {
            let mut s = Settings::default();
            s.transparency.mode = TransparencyMode::Separate;
            s.transparency.windows = windows;
            s.transparency.dock = 100;
            assert_eq!(s.surface_of(Dock), Surface::Opaque);
            assert_eq!(s.surface_of(Topbar), s.surface());
            assert_eq!(s.surface_of(Widgets), s.surface());
        }
    }

    #[test]
    fn defaults_have_bar_at_100_and_fullscreen_hiding() {
        let s = Settings::default();
        assert_eq!(s.bar_pct, 100);
        assert!(s.fullscreen_hides_bar);
        assert!(s.tray_pinned.is_empty());
    }

    #[test]
    fn wire_format_names_bar_fields_in_camel_case() {
        let mut s = Settings::default();
        s.tray_pinned.push(TrayKey("a".into()));
        let json = serde_json::to_value(s).unwrap();
        assert_eq!(json["barPct"], 100);
        assert_eq!(json["fullscreenHidesBar"], true);
        assert_eq!(json["trayPinned"], serde_json::json!(["a"]));
    }

    #[test]
    fn defaults_have_a_dock_with_file_explorer() {
        let s = Settings::default();
        assert_eq!((s.dock_pct, s.dock_gap, s.dock_magnify), (100, 12, true));
        assert_eq!(s.dock, default_dock());
        assert_eq!(s.dock_screens, DockScreens::Primary);
    }

    #[test]
    fn dock_pct_and_gap_are_clamped() {
        let mut low = Settings::default();
        (low.dock_pct, low.dock_gap) = (20, 0);
        let mut high = Settings::default();
        (high.dock_pct, high.dock_gap) = (400, 99);
        let (low, high) = (low.clamped(), high.clamped());
        assert_eq!((low.dock_pct, low.dock_gap), (75, 4));
        assert_eq!((high.dock_pct, high.dock_gap), (150, 24));
    }

    #[test]
    fn wire_format_names_dock_fields_in_camel_case() {
        let mut s = Settings::default();
        s.dock.push(DockEntry::Separator);
        let json = serde_json::to_value(s).unwrap();
        assert_eq!(json["dockPct"], 100);
        assert_eq!(json["dockGap"], 12);
        assert_eq!(json["dockMagnify"], true);
        assert_eq!(json["dockScreens"], "primary");
        assert_eq!(json["dock"][0], serde_json::json!({"kind": "files"}));
        assert_eq!(json["dock"][1], serde_json::json!({"kind": "separator"}));
    }

    #[test]
    fn theme_wire_format_is_lowercase() {
        let mut s = Settings::default();
        assert_eq!(s.theme, ThemeChoice::Auto);
        assert_eq!(serde_json::to_value(&s).unwrap()["theme"], "auto");
        s.theme = ThemeChoice::Dark;
        assert_eq!(serde_json::to_value(&s).unwrap()["theme"], "dark");
        let back: Settings = serde_json::from_value(serde_json::json!({"theme": "light"})).unwrap();
        assert_eq!(back.theme, ThemeChoice::Light);
    }

    #[test]
    fn clamped_resets_a_bad_custom_hex() {
        let s = Settings {
            accent_custom: "not a colour".into(),
            ..Settings::default()
        }
        .clamped();
        assert_eq!(s.accent_custom, "#d6543d");
        let ok = Settings {
            accent_custom: "#1a2b3c".into(),
            ..Settings::default()
        }
        .clamped();
        assert_eq!(ok.accent_custom, "#1a2b3c");
    }

    #[test]
    fn motion_defaults_to_system_and_is_lowercase_on_the_wire() {
        assert_eq!(Settings::default().motion, Motion::System);
        for (motion, wire) in [
            (Motion::System, "system"),
            (Motion::Reduced, "reduced"),
            (Motion::None, "none"),
        ] {
            let s = Settings {
                motion,
                ..Settings::default()
            };
            let json = serde_json::to_value(&s).unwrap();
            assert_eq!(json["motion"], wire);
            let back: Settings = serde_json::from_value(json).unwrap();
            assert_eq!(back.motion, motion);
        }
    }

    #[test]
    fn dock_hide_defaults_to_maximized_and_is_lowercase_on_the_wire() {
        assert_eq!(Settings::default().dock_hide, DockHide::Maximized);
        for (dock_hide, wire) in [
            (DockHide::Maximized, "maximized"),
            (DockHide::Touching, "touching"),
            (DockHide::Always, "always"),
        ] {
            let s = Settings {
                dock_hide,
                ..Settings::default()
            };
            let json = serde_json::to_value(&s).unwrap();
            assert_eq!(json["dockHide"], wire);
            let back: Settings = serde_json::from_value(json).unwrap();
            assert_eq!(back.dock_hide, dock_hide);
        }
    }

    #[test]
    fn clamp_transparency() {
        let mut high = Settings::default();
        high.transparency.all = 150;
        high.transparency.dock = 101;
        high.transparency.windows = 40;
        let t = high.clamped().transparency;
        assert_eq!((t.all, t.dock, t.windows), (100, 100, 40));
    }

    #[test]
    fn accent_wire_format_is_lowercase() {
        let s = Settings::default();
        let json = serde_json::to_value(&s).unwrap();
        assert_eq!(
            (json["accent"].as_str(), json["accentCustom"].as_str()),
            (Some("coral"), Some("#d6543d"))
        );
    }
}
