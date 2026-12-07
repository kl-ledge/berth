//! Upgrades older settings documents to the current schema.
//!
//! Each step moves a document one version forward; this module never touches
//! the disk.

use super::schema::{Settings, SettingsError};
use crate::SETTINGS_VERSION;

/// Upgrades a settings document written at schema version `from` to the
/// current [`Settings`], clamping out-of-range values.
///
/// Version 1 documents lack the top bar fields and version 2 documents lack the
/// dock fields; they take their defaults.
///
/// # Errors
///
/// [`SettingsError::UnsupportedVersion`] when no migration exists for `from`,
/// [`SettingsError::Json`] when the document does not match the schema.
pub fn migrate(value: serde_json::Value, from: u32) -> Result<Settings, SettingsError> {
    match from {
        1..=SETTINGS_VERSION => {
            let mut settings = serde_json::from_value::<Settings>(value)?.clamped();
            settings.version = SETTINGS_VERSION;
            Ok(settings)
        }
        other => Err(SettingsError::UnsupportedVersion(other)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn bar_pct_is_clamped() {
        let low = migrate(serde_json::json!({"version":2,"barPct":20}), 2).unwrap();
        let high = migrate(serde_json::json!({"version":2,"barPct":400}), 2).unwrap();
        assert_eq!((low.bar_pct, high.bar_pct), (75, 150));
    }

    #[test]
    fn v1_document_migrates_with_bar_defaults() {
        let s = migrate(serde_json::json!({"version":1,"widgetPct":120}), 1).unwrap();
        assert_eq!(s.version, 3);
        assert_eq!(s.widget_pct, 120);
        assert_eq!(s.bar_pct, 100);
        assert!(s.fullscreen_hides_bar);
        assert!(s.tray_pinned.is_empty());
    }

    #[test]
    fn v2_document_migrates_with_dock_defaults() {
        let s = migrate(serde_json::json!({"version":2,"barPct":120}), 2).unwrap();
        assert_eq!(s.version, 3);
        assert_eq!(s.bar_pct, 120);
        assert_eq!(s.dock, crate::dock::default_dock());
    }
}
