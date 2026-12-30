//! The widgets of `examples/widgets`, which the documentation hands out: each must pass the
//! check Berth makes of an installed one.

use std::fs;
use std::path::Path;

use berth_core::external::parse_manifest;

#[test]
fn every_example_widget_is_accepted() {
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/widgets");
    let folders: Vec<_> = fs::read_dir(&examples)
        .expect("examples/widgets is there")
        .map(|entry| entry.expect("it can be listed").path())
        .collect();
    assert!(!folders.is_empty());
    for folder in folders {
        let name = folder.file_name().and_then(|name| name.to_str());
        let name = name.expect("a folder name in Unicode");
        let manifest = fs::read(folder.join("widget.json")).expect("widget.json is there");
        if let Err(line) = parse_manifest(name, &manifest) {
            panic!("{name}: {line}");
        }
        assert!(folder.join("view.js").is_file(), "{name}: view.js");
    }
}
