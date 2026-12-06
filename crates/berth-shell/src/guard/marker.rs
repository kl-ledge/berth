//! The guard marker, `run_dir()/guard.json`: what to undo, and which Berth process it
//! belongs to.
//!
//! Format: `{ "version": 1, "owner": { "pid": …, "created": … }, "actions": [] }`,
//! written atomically. A marker is only ever acted on by its owner (clean exit), by
//! the owner's guard, or at a start once its owner no longer runs; any other marker is
//! left alone, so that two Berth runs overlapping for a moment never undo each other.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::log::log_line;
use crate::paths::run_dir;
use crate::process::{current_process, seen, ProcessStamp, Seen};

/// One change to the Windows session that must be undone when Berth ends.
///
/// Lot 1 changes nothing yet, so there is no action; lot 2 adds the native taskbar's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RestoreAction {}

/// Marker format version; a marker of any other version counts as unreadable.
const MARKER_VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
struct Marker {
    version: u32,
    owner: ProcessStamp,
    actions: Vec<RestoreAction>,
}

/// Whose marker it is, seen from process `me`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Claim {
    /// Written by `me`.
    Mine,
    /// Written by another process that still runs, or may (Windows would not say).
    Live,
    /// Written by a process that no longer runs: its id names nothing, or a process
    /// created at another time.
    Left,
}

/// Decides whose marker owned by `owner` is, given what Windows says of its id.
pub(crate) fn claim(owner: ProcessStamp, me: ProcessStamp, owner_now: Seen) -> Claim {
    if owner == me {
        return Claim::Mine;
    }
    match owner_now {
        Seen::Running { created } if created == owner.created => Claim::Live,
        Seen::Unknown => Claim::Live,
        Seen::Running { .. } | Seen::Gone => Claim::Left,
    }
}

fn marker_path() -> PathBuf {
    run_dir().join("guard.json")
}

fn me() -> io::Result<ProcessStamp> {
    current_process()
}

/// Writes this process's marker with `actions`, replacing any previous one atomically.
///
/// # Errors
/// Fails when this process's times cannot be read or the file cannot be written.
pub fn write_marker(actions: &[RestoreAction]) -> io::Result<()> {
    write_at(&marker_path(), me()?, actions)
}

/// Actions of this process's own marker; `None` when the marker is missing or another
/// process's.
pub fn own_marker() -> Option<Vec<RestoreAction>> {
    let me = me().ok()?;
    actions_at(&marker_path(), me, seen, Claim::Mine)
}

/// Removes the marker if this process owns it; succeeds when there is none.
///
/// # Errors
/// Fails when this process's times cannot be read, or the file cannot be removed.
pub fn clear_marker() -> io::Result<()> {
    clear_at(&marker_path(), me()?, seen, Claim::Mine)
}

/// Actions of a marker left by a Berth that no longer runs (it ended without a clean
/// exit, and its guard did not act). `None` when there is no marker, or when its owner
/// still runs.
pub fn pending_marker() -> Option<Vec<RestoreAction>> {
    let me = me().ok()?;
    actions_at(&marker_path(), me, seen, Claim::Left)
}

/// Removes a marker left by a Berth that no longer runs; leaves any other.
///
/// # Errors
/// Fails when this process's times cannot be read, or the file cannot be removed.
pub fn clear_pending_marker() -> io::Result<()> {
    clear_at(&marker_path(), me()?, seen, Claim::Left)
}

/// What the file at `path` holds. An unreadable marker is removed here and reported
/// as such.
enum Read {
    Missing,
    Unreadable,
    Found(Marker),
}

fn read_at(path: &Path) -> Read {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Read::Missing,
        Err(_) => Vec::new(),
    };
    match serde_json::from_slice::<Marker>(&bytes) {
        Ok(marker) if marker.version == MARKER_VERSION => Read::Found(marker),
        _ => {
            if let Err(e) = remove_at(path) {
                log_line(&format!("guard: cannot remove an unreadable marker: {e}"));
            }
            Read::Unreadable
        }
    }
}

pub(crate) fn write_at(
    path: &Path,
    owner: ProcessStamp,
    actions: &[RestoreAction],
) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let marker = Marker {
        version: MARKER_VERSION,
        owner,
        actions: actions.to_vec(),
    };
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    fs::write(&tmp, serde_json::to_vec(&marker)?)?;
    fs::rename(&tmp, path).inspect_err(|_| {
        let _ = fs::remove_file(&tmp);
    })
}

/// Actions of the marker at `path` when `me` has the claim `want` on it. An unreadable
/// marker counts as empty, whatever is wanted, and is removed.
pub(crate) fn actions_at(
    path: &Path,
    me: ProcessStamp,
    look: impl Fn(u32) -> Seen,
    want: Claim,
) -> Option<Vec<RestoreAction>> {
    match read_at(path) {
        Read::Missing => None,
        Read::Unreadable => Some(Vec::new()),
        Read::Found(m) => (claim(m.owner, me, look(m.owner.pid)) == want).then_some(m.actions),
    }
}

/// Removes the marker at `path` when `me` has the claim `want` on it. The check and the
/// removal are two steps; a marker written between them by a starting Berth is the
/// accepted race of ADR 0003.
pub(crate) fn clear_at(
    path: &Path,
    me: ProcessStamp,
    look: impl Fn(u32) -> Seen,
    want: Claim,
) -> io::Result<()> {
    match read_at(path) {
        Read::Found(m) if claim(m.owner, me, look(m.owner.pid)) == want => remove_at(path),
        _ => Ok(()),
    }
}

fn remove_at(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

#[cfg(test)]
mod tests {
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
    fn marker_whose_owner_cannot_be_checked_counts_as_live() {
        assert_eq!(claim(A, B, Seen::Unknown), Claim::Live);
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

    #[test]
    fn clear_marker_is_idempotent() {
        let (_d, path) = marker();
        write_at(&path, A, &[]).unwrap();
        clear_at(&path, A, running(A), Claim::Mine).unwrap();
        clear_at(&path, A, running(A), Claim::Mine).unwrap();
        assert!(!path.exists());
        assert_eq!(actions_at(&path, A, running(A), Claim::Mine), None);
    }

    #[test]
    fn a_live_process_marker_is_neither_cleared_nor_pending_for_another() {
        let (_d, path) = marker();
        write_at(&path, A, &[]).unwrap();
        clear_at(&path, B, running(A), Claim::Mine).unwrap();
        clear_at(&path, B, running(A), Claim::Left).unwrap();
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
        clear_at(&path, B, running(B), Claim::Left).unwrap();
        assert!(!path.exists());
    }

    #[test]
    fn unreadable_marker_counts_as_empty_and_is_removed() {
        let (_d, path) = marker();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, b"{ not json").unwrap();
        assert_eq!(
            actions_at(&path, A, running(A), Claim::Left),
            Some(Vec::new())
        );
        assert!(!path.exists());
    }

    #[test]
    fn marker_without_owner_or_of_another_version_counts_as_empty_and_is_removed() {
        let (_d, path) = marker();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        for text in [
            r#"{ "version": 1, "actions": [] }"#,
            r#"{ "version": 2, "owner": { "pid": 1, "created": 1 }, "actions": [] }"#,
        ] {
            fs::write(&path, text).unwrap();
            assert_eq!(
                actions_at(&path, A, running(A), Claim::Left),
                Some(Vec::new())
            );
            assert!(!path.exists());
        }
    }
}
