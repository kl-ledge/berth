//! Pins the JSON shape of the snapshot: it is the contract with the views.
//!
//! The TypeScript tests read the same fixture. Set `BERTH_BLESS=1` to rewrite
//! it after an intended change; a missing fixture is created and the test
//! fails once so the new file gets reviewed.

use std::path::PathBuf;

use berth_core::core::Core;
use berth_core::layout::{MonitorId, MonitorInfo, Rect};
use berth_core::settings::Settings;

fn fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/snapshot.json")
}

#[test]
fn first_run_snapshot_matches_fixture() {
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
    let core = Core::new(Settings::first_run(&id), vec![monitor], "0.1.0");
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
