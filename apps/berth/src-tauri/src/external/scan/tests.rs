use std::path::Path;

use super::*;

const GOOD: &str =
    r#"{ "id": "alpha", "name": "Alpha", "description": "Un essai.", "sizes": ["small"] }"#;

/// Writes `files` (name, content) into `root/folder`.
fn widget(root: &Path, folder: &str, files: &[(&str, &str)]) {
    for (name, content) in files {
        let path = root.join(folder).join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }
}

fn error(found: &Found) -> &str {
    found.manifest.as_ref().unwrap_err()
}

#[test]
fn a_good_folder_is_found_with_its_manifest() {
    let root = tempfile::tempdir().unwrap();
    widget(root.path(), "alpha", &[(MANIFEST, GOOD), (VIEW, "1")]);
    let found = scan(root.path()).found;
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].folder, "alpha");
    assert_eq!(found[0].manifest.as_ref().unwrap().name, "Alpha");
    assert_eq!(revisions(root.path())["alpha"], found[0].revision);
}

#[test]
fn a_folder_that_cannot_be_used_says_why() {
    let root = tempfile::tempdir().unwrap();
    widget(root.path(), "beta", &[(MANIFEST, "{"), (VIEW, "1")]);
    assert_eq!(
        error(&scan(root.path()).found[0]),
        "widget.json n’est pas lisible."
    );
}

#[test]
fn a_manifest_over_the_limit_is_refused() {
    let root = tempfile::tempdir().unwrap();
    let large = GOOD.to_owned() + &" ".repeat(MANIFEST_MAX_BYTES);
    widget(root.path(), "alpha", &[(MANIFEST, &large), (VIEW, "1")]);
    assert_eq!(
        error(&scan(root.path()).found[0]),
        "widget.json n’est pas lisible."
    );
}

#[test]
fn a_widget_without_its_view_is_an_error() {
    let root = tempfile::tempdir().unwrap();
    widget(root.path(), "alpha", &[(MANIFEST, GOOD)]);
    assert_eq!(error(&scan(root.path()).found[0]), "view.js est absent.");
}

#[test]
fn what_is_not_a_widget_is_skipped() {
    let root = tempfile::tempdir().unwrap();
    widget(root.path(), ".staging-1", &[(MANIFEST, GOOD), (VIEW, "1")]);
    widget(root.path(), "photos", &[("a.png", "1")]);
    fs::write(root.path().join(MANIFEST), GOOD).unwrap();
    assert_eq!(scan(root.path()).found, []);
    assert!(revisions(root.path()).is_empty());
    assert_eq!(scan(&root.path().join("absent")).found, []);
}

#[test]
fn the_revision_follows_the_files() {
    let root = tempfile::tempdir().unwrap();
    let files = [(MANIFEST, GOOD), (VIEW, "1"), ("img/a.svg", "1")];
    widget(root.path(), "alpha", &files);
    let first = revisions(root.path());
    assert_eq!(revisions(root.path()), first);

    widget(root.path(), "alpha", &[(VIEW, "12")]);
    let second = revisions(root.path());
    assert_ne!(second, first);

    widget(root.path(), "alpha", &[("img/a.svg", "12")]);
    let third = revisions(root.path());
    assert_ne!(third, second);

    widget(root.path(), "alpha", &[(".git/index", "1")]);
    assert_eq!(revisions(root.path()), third);
}

#[test]
fn a_date_alone_changes_the_revision() {
    let root = tempfile::tempdir().unwrap();
    widget(root.path(), "alpha", &[(MANIFEST, GOOD), (VIEW, "1")]);
    let first = revisions(root.path());
    File::options()
        .write(true)
        .open(root.path().join("alpha").join(VIEW))
        .unwrap()
        .set_modified(std::time::UNIX_EPOCH)
        .unwrap();
    assert_ne!(revisions(root.path()), first);
}

#[test]
fn a_large_folder_does_not_hide_the_view() {
    let root = tempfile::tempdir().unwrap();
    widget(
        root.path(),
        "alpha",
        &[(MANIFEST, GOOD), (VIEW, "1"), ("lib/a", "1")],
    );
    for n in 0..=MAX_WATCHED {
        fs::write(root.path().join(format!("alpha/lib/{n}")), "").unwrap();
    }
    let first = revisions(root.path());
    widget(root.path(), "alpha", &[(VIEW, "12")]);
    assert_ne!(revisions(root.path()), first);
}

/// Runs `during` while `file` cannot be read, as under another program's lock.
fn locked<T>(file: &Path, during: impl FnOnce() -> T) -> T {
    #[cfg(windows)]
    let _held = std::os::windows::fs::OpenOptionsExt::share_mode(File::options().read(true), 0)
        .open(file)
        .unwrap();
    #[cfg(unix)]
    let set_mode = |mode| {
        let mode = std::os::unix::fs::PermissionsExt::from_mode(mode);
        fs::set_permissions(file, mode).unwrap();
    };
    #[cfg(unix)]
    set_mode(0);
    let result = during();
    #[cfg(unix)]
    set_mode(0o644);
    result
}

#[test]
fn a_locked_manifest_is_a_read_error_to_try_again() {
    let root = tempfile::tempdir().unwrap();
    widget(root.path(), "alpha", &[(MANIFEST, GOOD), (VIEW, "1")]);
    let manifest = root.path().join("alpha").join(MANIFEST);
    let during = locked(&manifest, || scan(root.path()));
    assert_eq!(error(&during.found[0]), "widget.json n’est pas lisible.");
    assert_eq!(during.unread.keys().collect::<Vec<_>>(), ["alpha"]);
    let after = scan(root.path());
    assert!(after.found[0].manifest.is_ok());
    assert!(after.unread.is_empty());
    // Nothing else tells that the file can be read again.
    assert_eq!(after.found[0].revision, during.found[0].revision);
}

#[test]
fn a_file_that_is_wrong_is_not_a_read_error() {
    let root = tempfile::tempdir().unwrap();
    widget(root.path(), "alpha", &[(MANIFEST, GOOD)]);
    widget(root.path(), "beta", &[(MANIFEST, "{"), (VIEW, "1")]);
    assert!(scan(root.path()).unread.is_empty());
}

#[test]
fn a_widget_without_its_program_is_an_error() {
    let root = tempfile::tempdir().unwrap();
    let manifest = r#"{ "format": 4, "id": "alpha", "name": "Alpha", "description": "D.", "sizes": ["small"], "program": "bin/jeu.exe" }"#;
    widget(root.path(), "alpha", &[(MANIFEST, manifest), (VIEW, "1")]);
    assert_eq!(error(&scan(root.path()).found[0]), "jeu.exe est absent.");
    fs::create_dir_all(root.path().join("alpha/bin/jeu.exe")).unwrap();
    assert_eq!(error(&scan(root.path()).found[0]), "jeu.exe est absent.");
    fs::remove_dir(root.path().join("alpha/bin/jeu.exe")).unwrap();
    widget(root.path(), "alpha", &[("bin/jeu.exe", "MZ")]);
    assert!(scan(root.path()).found[0].manifest.is_ok());
}
