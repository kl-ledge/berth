//! Upgrades older settings documents to the current schema.
//!
//! Each step moves a document one version forward; this module never touches
//! the disk.

use serde::Deserialize;

use super::schema::{Settings, SettingsError, ThemeChoice};
use super::transparency::Transparency;
use crate::dock::{AppKey, DockEntry};
use crate::files::EXPLORER_EXE;
use crate::SETTINGS_VERSION;

/// Upgrades a settings document written at schema version `from` to the
/// current [`Settings`], clamping out-of-range values.
///
/// Apart from 9 → 10, each version only added fields. A document of an earlier version lacks
/// them, and they take their defaults as it is read (`#[serde(default)]` on [`Settings`]), so
/// one read covers those steps; 9 → 10 also rewrites the dock, the Explorer pin becoming the
/// Files slot:
///
/// - 1 → 2: the top bar (`barPct`, `fullscreenHidesBar`, `trayPinned`);
/// - 2 → 3: the dock (`dockPct`, `dockGap`, `dockMagnify`, `dock`);
/// - 3 → 4: the search shortcut (`searchHotkey`, on);
/// - 4 → 5: the window margin (`windowGap`, 10);
/// - 5 → 6: the aircraft widget (`aircraft`: the weather place followed, 10 km, no key);
/// - 6 → 7: widgets in the top bar (`barWidgets`, none);
/// - 7 → 8: the League of Legends widget (`lol`: the solo queue);
/// - 8 → 9: the dock's screens (`dockScreens`, the primary one);
/// - 9 → 10: the file manager (`fileManager`, Explorer), and the Explorer pin turned into the Files slot;
/// - 10 → 11: Berth's theme (`theme`, auto: it follows Windows, as before);
/// - 11 → 12: Berth's accent (`accent`, coral, and `accentCustom`, `#d6543d`);
/// - 12 → 13: the glass intensity (`glassPct`, 100: the glass as it was);
/// - 13 → 14: how much Berth moves (`motion`, `system`: as Windows says);
/// - 14 → 15: when the dock steps aside (`dockHide`, `maximized`: before a maximized window, as before);
/// - 15 → 16: one « Transparence » slider: the stored `surface` goes, `glassPct` alone says
///   it ([`glass_from_surface`]); and five accent presets: Lagon, Rose and Graphite become the
///   free colour, holding their light shade ([`accent_from_retired`]);
/// - 16 → 17: the Mercedes me widget (`mercedes`: no account, no car, signed out);
/// - 17 → 18: the last « Quoi de neuf » seen (`lastSeenVersion`, absent: before the window existed);
/// - 18 → 19: which open apps each dock shows (`dockApps`, all of them);
/// - 19 → 20: Hold among the file managers (`fileManager`, kind `hold`: a Berth that does not
///   know it leaves the file alone);
/// - 20 → 21: the parts drawn without a background (`bare`, none);
/// - 21 → 22: the values of installed widgets' settings (`external`, none);
/// - 22 → 23: tile sizes in cells (`"2x1"`; the old names are still read, see [`Size`]; a
///   Berth that reads only them leaves the file alone);
/// - 23 → 24: a transparency per part (`transparency`) instead of `glassPct` and `bare`
///   ([`transparency_from_glass`]);
/// - 24 → 25: what installed widgets are allowed to do (`externalAccess`, nothing).
///
/// [`Size`]: crate::layout::Size
///
/// # Errors
///
/// [`SettingsError::UnsupportedVersion`] when no migration exists for `from`,
/// [`SettingsError::Json`] when the document does not match the schema.
pub fn migrate(value: serde_json::Value, from: u32) -> Result<Settings, SettingsError> {
    match from {
        1..=SETTINGS_VERSION => {
            let mut value = value;
            if from < 16 {
                glass_from_surface(&mut value);
                accent_from_retired(&mut value);
            }
            if from < 24 {
                transparency_from_glass(&mut value)?;
            }
            let mut settings = serde_json::from_value::<Settings>(value)?.clamped();
            if from < 10 {
                let explorer = AppKey::exe(EXPLORER_EXE);
                for entry in &mut settings.dock {
                    if matches!(entry, DockEntry::App { key, .. } if *key == explorer) {
                        *entry = DockEntry::Files;
                    }
                }
            }
            settings.version = SETTINGS_VERSION;
            Ok(settings)
        }
        other => Err(SettingsError::UnsupportedVersion(other)),
    }
}

/// 15 → 16: folds the old `surface` choice into `glassPct`. Opaque, or no surface (the
/// default), becomes 0; translucent or liquid keeps its `glassPct`, 100 when the document
/// predates it (v12 and earlier). The stale `surface` field is dropped.
fn glass_from_surface(value: &mut serde_json::Value) {
    let Some(doc) = value.as_object_mut() else {
        return;
    };
    let glass = matches!(
        doc.remove("surface").as_ref().and_then(|s| s.as_str()),
        Some("translucent" | "liquid")
    );
    if !glass {
        doc.insert("glassPct".into(), 0.into());
    } else if !doc.contains_key("glassPct") {
        doc.insert("glassPct".into(), 100.into());
    }
}

/// 23 → 24: the glass slider and the bare parts become one transparency per part
/// ([`Transparency::from_glass`]). The two old fields are dropped.
fn transparency_from_glass(value: &mut serde_json::Value) -> Result<(), serde_json::Error> {
    #[derive(Default, Deserialize)]
    #[serde(rename_all = "camelCase", default)]
    struct Old {
        glass_pct: u16,
        bare: OldBare,
        theme: ThemeChoice,
    }
    #[derive(Default, Deserialize)]
    #[serde(default)]
    struct OldBare {
        topbar: bool,
        widgets: bool,
        dock: bool,
    }
    let old = Old::deserialize(&*value)?;
    let bare = [old.bare.topbar, old.bare.widgets, old.bare.dock];
    let transparency = Transparency::from_glass(old.glass_pct, bare, old.theme);
    if let Some(doc) = value.as_object_mut() {
        doc.remove("glassPct");
        doc.remove("bare");
        doc.insert("transparency".into(), serde_json::to_value(transparency)?);
    }
    Ok(())
}

/// 15 → 16: the accents that left the palette (Lagon, Rose, Graphite) become `custom`, the
/// free colour set to their light shade, so the colour stays; the old free colour is replaced.
fn accent_from_retired(value: &mut serde_json::Value) {
    let Some(doc) = value.as_object_mut() else {
        return;
    };
    let hex = match doc.get("accent").and_then(|a| a.as_str()) {
        Some("lagoon") => "#1f7a80",
        Some("rose") => "#c2416f",
        Some("graphite") => "#5b5650",
        _ => return,
    };
    doc.insert("accent".into(), "custom".into());
    doc.insert("accentCustom".into(), hex.into());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dock::{AppKey, DockEntry};
    use crate::files::FileManager;
    use crate::settings::{Surface, TransparencyMode};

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
        assert_eq!(s.version, SETTINGS_VERSION);
        assert_eq!(s.widget_pct, 120);
        assert_eq!(s.bar_pct, 100);
        assert!(s.fullscreen_hides_bar);
        assert!(s.tray_pinned.is_empty());
    }

    #[test]
    fn v2_document_migrates_with_dock_defaults() {
        let s = migrate(serde_json::json!({"version":2,"barPct":120}), 2).unwrap();
        assert_eq!(s.version, SETTINGS_VERSION);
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
            assert_eq!(s.version, SETTINGS_VERSION, "from {from}");
            assert_eq!(s.widget_pct, 120, "from {from}");
            assert_new_defaults(&s, from);
        }
    }

    #[test]
    fn v3_to_v4_turns_the_search_shortcut_on() {
        let s = migrate(serde_json::json!({"version":3,"barPct":110}), 3).unwrap();
        assert_eq!(
            (s.version, s.bar_pct, s.search_hotkey),
            (SETTINGS_VERSION, 110, true)
        );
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
        assert_eq!(
            (s.version, s.dock_pct, s.search_hotkey),
            (SETTINGS_VERSION, 130, false)
        );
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
            (SETTINGS_VERSION, 10, 8, false)
        );
    }

    #[test]
    fn v5_to_v6_adds_the_aircraft_settings() {
        let s = migrate(serde_json::json!({"version":5,"windowGap":6}), 5).unwrap();
        assert_eq!((s.version, s.window_gap), (SETTINGS_VERSION, 6));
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
        assert_eq!((s.version, s.window_gap), (SETTINGS_VERSION, 6));
        assert!(s.bar_widgets.is_empty());
    }

    #[test]
    fn v7_to_v8_adds_the_lol_settings() {
        let s = migrate(serde_json::json!({"version":7,"windowGap":6}), 7).unwrap();
        assert_eq!((s.version, s.window_gap), (SETTINGS_VERSION, 6));
        assert_eq!(s.lol.queue, crate::lol::Queue::Solo);
    }

    #[test]
    fn v8_to_v9_keeps_the_dock_on_the_primary_screen() {
        let s = migrate(serde_json::json!({"version":8,"dockPct":120}), 8).unwrap();
        assert_eq!((s.version, s.dock_pct), (SETTINGS_VERSION, 120));
        assert_eq!(s.dock_screens, crate::dock::DockScreens::Primary);
        let s = migrate(serde_json::json!({"version":9,"dockScreens":"all"}), 9).unwrap();
        assert_eq!(s.dock_screens, crate::dock::DockScreens::All);
    }

    #[test]
    fn v18_to_v19_shows_every_app_in_every_dock() {
        let s = migrate(serde_json::json!({"version":18,"dockScreens":"all"}), 18).unwrap();
        assert_eq!(
            (s.version, s.dock_apps),
            (SETTINGS_VERSION, crate::dock::DockApps::All)
        );
        assert_eq!(s.dock_screens, crate::dock::DockScreens::All);
        let s = migrate(serde_json::json!({"version":19,"dockApps":"screen"}), 19).unwrap();
        assert_eq!(s.dock_apps, crate::dock::DockApps::Screen);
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

    fn explorer_pin() -> serde_json::Value {
        serde_json::json!({"kind":"app","key":"exe:c:\\windows\\explorer.exe","name":"Explorateur de fichiers","target":"C:\\Windows\\explorer.exe"})
    }

    fn app(exe: &str) -> DockEntry {
        DockEntry::App {
            key: AppKey::exe(exe),
            name: exe.into(),
            target: exe.into(),
        }
    }

    #[test]
    fn v8_explorer_pin_becomes_the_files_slot_in_place() {
        let dock = serde_json::json!([
            {"kind":"app","key":"exe:c:\\notepad.exe","name":"c:\\notepad.exe","target":"c:\\notepad.exe"},
            explorer_pin(),
            {"kind":"separator"},
            {"kind":"app","key":"exe:c:\\paint.exe","name":"c:\\paint.exe","target":"c:\\paint.exe"}
        ]);
        let s = migrate(serde_json::json!({"version":8,"dock":dock}), 8).unwrap();
        assert_eq!(
            s.dock,
            vec![
                app("c:\\notepad.exe"),
                DockEntry::Files,
                DockEntry::Separator,
                app("c:\\paint.exe")
            ]
        );
        assert_eq!(s.file_manager, FileManager::Explorer);
        assert_eq!(s.version, SETTINGS_VERSION);
    }

    #[test]
    fn v8_without_explorer_pin_gets_no_slot() {
        let dock = serde_json::json!([
            {"kind":"app","key":"exe:c:\\notepad.exe","name":"c:\\notepad.exe","target":"c:\\notepad.exe"}
        ]);
        let s = migrate(serde_json::json!({"version":8,"dock":dock}), 8).unwrap();
        assert_eq!(s.dock, vec![app("c:\\notepad.exe")]);
    }

    #[test]
    fn v9_explorer_pin_becomes_the_files_slot() {
        let dock = serde_json::json!([explorer_pin()]);
        let s = migrate(
            serde_json::json!({"version":9,"dockScreens":"all","dock":dock}),
            9,
        )
        .unwrap();
        assert_eq!(s.dock, vec![DockEntry::Files]);
        assert_eq!(s.dock_screens, crate::dock::DockScreens::All);
    }

    #[test]
    fn v19_document_is_left_as_is() {
        let tc = serde_json::json!({"kind":"totalCommander","exe":"C:\\tc\\TOTALCMD64.EXE"});
        let s = migrate(serde_json::json!({"version":19,"fileManager":tc}), 19).unwrap();
        assert_eq!(s.version, SETTINGS_VERSION);
        assert_eq!(
            s.file_manager,
            FileManager::TotalCommander {
                exe: "C:\\tc\\TOTALCMD64.EXE".into()
            }
        );
    }

    #[test]
    fn v20_reads_hold() {
        let s = migrate(
            serde_json::json!({"version":20,"fileManager":hold_json()}),
            20,
        )
        .unwrap();
        assert_eq!(
            s.file_manager,
            FileManager::Hold {
                exe: "C:\\h\\hold.exe".into()
            }
        );
        assert_eq!(
            serde_json::to_value(&s).unwrap()["fileManager"],
            hold_json()
        );
    }

    fn hold_json() -> serde_json::Value {
        serde_json::json!({"kind":"hold","exe":"C:\\h\\hold.exe"})
    }

    #[test]
    fn v10_document_is_left_as_is() {
        let document = serde_json::json!({
            "version": 10,
            "dock": [explorer_pin()],
            "fileManager": {"kind":"totalCommander","exe":"C:\\tc\\TOTALCMD64.EXE"}
        });
        let s = migrate(document, 10).unwrap();
        assert_eq!(s.dock.len(), 1);
        assert!(matches!(s.dock[0], DockEntry::App { .. }));
        assert_eq!(
            s.file_manager,
            FileManager::TotalCommander {
                exe: "C:\\tc\\TOTALCMD64.EXE".into()
            }
        );
    }

    #[test]
    fn v10_document_gets_auto_theme() {
        let s = migrate(serde_json::json!({"version":10,"dockGap":8}), 10).unwrap();
        assert_eq!(
            (s.version, s.theme, s.dock_gap),
            (SETTINGS_VERSION, crate::settings::ThemeChoice::Auto, 8)
        );
    }

    #[test]
    fn v14_document_gets_maximized() {
        let s = migrate(serde_json::json!({"version":14,"dockGap":8}), 14).unwrap();
        assert_eq!(
            (s.version, s.dock_hide, s.dock_gap),
            (SETTINGS_VERSION, crate::settings::DockHide::Maximized, 8)
        );
    }

    #[test]
    fn v13_document_gets_motion_system() {
        let s = migrate(serde_json::json!({"version":13,"dockGap":8}), 13).unwrap();
        assert_eq!(
            (s.version, s.motion, s.dock_gap),
            (SETTINGS_VERSION, crate::settings::Motion::System, 8)
        );
    }

    #[test]
    fn v12_translucent_document_gets_glass_100() {
        let s = migrate(
            serde_json::json!({"version":12,"surface":"translucent","dockGap":8}),
            12,
        )
        .unwrap();
        assert_eq!(
            (s.version, s.transparency.windows, s.dock_gap),
            (SETTINGS_VERSION, 75, 8)
        );
    }

    #[test]
    fn v10_translucent_without_glass_pct_gets_100() {
        let s = migrate(
            serde_json::json!({"version":10,"surface":"translucent"}),
            10,
        )
        .unwrap();
        assert_eq!(
            (s.transparency.windows, s.surface()),
            (75, Surface::Translucent)
        );
    }

    #[test]
    fn v15_opaque_document_gets_glass_0() {
        for document in [
            serde_json::json!({"version":15,"surface":"opaque","glassPct":80}),
            serde_json::json!({"version":15,"glassPct":40}),
            serde_json::json!({"version":13,"surface":"opaque","glassPct":40}),
        ] {
            let from = document["version"].as_u64().unwrap() as u32;
            let s = migrate(document, from).unwrap();
            assert_eq!(
                (s.version, s.transparency, s.surface()),
                (SETTINGS_VERSION, Transparency::default(), Surface::Opaque),
                "from {from}"
            );
        }
    }

    #[test]
    fn v15_liquid_document_keeps_its_glass_pct() {
        let s = migrate(
            serde_json::json!({"version":15,"surface":"liquid","glassPct":40}),
            15,
        )
        .unwrap();
        assert_eq!(
            (s.transparency.windows, s.surface()),
            (30, Surface::Translucent)
        );
        let s = migrate(serde_json::json!({"version":15,"surface":"liquid"}), 15).unwrap();
        assert_eq!(s.transparency.windows, 75);
        let s = migrate(
            serde_json::json!({"version":15,"surface":"translucent","glassPct":55}),
            15,
        )
        .unwrap();
        assert_eq!(s.transparency.dock, 40);
    }

    #[test]
    fn v16_document_keeps_its_glass_pct() {
        let s = migrate(serde_json::json!({"version":16,"glassPct":35}), 16).unwrap();
        assert_eq!(s.transparency.dock, 25);
        let s = migrate(serde_json::json!({"version":16}), 16).unwrap();
        assert_eq!(s.transparency, Transparency::default());
    }

    #[test]
    fn v15_lagoon_rose_graphite_become_custom_with_their_hex() {
        use crate::appearance::accent::AccentChoice;
        for (from, choice, hex) in [
            (15, "lagoon", "#1f7a80"),
            (15, "rose", "#c2416f"),
            (12, "graphite", "#5b5650"),
        ] {
            let s = migrate(
                serde_json::json!({"version":from,"accent":choice,"accentCustom":"#2040c0"}),
                from,
            )
            .unwrap();
            assert_eq!(
                (s.accent, s.accent_custom.as_str()),
                (AccentChoice::Custom, hex),
                "{choice}"
            );
        }
        // The five presets, Windows and a free colour are left as they were.
        let s = migrate(
            serde_json::json!({"version":15,"accent":"sage","accentCustom":"#2040c0"}),
            15,
        )
        .unwrap();
        assert_eq!(
            (s.accent, s.accent_custom.as_str()),
            (AccentChoice::Sage, "#2040c0")
        );
    }

    #[test]
    fn v16_document_gets_no_mercedes_account() {
        let s = migrate(serde_json::json!({"version":16,"dockGap":8}), 16).unwrap();
        assert_eq!((s.version, s.dock_gap), (SETTINGS_VERSION, 8));
        assert_eq!(s.mercedes, crate::mercedes::MercedesSettings::default());
    }

    #[test]
    fn v11_document_gets_coral() {
        let s = migrate(serde_json::json!({"version":11,"dockGap":8}), 11).unwrap();
        assert_eq!(
            (s.version, s.accent, s.accent_custom.as_str(), s.dock_gap),
            (
                SETTINGS_VERSION,
                crate::appearance::accent::AccentChoice::Coral,
                "#d6543d",
                8
            )
        );
    }

    #[test]
    fn a_v17_file_has_no_last_seen_version() {
        let s = migrate(serde_json::json!({"version":17}), 17).unwrap();
        assert_eq!((s.version, s.last_seen_version), (SETTINGS_VERSION, None));
    }

    #[test]
    fn v20_document_has_nothing_bare() {
        let s = migrate(serde_json::json!({"version":20,"glassPct":60}), 20).unwrap();
        let t = s.transparency;
        assert_eq!((t.topbar, t.widgets, t.dock, t.windows), (20, 20, 40, 45));
        let s = migrate(serde_json::json!({"version":20}), 20).unwrap();
        assert_eq!(s.transparency, Transparency::default());
    }

    #[test]
    fn v23_glass_and_bare_parts_become_a_transparency_per_part() {
        let s = migrate(
            serde_json::json!({"version":23,"theme":"light","glassPct":60,
                "bare":{"topbar":false,"widgets":false,"dock":true},
                "nextId":2,"instances":[{"id":1,"kind":"clock","size":"3x1","monitor":"a",
                                         "cell":{"col":2,"row":1}}]}),
            23,
        )
        .unwrap();
        assert_eq!(s.version, SETTINGS_VERSION);
        assert_eq!(
            s.transparency,
            Transparency {
                mode: TransparencyMode::Separate,
                all: 10,
                topbar: 10,
                widgets: 10,
                dock: 100,
                windows: 30,
            }
        );
        let saved = serde_json::to_value(&s).unwrap();
        assert_eq!(saved["instances"][0]["size"], "3x1");
        assert_eq!(
            saved["instances"][0]["cell"],
            serde_json::json!({"col":2,"row":1})
        );
        assert!(saved.get("glassPct").is_none() && saved.get("bare").is_none());
    }

    #[test]
    fn everything_bare_stays_bare_and_the_menus_keep_their_glass() {
        let s = migrate(
            serde_json::json!({"version":23,"glassPct":60,
                "bare":{"topbar":true,"widgets":true,"dock":true}}),
            23,
        )
        .unwrap();
        let t = s.transparency;
        assert_eq!(
            (t.topbar, t.widgets, t.dock, t.windows),
            (100, 100, 100, 45)
        );
    }

    #[test]
    fn v24_document_keeps_its_transparency() {
        let mut settings = Settings::default();
        settings.transparency.mode = TransparencyMode::Separate;
        settings.transparency.dock = 35;
        let saved = serde_json::to_value(&settings).unwrap();
        assert_eq!(migrate(saved, 24).unwrap(), settings);
    }

    #[test]
    fn last_seen_version_round_trips() {
        let s = migrate(
            serde_json::json!({"version":18,"lastSeenVersion":"0.18.0"}),
            18,
        )
        .unwrap();
        assert_eq!(s.last_seen_version.as_deref(), Some("0.18.0"));
    }

    #[test]
    fn v21_document_has_no_external_values_and_keeps_the_rest() {
        let v21 = serde_json::json!({"version":21,"glassPct":60,"widgetPct":120,"locked":true});
        let s = migrate(v21.clone(), 21).unwrap();
        assert!(s.external.is_empty());
        let mut expected = serde_json::from_value::<Settings>(v21).unwrap();
        expected.version = SETTINGS_VERSION;
        expected.transparency = Transparency::from_glass(60, [false; 3], ThemeChoice::Auto);
        assert_eq!(s, expected);
    }

    #[test]
    fn v22_tiles_keep_their_place_and_their_size_in_cells() {
        let tile = |id: u32, size: &str, monitor: &str, col: u16, row: u16| {
            serde_json::json!({"id":id,"kind":"clock","size":size,"monitor":monitor,
                               "cell":{"col":col,"row":row}})
        };
        let s = migrate(
            serde_json::json!({"version":22,"nextId":4,"instances":[
                tile(1, "small", "a", 0, 0),
                tile(2, "wide", "b", 3, 1),
                tile(3, "large", "a", 4, 2)
            ]}),
            22,
        )
        .unwrap();
        assert_eq!(s.version, SETTINGS_VERSION);
        let tiles: Vec<_> = s
            .instances
            .iter()
            .map(|i| {
                let place = (i.monitor.0.as_str(), i.cell.col, i.cell.row);
                (i.id.0, place, i.size.cells())
            })
            .collect();
        assert_eq!(
            tiles,
            [
                (1, ("a", 0, 0), (1, 1)),
                (2, ("b", 3, 1), (2, 1)),
                (3, ("a", 4, 2), (2, 2))
            ]
        );
        let saved = serde_json::to_string(&s).unwrap();
        assert!(saved.contains("\"2x1\"") && !saved.contains("\"wide\""));
    }

    #[test]
    fn v24_document_gains_no_agreement() {
        let mut document = serde_json::to_value(Settings::default()).unwrap();
        document["version"] = serde_json::json!(24);
        document["external"] = serde_json::json!({ "jeu": { "titre": "Vacances" } });
        document.as_object_mut().unwrap().remove("externalAccess");
        let s = migrate(document, 24).unwrap();
        assert_eq!(s.version, SETTINGS_VERSION);
        assert!(s.external_access.is_empty());
        assert_eq!(s.external["jeu"]["titre"], serde_json::json!("Vacances"));
    }
}
