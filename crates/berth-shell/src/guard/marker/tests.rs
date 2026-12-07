//! Tests of [`super`]: ownership, the marker file, its actions and their merge.

use std::fs;

use super::*;

const A: ProcessStamp = ProcessStamp {
    pid: 100,
    created: 7,
};
const B: ProcessStamp = ProcessStamp {
    pid: 200,
    created: 9,
};

fn running(stamp: ProcessStamp) -> impl Fn(u32) -> Seen {
    move |pid| {
        if pid == stamp.pid {
            Seen::Running {
                created: stamp.created,
            }
        } else {
            Seen::Gone
        }
    }
}

fn marker() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("run").join("guard.json");
    (dir, path)
}

#[test]
fn own_marker_is_mine() {
    assert_eq!(claim(A, A, Seen::Running { created: 7 }), Claim::Mine);
}

#[test]
fn marker_of_a_running_process_is_live() {
    assert_eq!(claim(A, B, Seen::Running { created: 7 }), Claim::Live);
}

#[test]
fn marker_whose_owner_cannot_be_checked_is_unknown() {
    assert_eq!(claim(A, B, Seen::Unknown), Claim::Unknown);
}

#[test]
fn restore_on_request_takes_a_marker_whose_owner_cannot_be_checked() {
    // `berth --restore` applies it: every action is idempotent, and refusing would leave
    // the taskbar hidden when Windows will not report on the owner.
    let (_d, path) = marker();
    write_at(&path, A, &[show(true)]).unwrap();
    let unknown = |_| Seen::Unknown;
    assert_eq!(restorable_at(&path, B, unknown), Some(vec![show(true)]));
    assert_eq!(restorable_at(&path, B, running(A)), None);
    clear_restorable_at(&path, B, unknown, &[show(true)]).unwrap();
    assert!(!path.exists());
}

#[test]
fn marker_of_a_dead_process_is_left() {
    assert_eq!(claim(A, B, Seen::Gone), Claim::Left);
}

#[test]
fn marker_whose_pid_was_reused_is_left() {
    assert_eq!(claim(A, B, Seen::Running { created: 8 }), Claim::Left);
}

#[test]
fn same_pid_created_at_another_time_is_not_mine() {
    let reused = ProcessStamp {
        pid: A.pid,
        created: 8,
    };
    assert_eq!(claim(A, reused, Seen::Running { created: 8 }), Claim::Left);
}

#[test]
fn marker_round_trips() {
    let (_d, path) = marker();
    assert_eq!(actions_at(&path, A, running(A), Claim::Mine), None);
    write_at(&path, A, &[]).unwrap();
    let written: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(
        written,
        serde_json::json!({
            "version": 1,
            "owner": { "pid": 100, "created": 7 },
            "actions": []
        })
    );
    assert_eq!(
        actions_at(&path, A, running(A), Claim::Mine),
        Some(Vec::new())
    );
    assert!(!path.with_extension("json.tmp").exists());
}

fn all_actions() -> Vec<RestoreAction> {
    vec![
        RestoreAction::RemoveAppBars {
            windows: vec![0x1234, 0x5678],
        },
        RestoreAction::ShowNativeTaskbar { autohide: true },
        RestoreAction::RebroadcastTaskbarCreated,
        RestoreAction::ShowNativeTaskbarAsIs,
    ]
}

#[test]
fn restore_actions_round_trip() {
    let (_d, path) = marker();
    write_at(&path, A, &all_actions()).unwrap();
    let written: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(
        written["actions"],
        serde_json::json!([
            { "action": "removeAppBars", "windows": [0x1234, 0x5678] },
            { "action": "showNativeTaskbar", "autohide": true },
            { "action": "rebroadcastTaskbarCreated" },
            { "action": "showNativeTaskbarAsIs" }
        ])
    );
    assert_eq!(
        actions_at(&path, A, running(A), Claim::Mine),
        Some(all_actions())
    );
}

fn show(autohide: bool) -> RestoreAction {
    RestoreAction::ShowNativeTaskbar { autohide }
}

fn written(path: &Path, me: ProcessStamp) -> Option<Vec<RestoreAction>> {
    actions_at(path, me, running(me), Claim::Mine)
}

#[test]
fn writing_over_an_older_live_marker_keeps_its_actions_after_ours() {
    let (_d, path) = marker();
    write_at(&path, A, &[show(true)]).unwrap();
    let mut inherited = Vec::new();
    write_merged_at(&path, B, running(A), &[show(false)], &mut inherited).unwrap();
    assert_eq!(written(&path, B), Some(vec![show(false), show(true)]));
}

#[test]
fn an_older_run_never_writes_over_a_newer_live_marker() {
    let (_d, path) = marker();
    write_at(&path, B, &[show(false)]).unwrap();
    let before = fs::read(&path).unwrap();
    let mut inherited = Vec::new();
    let bars = [RestoreAction::RemoveAppBars { windows: vec![1] }];
    let wrote = write_merged_at(&path, A, running(B), &bars, &mut inherited).unwrap();
    assert!(!wrote);
    assert_eq!(fs::read(&path).unwrap(), before);
    assert!(inherited.is_empty());
    assert_eq!(written(&path, B), Some(vec![show(false)]));
}

#[test]
fn a_newer_marker_whose_owner_cannot_be_checked_is_inherited() {
    let (_d, path) = marker();
    write_at(&path, B, &[show(true)]).unwrap();
    let mut inherited = Vec::new();
    let wrote = write_merged_at(&path, A, |_| Seen::Unknown, &[], &mut inherited).unwrap();
    assert!(wrote);
    assert_eq!(written(&path, A), Some(vec![show(true)]));
}

#[test]
fn a_newer_marker_whose_owner_is_gone_is_inherited() {
    let (_d, path) = marker();
    write_at(&path, B, &[show(true)]).unwrap();
    let mut inherited = Vec::new();
    write_merged_at(&path, A, running(A), &[], &mut inherited).unwrap();
    assert_eq!(written(&path, A), Some(vec![show(true)]));
}

#[test]
fn writing_over_a_marker_whose_owner_cannot_be_checked_keeps_its_actions() {
    let (_d, path) = marker();
    write_at(&path, A, &[show(true)]).unwrap();
    let mut inherited = Vec::new();
    write_merged_at(&path, B, |_| Seen::Unknown, &[], &mut inherited).unwrap();
    assert_eq!(written(&path, B), Some(vec![show(true)]));
}

#[test]
fn writing_over_a_left_marker_keeps_its_actions() {
    let (_d, path) = marker();
    write_at(&path, A, &[RestoreAction::RebroadcastTaskbarCreated]).unwrap();
    let mut inherited = Vec::new();
    write_merged_at(&path, B, running(B), &[show(false)], &mut inherited).unwrap();
    assert_eq!(
        written(&path, B),
        Some(vec![show(false), RestoreAction::RebroadcastTaskbarCreated])
    );
}

#[test]
fn inherited_actions_survive_the_owners_next_writes() {
    let (_d, path) = marker();
    write_at(&path, A, &[show(true)]).unwrap();
    let mut inherited = Vec::new();
    write_merged_at(&path, B, running(A), &[], &mut inherited).unwrap();
    write_merged_at(&path, B, running(A), &[show(false)], &mut inherited).unwrap();
    write_merged_at(&path, B, running(A), &[], &mut inherited).unwrap();
    assert_eq!(written(&path, B), Some(vec![show(true)]));
}

#[test]
fn the_owners_rewrite_replaces_its_own_actions() {
    let (_d, path) = marker();
    let mut inherited = Vec::new();
    let bars = |windows: Vec<isize>| RestoreAction::RemoveAppBars { windows };
    write_merged_at(&path, A, running(A), &[bars(vec![1, 2])], &mut inherited).unwrap();
    write_merged_at(&path, A, running(A), &[bars(vec![3])], &mut inherited).unwrap();
    assert_eq!(written(&path, A), Some(vec![bars(vec![3])]));
}

#[test]
fn merged_actions_are_deduplicated_in_order() {
    let (_d, path) = marker();
    write_at(&path, A, &all_actions()).unwrap();
    let mut inherited = Vec::new();
    let ours = [RestoreAction::RebroadcastTaskbarCreated, show(false)];
    write_merged_at(&path, B, running(A), &ours, &mut inherited).unwrap();
    let mut expected = ours.to_vec();
    expected.extend([
        RestoreAction::RemoveAppBars {
            windows: vec![0x1234, 0x5678],
        },
        show(true),
        RestoreAction::ShowNativeTaskbarAsIs,
    ]);
    assert_eq!(written(&path, B), Some(expected));
}

#[test]
fn clear_marker_is_idempotent() {
    let (_d, path) = marker();
    write_at(&path, A, &[]).unwrap();
    clear_at(&path, A, running(A), Claim::Mine, &[]).unwrap();
    clear_at(&path, A, running(A), Claim::Mine, &[]).unwrap();
    assert!(!path.exists());
    assert_eq!(actions_at(&path, A, running(A), Claim::Mine), None);
}

#[test]
fn a_live_process_marker_is_neither_cleared_nor_pending_for_another() {
    let (_d, path) = marker();
    write_at(&path, A, &[]).unwrap();
    clear_at(&path, B, running(A), Claim::Mine, &[]).unwrap();
    clear_at(&path, B, running(A), Claim::Left, &[]).unwrap();
    assert!(path.exists());
    assert_eq!(actions_at(&path, B, running(A), Claim::Left), None);
}

#[test]
fn a_dead_process_marker_is_pending_and_cleared_at_start() {
    let (_d, path) = marker();
    write_at(&path, A, &[]).unwrap();
    assert_eq!(
        actions_at(&path, B, running(B), Claim::Left),
        Some(Vec::new())
    );
    clear_at(&path, B, running(B), Claim::Left, &[]).unwrap();
    assert!(!path.exists());
}
