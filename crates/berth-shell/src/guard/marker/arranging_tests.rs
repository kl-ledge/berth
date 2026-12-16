//! Tests of [`super`] for [`RestoreAction::EdgeSnapping`] and the older
//! [`RestoreAction::WindowArranging`]: their form in the marker, and their merge, which
//! keeps one of each, the first recorded.

use std::fs;

use super::*;

const CRASHED: ProcessStamp = ProcessStamp {
    pid: 100,
    created: 7,
};
const NEXT: ProcessStamp = ProcessStamp {
    pid: 200,
    created: 9,
};

fn arranging(on: bool) -> RestoreAction {
    RestoreAction::WindowArranging { on }
}

fn edges(on: bool) -> RestoreAction {
    RestoreAction::EdgeSnapping(EdgeSnapping {
        dock_moving: on,
        snap_sizing: on,
    })
}

fn gone(_: u32) -> Seen {
    Seen::Gone
}

fn marker() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("run").join("guard.json");
    (dir, path)
}

fn written(path: &Path, me: ProcessStamp) -> Option<Vec<RestoreAction>> {
    actions_at(
        path,
        me,
        |_| Seen::Running {
            created: me.created,
        },
        Claim::Mine,
    )
}

#[test]
fn window_arranging_round_trips_and_is_kept_on_merge() {
    let (_d, path) = marker();
    write_at(&path, CRASHED, &[arranging(true)]).unwrap();
    let json: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(
        json["actions"],
        serde_json::json!([{ "action": "windowArranging", "on": true }])
    );
    let mut inherited = Vec::new();
    let ours = [RestoreAction::RebroadcastTaskbarCreated];
    write_merged_at(&path, NEXT, gone, &ours, &mut inherited).unwrap();
    assert_eq!(
        written(&path, NEXT),
        Some(vec![
            RestoreAction::RebroadcastTaskbarCreated,
            arranging(true)
        ])
    );
}

#[test]
fn a_run_after_a_crash_never_records_off_over_the_users_value() {
    // The crashed run turned arranging off; the next one reads "off" and records it. The
    // user's value, recorded first by the crashed run, is the one that must come back.
    let (_d, path) = marker();
    write_at(&path, CRASHED, &[arranging(true)]).unwrap();
    let mut inherited = Vec::new();
    let ours = [
        RestoreAction::ShowNativeTaskbar { autohide: false },
        arranging(false),
    ];
    write_merged_at(&path, NEXT, gone, &ours, &mut inherited).unwrap();
    let expected = vec![
        RestoreAction::ShowNativeTaskbar { autohide: false },
        arranging(true),
    ];
    assert_eq!(written(&path, NEXT), Some(expected.clone()));
    // The run's later writes keep it too.
    write_merged_at(&path, NEXT, gone, &ours, &mut inherited).unwrap();
    assert_eq!(written(&path, NEXT), Some(expected));
}

#[test]
fn inherited_arranging_keeps_the_first_marker_read() {
    let (_d, path) = marker();
    let mut inherited = Vec::new();
    write_at(&path, CRASHED, &[arranging(true)]).unwrap();
    write_merged_at(&path, NEXT, gone, &[], &mut inherited).unwrap();
    let other = ProcessStamp {
        pid: 300,
        created: 11,
    };
    write_at(&path, other, &[arranging(false)]).unwrap();
    write_merged_at(&path, NEXT, gone, &[], &mut inherited).unwrap();
    assert_eq!(written(&path, NEXT), Some(vec![arranging(true)]));
}

#[test]
fn a_runs_own_arranging_is_kept_when_nothing_is_inherited() {
    let (_d, path) = marker();
    let mut inherited = Vec::new();
    write_merged_at(&path, NEXT, gone, &[arranging(true)], &mut inherited).unwrap();
    write_merged_at(&path, NEXT, gone, &[arranging(false)], &mut inherited).unwrap();
    assert_eq!(written(&path, NEXT), Some(vec![arranging(false)]));
}

#[test]
fn edge_snapping_round_trips() {
    let (_d, path) = marker();
    write_at(&path, CRASHED, &[edges(true)]).unwrap();
    let json: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(
        json["actions"],
        serde_json::json!([{ "action": "edgeSnapping", "dockMoving": true, "snapSizing": true }])
    );
    assert_eq!(written(&path, CRASHED), Some(vec![edges(true)]));
}

#[test]
fn a_run_after_a_crash_keeps_the_users_edges() {
    let (_d, path) = marker();
    write_at(&path, CRASHED, &[edges(true)]).unwrap();
    let mut inherited = Vec::new();
    write_merged_at(&path, NEXT, gone, &[edges(false)], &mut inherited).unwrap();
    assert_eq!(written(&path, NEXT), Some(vec![edges(true)]));
}

#[test]
fn the_marker_of_an_older_berth_gives_arranging_back_beside_the_edges() {
    let (_d, path) = marker();
    write_at(&path, CRASHED, &[arranging(true)]).unwrap();
    let mut inherited = Vec::new();
    write_merged_at(&path, NEXT, gone, &[edges(true)], &mut inherited).unwrap();
    assert_eq!(
        written(&path, NEXT),
        Some(vec![edges(true), arranging(true)])
    );
}
