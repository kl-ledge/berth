//! Tests of [`super`] on markers that cannot be read or parsed: what is left on disk, and
//! the safe default that still gives the taskbar back.

use std::fs::{self, File, OpenOptions};
use std::os::windows::fs::OpenOptionsExt;

use super::file::read_retrying_with;
use super::*;

const A: ProcessStamp = ProcessStamp {
    pid: 100,
    created: 7,
};
const B: ProcessStamp = ProcessStamp {
    pid: 200,
    created: 9,
};

/// `FILE_SHARE_DELETE`: others may delete the file, but neither read nor write it.
/// Source: <https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-createfilew>
const SHARE_DELETE_ONLY: u32 = 0x4;

fn gone(_: u32) -> Seen {
    Seen::Gone
}

fn marker() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("run").join("guard.json");
    (dir, path)
}

fn show(autohide: bool) -> RestoreAction {
    RestoreAction::ShowNativeTaskbar { autohide }
}

/// Holds `path` open the way an antivirus scanner may: reads fail with a sharing
/// violation, a delete would succeed.
fn lock(path: &Path) -> File {
    OpenOptions::new()
        .read(true)
        .share_mode(SHARE_DELETE_ONLY)
        .open(path)
        .unwrap()
}

fn written(path: &Path, me: ProcessStamp) -> Option<Vec<RestoreAction>> {
    actions_at(path, me, gone, Claim::Mine)
}

#[test]
fn the_safe_default_rebroadcasts_then_shows_the_taskbar_as_it_is() {
    assert_eq!(
        safe_default(),
        vec![
            RestoreAction::RebroadcastTaskbarCreated,
            RestoreAction::ShowNativeTaskbarAsIs,
        ]
    );
}

#[test]
fn a_read_error_leaves_the_file() {
    let (_d, path) = marker();
    write_at(&path, A, &[show(false)]).unwrap();
    let held = lock(&path);
    let read = actions_at(&path, B, gone, Claim::Left).unwrap();
    clear_at(&path, B, gone, Claim::Left, &read).unwrap();
    drop(held);
    assert_eq!(read, safe_default());
    assert_eq!(
        actions_at(&path, B, gone, Claim::Left),
        Some(vec![show(false)])
    );
}

#[test]
fn an_unreadable_marker_still_yields_a_restore_that_shows_the_taskbar() {
    let (_d, path) = marker();
    write_at(&path, A, &[show(false)]).unwrap();
    let held = lock(&path);
    for want in [Claim::Mine, Claim::Live, Claim::Left] {
        assert_eq!(actions_at(&path, B, gone, want), Some(safe_default()));
    }
    drop(held);
}

#[test]
fn a_read_error_that_clears_at_once_is_retried() {
    let (_d, path) = marker();
    write_at(&path, A, &[show(true)]).unwrap();
    // The lock goes at the first retry, whatever the machine's load: no timing involved.
    let mut held = Some(lock(&path));
    let mut retries = 0;
    let bytes = read_retrying_with(&path, || {
        retries += 1;
        drop(held.take());
    });
    assert!(bytes.is_ok());
    assert_eq!(retries, 1);
}

#[test]
fn clearing_leaves_a_marker_whose_actions_are_not_those_read() {
    let (_d, path) = marker();
    write_at(&path, A, &[show(false)]).unwrap();
    clear_at(&path, B, gone, Claim::Left, &safe_default()).unwrap();
    assert!(path.exists());
    clear_at(&path, B, gone, Claim::Left, &[show(false)]).unwrap();
    assert!(!path.exists());
}

#[test]
fn writing_over_a_marker_that_cannot_be_read_keeps_the_safe_default() {
    let (_d, path) = marker();
    write_at(&path, A, &[show(false)]).unwrap();
    let mut inherited = Vec::new();
    {
        let _held = lock(&path);
        // Whether the rename then succeeds depends on the sharing; what is inherited is
        // what matters.
        let _ = write_merged_at(&path, B, gone, &[show(true)], &mut inherited);
    }
    assert_eq!(inherited, safe_default());
}

#[test]
fn writing_over_an_unparsable_marker_keeps_the_safe_default_after_ours() {
    let (_d, path) = marker();
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, b"{ not json").unwrap();
    let mut inherited = Vec::new();
    write_merged_at(&path, B, gone, &[show(false)], &mut inherited).unwrap();
    let mut expected = vec![show(false)];
    expected.extend(safe_default());
    assert_eq!(written(&path, B), Some(expected));
}

#[test]
fn an_unparsable_marker_yields_the_safe_default_and_is_removed() {
    let (_d, path) = marker();
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    for text in [
        "{ not json",
        r#"{ "version": 1, "actions": [] }"#,
        r#"{ "version": 2, "owner": { "pid": 1, "created": 1 }, "actions": [] }"#,
    ] {
        fs::write(&path, text).unwrap();
        assert_eq!(
            actions_at(&path, A, gone, Claim::Left),
            Some(safe_default())
        );
        assert!(!path.exists());
    }
}
