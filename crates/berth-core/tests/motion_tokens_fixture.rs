//! Pins the motion tokens: `apps/berth/src/styles/tokens.css` repeats these values and
//! its tests compare them with the same fixture. Set `BERTH_BLESS=1` to rewrite the
//! fixture after an intended change.

use std::path::PathBuf;

use berth_core::motion::tokens;

fn fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/motion-tokens.json")
}

#[test]
fn motion_tokens_match_fixture() {
    let map: serde_json::Map<String, serde_json::Value> = tokens()
        .into_iter()
        .map(|(k, v)| (k.to_owned(), serde_json::Value::String(v)))
        .collect();
    let got = serde_json::to_string_pretty(&map).unwrap() + "\n";
    let path = fixture_path();

    if std::env::var("BERTH_BLESS").is_ok_and(|v| v == "1") {
        std::fs::write(&path, &got).unwrap();
        return;
    }
    let want = std::fs::read_to_string(&path).unwrap();
    assert_eq!(
        got, want,
        "tokens changed; rerun with BERTH_BLESS=1 to accept"
    );
}
