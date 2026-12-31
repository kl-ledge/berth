use std::io::{Cursor, Write};

use serde_json::json;
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

use super::*;

/// Writes `root/<file>`, an archive of `files` (name, content).
fn archive(root: &Path, file: &str, files: &[(&str, &str)]) -> PathBuf {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, content) in files {
        writer
            .start_file(*name, SimpleFileOptions::default())
            .unwrap();
        writer.write_all(content.as_bytes()).unwrap();
    }
    let path = root.join(file);
    fs::write(&path, writer.finish().unwrap().into_inner()).unwrap();
    path
}

// One test for all that waits: the slot is the whole program's.
#[test]
fn a_token_is_used_once_and_only_the_last_archive_waits() {
    let root = tempfile::tempdir().unwrap();
    let manifest = r#"{ "id": "alpha", "name": "Alpha", "description": "D.", "sizes": ["small"], "version": "1.1.0" }"#;
    let path = archive(
        root.path(),
        "alpha.zip",
        &[("widget.json", manifest), ("view.js", "1")],
    );
    let widgets = root.path().join("widgets");
    fs::create_dir_all(&widgets).unwrap();
    let held = || fs::read_dir(&widgets).unwrap().count();
    let staged = |version: Option<&str>| {
        let version = version.map(str::to_owned);
        let picked = stage(&widgets, &path, |_| {
            let name = "Compte à rebours".to_owned();
            Some(Replaced { name, version })
        })
        .unwrap();
        let Picked::Ready { token, .. } = &picked else {
            panic!("{picked:?}");
        };
        (token.clone(), picked)
    };

    let (first, picked) = staged(Some("1.0.0"));
    assert_eq!(
        serde_json::to_value(&picked).unwrap(),
        json!({
            "state": "ready", "token": first, "id": "alpha", "name": "Alpha", "version": "1.1.0",
            "replaces": { "name": "Compte à rebours", "version": "1.0.0" }
        })
    );
    let one = take(&first).expect("it waits");
    assert!(one.replaces);
    assert_eq!(one.id.as_str(), "alpha");
    assert!(take(&first).is_none(), "used");
    folders::delete_or_log(&one.folder);

    let (second, _) = staged(None);
    discard("another");
    assert_eq!(held(), 1);
    discard(&second);
    assert_eq!(held(), 0);
    assert!(take(&second).is_none());
}

#[test]
fn a_file_that_is_not_a_widget_says_why() {
    let root = tempfile::tempdir().unwrap();
    let path = archive(root.path(), "photos.zip", &[("a.png", "1")]);
    let picked = stage(root.path(), &path, |_| None).unwrap();
    assert_eq!(
        serde_json::to_value(picked).unwrap(),
        json!({
            "state": "invalid", "file": "photos.zip",
            "reason": "« photos.zip » ne contient pas de widget.json."
        })
    );
    assert_eq!(
        serde_json::to_value(Picked::Cancelled).unwrap(),
        json!({ "state": "cancelled" })
    );
}

#[test]
fn a_choice_that_panicked_does_not_prevent_the_next() {
    let lock = Mutex::new(());
    let panicked = std::thread::scope(|scope| {
        let choice = scope.spawn(|| {
            let _one = only_one(&lock).unwrap();
            panic!("the dialog panics");
        });
        choice.join().is_err()
    });
    assert!(panicked && lock.is_poisoned());
    let one = only_one(&lock);
    assert!(one.is_some());
    assert!(only_one(&lock).is_none(), "one at a time still");
}
