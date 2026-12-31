use std::cell::RefCell;

use berth_core::core::Core;
use berth_core::layout::{MonitorId, MonitorInfo, Rect};
use berth_core::settings::Settings;
use tempfile::TempDir;

use super::*;
use crate::external::scan::scan;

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

fn name_of(path: &Path) -> &str {
    path.file_name().unwrap().to_str().unwrap()
}

fn delete_all(folders: &[PathBuf]) {
    for folder in folders {
        delete(folder).unwrap();
    }
}

/// Holds the file `path` as a program that shares it with nobody.
#[cfg(windows)]
fn lock(path: &Path) -> fs::File {
    use std::os::windows::fs::OpenOptionsExt;
    let mut options = fs::OpenOptions::new();
    options.read(true).share_mode(0).open(path).unwrap()
}

const IN_USE: &str = "Un fichier de ce widget est utilisé par un autre programme.";
const PREVIOUS_BETA: &str = ".previous-00000000-0000-4000-8000-000000000000-beta";

fn core() -> Core {
    let area = Rect {
        x: 0,
        y: 0,
        w: 1920,
        h: 1080,
    };
    let monitor = MonitorInfo {
        id: MonitorId("a".into()),
        bounds: area,
        work: area,
        dpi_scale: 1.0,
        primary: true,
    };
    Core::new(Settings::default(), vec![monitor], "0.1.0")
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
    let left = install(root.path(), &kind("beta"), &staged(&root), false, || Ok(())).unwrap();
    assert!(left.is_empty());
    assert_eq!(names(&root), ["alpha", "beta"]);
    assert_eq!(view(&root, "beta"), "new");
}

#[test]
fn a_replacement_swaps_the_folders() {
    let root = root();
    let left = install(root.path(), &kind("alpha"), &staged(&root), true, || Ok(())).unwrap();
    assert_eq!(view(&root, "alpha"), "new");
    // Under a name that no later start takes for a widget to put back.
    assert!(name_of(&left[0]).starts_with(".removed-"), "{left:?}");
    delete_all(&left);
    assert_eq!(names(&root), ["alpha"]);
}

#[test]
fn a_replaced_folder_that_could_not_be_deleted_never_comes_back() {
    let root = root();
    install(root.path(), &kind("alpha"), &staged(&root), true, || Ok(())).unwrap();
    // Nothing was deleted, the widget included: a program held the files.
    uninstall(root.path(), &kind("alpha")).unwrap();
    delete_all(&recover(root.path()));
    assert!(names(&root).is_empty());

    // The same, the new folder being deleted by hand.
    write(&root.path().join("alpha"), "old");
    install(root.path(), &kind("alpha"), &staged(&root), true, || Ok(())).unwrap();
    fs::remove_dir_all(root.path().join("alpha")).unwrap();
    delete_all(&recover(root.path()));
    assert!(names(&root).is_empty());
}

#[test]
fn an_old_folder_that_was_not_put_back_goes_with_the_next_install_or_uninstall() {
    let left_behind = |root: &TempDir| {
        let name = format!(".previous-{}-alpha", new_token());
        write(&root.path().join(name), "older");
        // Another widget's stays: it is not this one's business.
        write(&root.path().join(PREVIOUS_BETA), "beta");
    };
    let root = root();
    left_behind(&root);
    let left = uninstall(root.path(), &kind("alpha")).unwrap();
    assert_eq!(left.len(), 2);
    delete_all(&left);
    assert_eq!(names(&root), [PREVIOUS_BETA]);

    left_behind(&root);
    let left = install(
        root.path(),
        &kind("alpha"),
        &staged(&root),
        false,
        || Ok(()),
    )
    .unwrap();
    assert_eq!(left.len(), 1);
    delete_all(&left);
    assert_eq!(names(&root), [PREVIOUS_BETA, "alpha"]);
    assert_eq!(view(&root, "alpha"), "new");
}

#[test]
fn a_replacement_keeps_the_values_of_the_widget() {
    let root = tempfile::tempdir().unwrap();
    let write_version = |folder: &Path, version: &str| {
        write(folder, version);
        let manifest = format!(
            r#"{{ "id": "alpha", "name": "Alpha", "description": "D.", "sizes": ["small"], "version": "{version}",
                "settings": [{{ "id": "title", "label": "Titre", "type": "text", "default": "Vacances" }}] }}"#
        );
        fs::write(folder.join("widget.json"), manifest).unwrap();
    };
    write_version(&root.path().join("alpha"), "1.0.0");
    let mut core = core();
    core.set_external(scan(root.path()).found);
    core.set_external_value(&kind("alpha"), "title", "Ski".into())
        .unwrap();

    let staged = staging(root.path(), &new_token());
    write_version(&staged, "2.0.0");
    install(root.path(), &kind("alpha"), &staged, true, || Ok(())).unwrap();
    core.set_external(scan(root.path()).found);
    let view = core.snapshot().external.remove(0);
    assert_eq!(view.version.as_deref(), Some("2.0.0"));
    assert_eq!(view.values["title"], "Ski");
}

#[test]
fn a_removal_takes_the_folder_away_then_scans_then_forgets() {
    let root = root();
    let folder = root.path().join("alpha");
    let steps = RefCell::new(Vec::new());
    let step = |name: &'static str| {
        assert!(!folder.exists(), "{name} before the folder is gone");
        steps.borrow_mut().push(name);
    };
    let known = |id: &WidgetKind| id.as_str() == "alpha";
    remove(
        root.path(),
        "alpha",
        known,
        || step("scan"),
        |_| step("forget"),
    )
    .unwrap();
    assert_eq!(steps.into_inner(), ["scan", "forget"]);
    assert!(names(&root).is_empty(), "deleted too");
}

#[test]
fn a_removal_refused_changes_and_forgets_nothing() {
    let root = root();
    write(&root.path().join("photos"), "mine");
    let refused = |id: &str, known: bool| {
        let never = |what: &str| panic!("{what} after a refusal");
        remove(
            root.path(),
            id,
            |_| known,
            || never("scan"),
            |_| never("forget"),
        )
        .unwrap_err()
        .to_string()
    };
    let unknown = "Ce widget n’est plus installé.";
    // A folder that the scan does not know, then names that no widget has.
    assert_eq!(refused("photos", false), unknown);
    for id in ["..", "../photos", "", ".", "Photos", "com1", "a/b", "C:"] {
        assert_eq!(refused(id, true), unknown, "{id:?}");
    }
    assert_eq!(names(&root), ["alpha", "photos"]);

    #[cfg(windows)]
    {
        let _lock = lock(&root.path().join("alpha/view.js"));
        assert_eq!(refused("alpha", true), IN_USE);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let allow = |mode| fs::set_permissions(root.path(), fs::Permissions::from_mode(mode));
        allow(0o500).unwrap();
        let line = refused("alpha", true);
        allow(0o700).unwrap();
        assert_eq!(line, IN_USE);
    }
    assert_eq!(view(&root, "alpha"), "old");
}

#[test]
fn a_folder_nobody_agreed_to_replace_stays() {
    let root = root();
    let refused = install(
        root.path(),
        &kind("alpha"),
        &staged(&root),
        false,
        || Ok(()),
    );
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
    install(root.path(), &kind("alpha"), &gone, true, || Ok(())).unwrap_err();
    assert_eq!(names(&root), ["alpha"]);
    assert_eq!(view(&root, "alpha"), "old");
}

#[test]
fn an_uninstall_moves_the_folder_away_then_deletes_it() {
    let root = root();
    let left = uninstall(root.path(), &kind("alpha")).unwrap();
    assert!(name_of(&left[0]).starts_with(".removed-"), "{left:?}");
    assert!(!root.path().join("alpha").exists());
    delete_all(&left);
    assert!(names(&root).is_empty());
    // Already gone, by hand for instance.
    assert!(uninstall(root.path(), &kind("alpha")).unwrap().is_empty());
}

#[cfg(windows)]
#[test]
fn a_locked_file_refuses_and_the_widget_stays() {
    let root = root();
    let lock = lock(&root.path().join("alpha/view.js"));
    let refused = uninstall(root.path(), &kind("alpha")).unwrap_err();
    assert_eq!(refused.to_string(), IN_USE);
    let refused =
        install(root.path(), &kind("alpha"), &staged(&root), true, || Ok(())).unwrap_err();
    assert_eq!(refused.to_string(), IN_USE);
    drop(lock);
    assert_eq!(view(&root, "alpha"), "old");
}

#[test]
fn a_linked_folder_loses_the_link_not_its_target() {
    let root = root();
    let work = tempfile::tempdir().unwrap();
    write(work.path(), "mine");
    link_folder(work.path(), &root.path().join("beta"));
    let left = uninstall(root.path(), &kind("beta")).unwrap();
    delete_all(&left);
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
    let left = uninstall(root.path(), &kind("alpha")).unwrap();
    delete_all(&left);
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
    // The old folder of `alpha`, which is there, was renamed.
    let [previous, removed, staging] = ours;
    assert_eq!(left.len(), 3);
    assert!(!root.path().join(previous).exists());
    assert!(left.contains(&root.path().join(removed)));
    assert!(left.contains(&root.path().join(staging)));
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

#[test]
fn an_old_folder_left_beside_its_widget_is_renamed_before_it_is_deleted() {
    let root = root();
    let name = format!(".previous-{}-alpha", new_token());
    write(&root.path().join(name), "older");
    let left = recover(root.path());
    assert_eq!(left.len(), 1);
    assert!(name_of(&left[0]).starts_with(".removed-"), "{left:?}");
    assert_eq!(view(&root, name_of(&left[0])), "older");
    // Deleted in part only, then the widget goes: what stays is never put back.
    fs::remove_dir_all(root.path().join("alpha")).unwrap();
    assert_eq!(recover(root.path()), left);
    assert!(!root.path().join("alpha").exists());
}

#[test]
fn a_widget_whose_id_ends_like_another_keeps_its_old_folder_to_itself() {
    let root = root();
    write(&root.path().join("bc"), "bc");
    let name = format!(".previous-{}-a-bc", new_token());
    write(&root.path().join(&name), "a-bc");
    // `bc` is there, and goes: neither is `a-bc`'s folder.
    delete_all(&uninstall(root.path(), &kind("bc")).unwrap());
    assert_eq!(names(&root), [name.as_str(), "alpha"]);
    write(&root.path().join("bc"), "bc");
    assert!(recover(root.path()).is_empty());
    assert_eq!(view(&root, "a-bc"), "a-bc");
    assert_eq!(view(&root, "bc"), "bc");
}

#[test]
fn a_widget_is_gone_only_when_its_folder_is_really_absent() {
    let base = tempfile::tempdir().unwrap();
    let root = base.path().join("widgets");
    // No widgets folder at all, in a folder that is there.
    assert!(is_gone(&root, &kind("alpha")));
    fs::create_dir_all(root.join("alpha")).unwrap();
    assert!(!is_gone(&root, &kind("alpha")), "without a manifest");
    assert!(is_gone(&root, &kind("beta")));
    // The drive or the profile is not there: nothing is known.
    let away = base.path().join("absent").join("widgets");
    assert!(!is_gone(&away, &kind("alpha")));
}

/// As a junction to a drive that was unplugged.
#[cfg(unix)]
#[test]
fn nothing_is_gone_when_the_widgets_folder_leads_nowhere() {
    let base = tempfile::tempdir().unwrap();
    let root = base.path().join("widgets");
    std::os::unix::fs::symlink(base.path().join("unplugged"), &root).unwrap();
    assert!(!is_gone(&root, &kind("alpha")));
}

/// As above, with a real junction.
#[cfg(windows)]
#[test]
fn nothing_is_gone_when_the_widgets_folder_leads_nowhere() {
    let base = tempfile::tempdir().unwrap();
    let (root, drive) = (base.path().join("widgets"), base.path().join("unplugged"));
    fs::create_dir(&drive).unwrap();
    let made = std::process::Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .args([&root, &drive])
        .output()
        .unwrap();
    assert!(made.status.success(), "{made:?}");
    fs::remove_dir(&drive).unwrap();
    assert!(!is_gone(&root, &kind("alpha")));
}

#[test]
fn an_agreement_stays_for_a_widget_replaced_and_not_for_a_new_one() {
    let base = tempfile::tempdir().unwrap();
    fs::create_dir(base.path().join("alpha")).unwrap();
    assert!(agreement_stays(base.path(), &kind("alpha")));
    assert!(!agreement_stays(base.path(), &kind("beta")));
}

#[test]
fn the_question_is_asked_again_before_any_folder_moves() {
    let root = root();
    let asked = std::cell::Cell::new(false);
    let ask = || {
        asked.set(true);
        assert_eq!(view(&root, "alpha"), "old", "the former is still there");
        Ok(())
    };
    install(root.path(), &kind("alpha"), &staged(&root), true, ask).unwrap();
    assert!(asked.get());
    assert_eq!(view(&root, "alpha"), "new");
}

#[test]
fn nothing_is_installed_when_the_question_cannot_be_kept() {
    let root = root();
    for id in ["alpha", "beta"] {
        let staged = staged(&root);
        let refuse = || Err(Problem::Unsaved("disk full".into()));
        let refused = install(root.path(), &kind(id), &staged, true, refuse).unwrap_err();
        assert!(refused.to_string().contains("réglages"), "{refused}");
        assert_eq!(refused.detail(), "disk full");
        assert!(staged.exists(), "left to the caller");
        assert!(!root.path().join("beta").exists());
        assert_eq!(view(&root, "alpha"), "old");
    }
}

#[test]
fn the_former_widget_is_read_after_an_install_that_failed() {
    let root = root();
    let manifest = r#"{ "format": 1, "id": "alpha", "name": "A", "description": "D.", "version": "1.2", "sizes": ["small"] }"#;
    fs::write(root.path().join("alpha").join("widget.json"), manifest).unwrap();
    fs::write(root.path().join("alpha").join("view.js"), "1").unwrap();
    let missing = root.path().join("missing");
    install(root.path(), &kind("alpha"), &missing, true, || Ok(())).unwrap_err();
    let version = |id| super::super::scan::manifest_of(root.path(), &kind(id)).map(|m| m.version);
    assert_eq!(version("alpha"), Some(Some("1.2".into())));
    assert_eq!(version("beta"), None);
}
