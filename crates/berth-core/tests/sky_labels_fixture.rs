//! Pins the French weather labels: `packages/widgets` keeps its own copy
//! (`SKY_LABEL`) and its tests compare it with the same fixture.
//!
//! The skies are the ones WMO codes 0 to 99 map to, which is every sky. Set
//! `BERTH_BLESS=1` to rewrite the fixture after an intended change.

use std::collections::BTreeMap;
use std::path::PathBuf;

use berth_core::weather::{sky_from_wmo, sky_label};

fn fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sky-labels.json")
}

#[test]
fn sky_labels_match_fixture() {
    let labels: BTreeMap<String, &str> = (0..=99)
        .map(sky_from_wmo)
        .map(|sky| {
            let name = serde_json::to_value(sky).unwrap();
            (name.as_str().unwrap().to_owned(), sky_label(sky))
        })
        .collect();
    let got = serde_json::to_string_pretty(&labels).unwrap() + "\n";
    let path = fixture_path();

    if std::env::var("BERTH_BLESS").is_ok_and(|v| v == "1") {
        std::fs::write(&path, &got).unwrap();
        return;
    }
    let want = std::fs::read_to_string(&path).unwrap();
    assert_eq!(
        got, want,
        "labels changed; rerun with BERTH_BLESS=1 to accept"
    );
}
