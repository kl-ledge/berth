//! Upgrades older settings documents to the current schema.
//!
//! Each step moves a document one version forward; this module never touches
//! the disk.

use super::schema::{Settings, SettingsError};
use crate::SETTINGS_VERSION;

/// Upgrades a settings document written at schema version `from` to the
/// current [`Settings`], clamping out-of-range values.
///
/// Each version only added fields. A document of an earlier version lacks them, and they
/// take their defaults as it is read (`#[serde(default)]` on [`Settings`]), so one read
/// covers every step:
///
/// - 1 → 2: the top bar (`barPct`, `fullscreenHidesBar`, `trayPinned`);
/// - 2 → 3: the dock (`dockPct`, `dockGap`, `dockMagnify`, `dock`);
/// - 3 → 4: the search shortcut (`searchHotkey`, on);
/// - 4 → 5: the window margin (`windowGap`, 10);
/// - 5 → 6: the aircraft widget (`aircraft`: the weather place followed, 10 km, no key);
/// - 6 → 7: widgets in the top bar (`barWidgets`, none);
/// - 7 → 8: the League of Legends widget (`lol`: the solo queue);
/// - 8 → 9: the dock's screens (`dockScreens`, the primary one).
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
        assert_eq!(s.version, 9);
        assert_eq!(s.widget_pct, 120);
        assert_eq!(s.bar_pct, 100);
        assert!(s.fullscreen_hides_bar);
        assert!(s.tray_pinned.is_empty());
    }

    #[test]
    fn v2_document_migrates_with_dock_defaults() {
        let s = migrate(serde_json::json!({"version":2,"barPct":120}), 2).unwrap();
        assert_eq!(s.version, 9);
        assert_eq!(s.bar_pct, 120);
        assert_eq!(s.dock, crate::dock::default_dock());
    }

    /// The fields each step added, at their defaults.
    fn assert_new_defaults(s: &Settings, from: u32) {
        if from < 2 {
            assert_eq!(
                (s.bar_pct, s.fullscreen_hides_bar),
                (100, true),
                "from {from}"
            );
            assert!(s.tray_pinned.is_empty(), "from {from}");
        }
        if from < 3 {
            assert_eq!(
                (s.dock_pct, s.dock_gap, s.dock_magnify),
                (100, 12, true),
                "from {from}"
            );
            assert_eq!(s.dock, crate::dock::default_dock(), "from {from}");
        }
        if from < 4 {
            assert!(s.search_hotkey, "from {from}");
        }
        assert_eq!(s.window_gap, 10, "from {from}");
    }

    #[test]
    fn v1_to_v4_documents_reach_v5_with_every_new_default() {
        let documents = [
            (1, serde_json::json!({"version":1,"widgetPct":120})),
            (
                2,
                serde_json::json!({"version":2,"widgetPct":120,"barPct":110}),
            ),
            (
                3,
                serde_json::json!({"version":3,"widgetPct":120,"barPct":110,"dockPct":130}),
            ),
            (
                4,
                serde_json::json!({"version":4,"widgetPct":120,"barPct":110,"dockPct":130}),
            ),
        ];
        for (from, document) in documents {
            let s = migrate(document, from).unwrap();
            assert_eq!(s.version, 9, "from {from}");
            assert_eq!(s.widget_pct, 120, "from {from}");
            assert_new_defaults(&s, from);
        }
    }

    #[test]
    fn v3_to_v4_turns_the_search_shortcut_on() {
        let s = migrate(serde_json::json!({"version":3,"barPct":110}), 3).unwrap();
        assert_eq!((s.version, s.bar_pct, s.search_hotkey), (9, 110, true));
    }

    #[test]
    fn dock_and_search_fields_both_survive() {
        let dock = serde_json::json!([
            {"kind":"app","key":"exe:c:\\a.exe","name":"A","target":"C:\\a.exe"},
            {"kind":"separator"}
        ]);
        let document = serde_json::json!({
            "version": 4,
            "dockPct": 130,
            "dockGap": 8,
            "dockMagnify": false,
            "dock": dock,
            "searchHotkey": false
        });
        let s = migrate(document.clone(), 4).unwrap();
        assert_eq!((s.dock_pct, s.dock_gap, s.dock_magnify), (130, 8, false));
        assert_eq!(serde_json::to_value(&s.dock).unwrap(), dock);
        assert!(!s.search_hotkey);
        let mut v3 = document;
        v3["version"] = 3.into();
        let s = migrate(v3, 3).unwrap();
        assert_eq!((s.version, s.dock_pct, s.search_hotkey), (9, 130, false));
    }

    #[test]
    fn v4_to_v5_adds_the_window_gap() {
        let s = migrate(
            serde_json::json!({"version":4,"dockGap":8,"searchHotkey":false}),
            4,
        )
        .unwrap();
        assert_eq!(
            (s.version, s.window_gap, s.dock_gap, s.search_hotkey),
            (9, 10, 8, false)
        );
    }

    #[test]
    fn v5_to_v6_adds_the_aircraft_settings() {
        let s = migrate(serde_json::json!({"version":5,"windowGap":6}), 5).unwrap();
        assert_eq!((s.version, s.window_gap), (9, 6));
        assert_eq!(s.aircraft, crate::aircraft::AircraftSettings::default());
    }

    #[test]
    fn aircraft_settings_are_clamped() {
        let s = migrate(
            serde_json::json!({"version":6,"aircraft":{"radiusKm":500,"apiKey":" "}}),
            6,
        )
        .unwrap();
        assert_eq!((s.aircraft.radius_km, s.aircraft.api_key), (30, None));
        assert!(s.aircraft.follow_weather);
    }

    #[test]
    fn v6_to_v7_puts_no_widget_in_the_bar() {
        let s = migrate(serde_json::json!({"version":6,"windowGap":6}), 6).unwrap();
        assert_eq!((s.version, s.window_gap), (9, 6));
        assert!(s.bar_widgets.is_empty());
    }

    #[test]
    fn v7_to_v8_adds_the_lol_settings() {
        let s = migrate(serde_json::json!({"version":7,"windowGap":6}), 7).unwrap();
        assert_eq!((s.version, s.window_gap), (9, 6));
        assert_eq!(s.lol.queue, crate::lol::Queue::Solo);
    }

    #[test]
    fn v8_to_v9_keeps_the_dock_on_the_primary_screen() {
        let s = migrate(serde_json::json!({"version":8,"dockPct":120}), 8).unwrap();
        assert_eq!((s.version, s.dock_pct), (9, 120));
        assert_eq!(s.dock_screens, crate::dock::DockScreens::Primary);
        let s = migrate(serde_json::json!({"version":9,"dockScreens":"all"}), 9).unwrap();
        assert_eq!(s.dock_screens, crate::dock::DockScreens::All);
    }

    #[test]
    fn an_unknown_queue_falls_back_to_solo() {
        let s = migrate(serde_json::json!({"version":7,"lol":{"queue":"aram"}}), 7).unwrap();
        assert_eq!(s.lol.queue, crate::lol::Queue::Solo);
        let s = migrate(serde_json::json!({"version":8,"lol":{"queue":"flex"}}), 8).unwrap();
        assert_eq!(s.lol.queue, crate::lol::Queue::Flex);
    }

    #[test]
    fn bar_widgets_drop_bad_kinds_and_repeats() {
        let s = migrate(
            serde_json::json!({"version":7,"barWidgets":["music","Bad Kind","music","network"]}),
            7,
        )
        .unwrap();
        let kinds: Vec<&str> = s.bar_widgets.iter().map(|k| k.as_str()).collect();
        assert_eq!(kinds, ["music", "network"]);
    }

    #[test]
    fn window_gap_is_clamped() {
        let high = migrate(serde_json::json!({"version":5,"windowGap":99}), 5).unwrap();
        assert_eq!(high.window_gap, 24);
    }
}
