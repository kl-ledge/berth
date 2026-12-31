//! Pins the JSON shape of the snapshot: it is the contract with the views.
//!
//! The TypeScript tests read the same fixture. Set `BERTH_BLESS=1` to rewrite
//! it after an intended change; a missing fixture is created and the test
//! fails once so the new file gets reviewed.

use std::path::PathBuf;

use berth_core::core::{Core, Found};
use berth_core::dock::{AppKey, DockEntry, RunningApp, RunningWindow};
use berth_core::external::parse_manifest;
use berth_core::layout::{MonitorId, MonitorInfo, Rect, WidgetKind};
use berth_core::settings::Settings;

fn fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/snapshot.json")
}

fn pinned(key: &str, name: &str, target: &str) -> DockEntry {
    DockEntry::App {
        key: AppKey(key.into()),
        name: name.into(),
        target: target.into(),
    }
}

/// An installed widget with a line in the bar, a setting of each type, a slider and one hidden
/// by another, and a folder that could not be read.
fn installed() -> Vec<Found> {
    let manifest = br#"{
        "format": 5, "id": "countdown", "name": "Compte \u00e0 rebours",
        "description": "Les jours qui restent avant une date.",
        "version": "1.0.0", "author": "Camille", "icon": "M4 4h16v16H4z",
        "sizes": ["small", "wide"],
        "settings": [
            { "id": "title", "label": "Titre", "type": "text", "default": "Vacances" },
            { "id": "day", "label": "Date", "type": "date", "default": "2027-02-13" },
            { "id": "warn", "label": "Alerte", "type": "number", "default": 7,
              "min": 0, "max": 30, "slider": true, "step": 1, "unit": "j",
              "help": "Jours avant la date." },
            { "id": "weekends", "label": "Week-ends", "type": "toggle", "default": true, "menu": true },
            { "id": "unit", "label": "Unit\u00e9", "type": "choice", "default": "days",
              "options": [{ "value": "days", "label": "Jours" }, { "value": "weeks", "label": "Semaines" }] },
            { "id": "holidays", "label": "F\u00e9ri\u00e9s", "type": "toggle", "default": false,
              "when": { "weekends": false } }
        ],
        "note": "La date reste sur ce PC.",
        "bar": { "hint": "Les jours qui restent" }
    }"#;
    let found = |folder: &str, bytes: &[u8], revision| Found {
        folder: folder.into(),
        manifest: parse_manifest(folder, bytes).map_err(|error| error.to_string()),
        revision,
    };
    vec![found("Brouillon", b"{", 1), found("countdown", manifest, 2)]
}

/// First-run settings, plus a dock of two pinned apps split by a separator and
/// one unpinned running app in front.
#[test]
fn snapshot_matches_fixture() {
    let id = MonitorId("primary".into());
    let monitor = MonitorInfo {
        id: id.clone(),
        bounds: Rect {
            x: 0,
            y: 0,
            w: 3840,
            h: 2025,
        },
        work: Rect {
            x: 0,
            y: 0,
            w: 3840,
            h: 2025,
        },
        dpi_scale: 1.25,
        primary: true,
    };
    let mut settings = Settings::first_run(&id);
    settings.dock = vec![
        pinned(
            "exe:c:\\windows\\explorer.exe",
            "Explorateur de fichiers",
            "C:\\Windows\\explorer.exe",
        ),
        DockEntry::Separator,
        pinned(
            "exe:c:\\windows\\notepad.exe",
            "Bloc-notes",
            "C:\\Windows\\notepad.exe",
        ),
    ];
    settings.bar_widgets = vec![
        WidgetKind::from_static("music"),
        WidgetKind::from_static("network"),
        WidgetKind::from_static("countdown"),
    ];
    let mut core = Core::new(settings, vec![monitor], "0.1.0");
    let terminal = AppKey("aumid:microsoft.windowsterminal_8wekyb3d8bbwe!app".into());
    core.set_running(vec![RunningApp {
        key: terminal.clone(),
        name: "Terminal".into(),
        target: "shell:AppsFolder\\Microsoft.WindowsTerminal_8wekyb3d8bbwe!App".into(),
        icon_id: Some("icon-terminal".into()),
        windows: vec![RunningWindow {
            monitor: None,
            attention: false,
        }],
        prompt: false,
    }]);
    core.set_active_key(Some(terminal));
    core.set_external(installed());
    let external = core.snapshot().external;
    let countdown = external.iter().find(|w| w.id == "countdown");
    let revision = countdown.expect("it is installed").revision;
    let line = serde_json::json!({
        "parts": [
            { "icon": "M4 4h16v16H4z", "tone": "accent" },
            { "text": "J-12", "strong": true },
            { "text": "Vacances", "tone": "soft", "shrink": true },
            { "badge": "2", "tone": "warning" }
        ],
        "title": "Vacances dans 12 jours"
    });
    core.set_bar_line(&WidgetKind::from_static("countdown"), revision, 0, &line)
        .unwrap();
    let got = serde_json::to_string_pretty(&core.snapshot()).unwrap() + "\n";
    let path = fixture_path();

    if std::env::var("BERTH_BLESS").is_ok_and(|v| v == "1") {
        std::fs::write(&path, &got).unwrap();
        return;
    }
    match std::fs::read_to_string(&path) {
        Ok(want) => assert_eq!(
            got, want,
            "snapshot changed; rerun with BERTH_BLESS=1 to accept"
        ),
        Err(_) => {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, &got).unwrap();
            panic!("fixture was missing and has been created at {path:?}; review it");
        }
    }
}
