use tempfile::TempDir;

use super::*;

fn kind(id: &str) -> WidgetKind {
    WidgetKind::parse(id).unwrap()
}

/// A widgets folder holding `alpha`, whose `view.js` is « old ».
fn root() -> TempDir {
    let root = tempfile::tempdir().unwrap();
    write(&root.path().join("alpha"), "old");
    root
}

fn write(folder: &Path, view: &str) {
    fs::create_dir_all(folder).unwrap();
    fs::write(folder.join("view.js"), view).unwrap();
}

/// What is unpacked and waits to be installed.
fn staged(root: &TempDir) -> PathBuf {
    let staged = staging(root.path(), &new_token());
    write(&staged, "new");
    staged
}

fn view(root: &TempDir, folder: &str) -> String {
    fs::read_to_string(root.path().join(folder).join("view.js")).unwrap()
}

fn names(root: &TempDir) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(root.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

/// Makes `link` lead to the folder `target`; a junction on Windows, which needs no right.
fn link_folder(target: &Path, link: &Path) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, link).unwrap();
    #[cfg(windows)]
    assert!(std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .args([link, target])
        .output()
        .unwrap()
        .status
        .success());
}

#[test]
fn a_new_widget_takes_its_folder() {
    let root = root();
    let left = install(root.path(), &kind("beta"), &staged(&root), false).unwrap();
    assert_eq!(left, None);
    assert_eq!(names(&root), ["alpha", "beta"]);
    assert_eq!(view(&root, "beta"), "new");
}

#[test]
fn a_replacement_swaps_the_folders() {
    let root = root();
    let left = install(root.path(), &kind("alpha"), &staged(&root), true).unwrap();
    assert_eq!(view(&root, "alpha"), "new");
    delete(&left.expect("the previous folder")).unwrap();
    assert_eq!(names(&root), ["alpha"]);
}

#[test]
fn a_folder_nobody_agreed_to_replace_stays() {
    let root = root();
    let refused = install(root.path(), &kind("alpha"), &staged(&root), false);
    assert_eq!(
        refused.unwrap_err().to_string(),
        "Un dossier « alpha » est déjà dans le dossier des widgets."
    );
    assert_eq!(view(&root, "alpha"), "old");
}

#[test]
fn when_the_second_rename_fails_the_old_folder_is_back() {
    let root = root();
    let gone = staging(root.path(), &new_token());
    install(root.path(), &kind("alpha"), &gone, true).unwrap_err();
    assert_eq!(names(&root), ["alpha"]);
    assert_eq!(view(&root, "alpha"), "old");
}

#[test]
fn an_uninstall_moves_the_folder_away_then_deletes_it() {
    let root = root();
    let left = uninstall(root.path(), &kind("alpha")).unwrap().unwrap();
    let hidden = left.file_name().unwrap().to_str().unwrap();
    assert!(hidden.starts_with(".removed-"), "{hidden}");
    assert!(!root.path().join("alpha").exists());
    delete(&left).unwrap();
    assert!(names(&root).is_empty());
    // Already gone, by hand for instance.
    assert_eq!(uninstall(root.path(), &kind("alpha")).unwrap(), None);
}

#[cfg(windows)]
#[test]
fn a_locked_file_refuses_and_the_widget_stays() {
    use std::os::windows::fs::OpenOptionsExt;

    let root = root();
    let line = "Un fichier de ce widget est utilisé par un autre programme.";
    let lock = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(root.path().join("alpha/view.js"))
        .unwrap();
    let refused = uninstall(root.path(), &kind("alpha")).unwrap_err();
    assert_eq!(refused.to_string(), line);
    let refused = install(root.path(), &kind("alpha"), &staged(&root), true).unwrap_err();
    assert_eq!(refused.to_string(), line);
    drop(lock);
    assert_eq!(view(&root, "alpha"), "old");
}

#[test]
fn a_linked_folder_loses_the_link_not_its_target() {
    let root = root();
    let work = tempfile::tempdir().unwrap();
    write(work.path(), "mine");
    link_folder(work.path(), &root.path().join("beta"));
    let left = uninstall(root.path(), &kind("beta")).unwrap().unwrap();
    delete(&left).unwrap();
    assert_eq!(names(&root), ["alpha"]);
    assert_eq!(
        fs::read_to_string(work.path().join("view.js")).unwrap(),
        "mine"
    );
}

#[test]
fn a_link_inside_a_folder_is_removed_not_followed() {
    let root = root();
    let work = tempfile::tempdir().unwrap();
    write(work.path(), "mine");
    link_folder(work.path(), &root.path().join("alpha").join("work"));
    let left = uninstall(root.path(), &kind("alpha")).unwrap().unwrap();
    delete(&left).unwrap();
    assert!(names(&root).is_empty());
    assert_eq!(
        fs::read_to_string(work.path().join("view.js")).unwrap(),
        "mine"
    );
}

#[test]
fn what_an_interrupted_run_left_is_found_and_the_rest_is_not_touched() {
    let root = root();
    let token = new_token();
    let ours = [
        format!(".previous-{token}-alpha"),
        format!(".removed-{token}"),
        format!(".staging-{token}"),
    ];
    for name in &ours {
        write(&root.path().join(name), "left");
    }
    // Names that only look like Berth's.
    for name in [".git", ".staging-notes", ".removed-1", ".previous-alpha"] {
        write(&root.path().join(name), "mine");
    }
    let mut left = recover(root.path());
    left.sort();
    assert_eq!(left, ours.map(|name| root.path().join(name)));
    assert_eq!(view(&root, "alpha"), "old");
}

#[test]
fn a_replacement_interrupted_half_way_is_undone() {
    let root = root();
    let hidden = format!(".previous-{}-alpha", new_token());
    fs::rename(root.path().join("alpha"), root.path().join(hidden)).unwrap();
    assert!(recover(root.path()).is_empty());
    assert_eq!(names(&root), ["alpha"]);
    assert!(recover(&root.path().join("absent")).is_empty());
}
