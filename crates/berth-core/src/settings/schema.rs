//! Settings types, defaults, clamping, first-run layout and migration.
//!
//! Disk access lives in `store`; this module is pure data.

use serde::{Deserialize, Serialize};

use crate::layout::{Cell, Instance, InstanceId, MonitorId, Size, WidgetKind};
use crate::SETTINGS_VERSION;

/// Smallest allowed widget scale, in percent.
pub const WIDGET_PCT_MIN: u16 = 75;
/// Largest allowed widget scale, in percent.
pub const WIDGET_PCT_MAX: u16 = 150;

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

/// How widget tiles are painted.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Surface {
    /// Solid card.
    #[default]
    Opaque,
    /// Blurred translucent card.
    Translucent,
    /// Liquid-glass card.
    Liquid,
}

impl Surface {
    /// Whether the card is glass: Windows' acrylic behind a see-through tint.
    pub fn is_glass(self) -> bool {
        matches!(self, Surface::Translucent | Surface::Liquid)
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
    /// Tile surface style.
    pub surface: Surface,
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
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            version: SETTINGS_VERSION,
            surface: Surface::Opaque,
            widget_pct: 100,
            locked: false,
            autostart: true,
            place: None,
            instances: Vec::new(),
            next_id: 1,
        }
    }
}

impl Settings {
    /// Default settings with the five starter tiles on the `primary` monitor.
    pub fn first_run(primary: &MonitorId) -> Settings {
        let tiles = [
            (WidgetKind::Clock, Size::Small, 0, 0),
            (WidgetKind::Calendar, Size::Small, 1, 0),
            (WidgetKind::Weather, Size::Wide, 0, 1),
            (WidgetKind::Music, Size::Wide, 0, 2),
            (WidgetKind::Calendar, Size::Wide, 0, 3),
        ];
        let instances: Vec<Instance> = tiles
            .iter()
            .zip(1u32..)
            .map(|(&(kind, size, col, row), id)| Instance {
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

    /// Returns the settings with `widget_pct` brought into `75..=150`.
    pub fn clamped(mut self) -> Settings {
        self.widget_pct = self.widget_pct.clamp(WIDGET_PCT_MIN, WIDGET_PCT_MAX);
        self
    }
}

/// Upgrades a settings document written at schema version `from` to the
/// current [`Settings`], clamping out-of-range values.
///
/// # Errors
///
/// [`SettingsError::UnsupportedVersion`] when no migration exists for `from`,
/// [`SettingsError::Json`] when the document does not match the schema.
pub fn migrate(value: serde_json::Value, from: u32) -> Result<Settings, SettingsError> {
    match from {
        1 => Ok(serde_json::from_value::<Settings>(value)?.clamped()),
        other => Err(SettingsError::UnsupportedVersion(other)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn primary() -> MonitorId {
        MonitorId("primary".into())
    }

    #[test]
    fn first_run_has_five_tiles_on_primary() {
        let s = Settings::first_run(&primary());
        let got: Vec<_> = s
            .instances
            .iter()
            .map(|i| (i.id.0, i.kind, i.size, i.cell.col, i.cell.row))
            .collect();
        assert_eq!(
            got,
            vec![
                (1, WidgetKind::Clock, Size::Small, 0, 0),
                (2, WidgetKind::Calendar, Size::Small, 1, 0),
                (3, WidgetKind::Weather, Size::Wide, 0, 1),
                (4, WidgetKind::Music, Size::Wide, 0, 2),
                (5, WidgetKind::Calendar, Size::Wide, 0, 3),
            ]
        );
        assert!(s.instances.iter().all(|i| i.monitor == primary()));
        assert_eq!(s.next_id, 6);
        assert_eq!(s.version, SETTINGS_VERSION);
        assert_eq!(s.widget_pct, 100);
        assert!(s.autostart && !s.locked && s.place.is_none());
    }

    #[test]
    fn widget_pct_is_clamped() {
        let low = migrate(serde_json::json!({"version":1,"widgetPct":20}), 1).unwrap();
        let high = migrate(serde_json::json!({"version":1,"widgetPct":400}), 1).unwrap();
        assert_eq!((low.widget_pct, high.widget_pct), (75, 150));
    }

    #[test]
    fn unknown_version_has_no_migration() {
        let err = migrate(serde_json::json!({}), 0).unwrap_err();
        assert!(matches!(err, SettingsError::UnsupportedVersion(0)));
    }

    #[test]
    fn wire_format_is_camel_case() {
        let json = serde_json::to_value(Settings::default()).unwrap();
        assert_eq!(json["widgetPct"], 100);
        assert_eq!(json["surface"], "opaque");
        assert!(json["nextId"].is_number());
    }

    #[test]
    fn translucent_and_liquid_are_glass_opaque_is_not() {
        assert!(!Surface::Opaque.is_glass());
        assert!(Surface::Translucent.is_glass());
        assert!(Surface::Liquid.is_glass());
    }
}
