//! Pins the sizes of the widgets shipped with Berth: the manifests under
//! `packages/widgets` declare their own, and its tests compare them with the same fixture.
//!
//! Set `BERTH_BLESS=1` to rewrite the fixture after an intended change.

use std::collections::BTreeMap;
use std::path::PathBuf;

use berth_core::external::{built_in_sizes, BUILT_IN_KINDS};
use berth_core::layout::{Allowed, Size};

fn fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/built-in-sizes.json")
}

#[test]
fn built_in_sizes_match_fixture() {
    let sizes: BTreeMap<&str, Vec<Size>> = BUILT_IN_KINDS
        .iter()
        .map(|&kind| match built_in_sizes(kind) {
            Some(Allowed::List(sizes)) => (kind, sizes),
            other => panic!("{kind}: {other:?}"),
        })
        .collect();
    let got = serde_json::to_string_pretty(&sizes).unwrap() + "\n";
    let path = fixture_path();

    if std::env::var("BERTH_BLESS").is_ok_and(|v| v == "1") {
        std::fs::write(&path, &got).unwrap();
        return;
    }
    let want = std::fs::read_to_string(&path).unwrap();
    assert_eq!(
        got, want,
        "sizes changed; rerun with BERTH_BLESS=1 to accept"
    );
}

#[test]
fn only_the_meters_have_no_large_size() {
    let all = Allowed::List(vec![Size::SMALL, Size::WIDE, Size::LARGE]);
    let meters = Allowed::List(vec![Size::SMALL, Size::WIDE]);
    for kind in BUILT_IN_KINDS {
        let want = if ["system", "network"].contains(kind) {
            &meters
        } else {
            &all
        };
        assert_eq!(built_in_sizes(kind).as_ref(), Some(want), "{kind}");
    }
    assert_eq!(built_in_sizes("countdown"), None);
}
