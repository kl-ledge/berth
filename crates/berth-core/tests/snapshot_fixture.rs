//! Pins the JSON shape of the snapshot: it is the contract with the views.
//!
//! The TypeScript tests read the same fixture. Set `BERTH_BLESS=1` to rewrite
//! it after an intended change; a missing fixture is created and the test
//! fails once so the new file gets reviewed.

use std::path::PathBuf;

use berth_core::core::Core;
use berth_core::dock::{AppKey, DockEntry, RunningApp, RunningWindow};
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
