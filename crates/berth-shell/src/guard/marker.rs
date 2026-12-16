//! The guard marker, `run_dir()/guard.json`: what to undo, and which Berth process it
//! belongs to.
//!
//! Format: `{ "version": 1, "owner": { "pid": …, "created": … }, "actions": [ … ] }`,
//! written atomically. A marker is only ever acted on by its owner (clean exit), by
//! the owner's guard, or at a start once its owner no longer runs; any other marker is
//! left alone, so that two Berth runs overlapping for a moment never undo each other.
//! A run that writes its marker over another run's takes that run's actions with it,
//! so that none is lost; an older run never writes over a newer run that still runs.

mod file;
mod merge;

use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde::{Deserialize, Serialize};

use crate::arranging::EdgeSnapping;
use crate::log::log_line;
use crate::paths::run_dir;
use crate::process::{current_process, seen, ProcessStamp, Seen};
pub(crate) use file::write_at;
use file::{read_at, remove_at, Read};
use merge::{merge_into, own_then_inherited};

/// One change to the Windows session that must be undone when Berth ends.
///
/// Serialized with its name in an `"action"` field, names and fields in camelCase:
/// `{ "action": "showNativeTaskbar", "autohide": false }`.
///
/// Every action is safe to apply twice, because the same list may be applied by the next
/// start and by the crashed run's guard: showing a taskbar already shown, removing an app
/// bar already removed (or whose window is gone), a second broadcast and writing the
/// arrangement value it already has change nothing more.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "action",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum RestoreAction {
    /// Show the native taskbar again, with its auto-hide state as it was before Berth.
    ShowNativeTaskbar {
        /// Whether the taskbar auto-hid before Berth hid it.
        autohide: bool,
    },
    /// Unregister these app bar windows (raw `HWND` values), so that a window destroyed
    /// without `ABM_REMOVE` does not keep its reserved space.
    RemoveAppBars {
        /// The registered bar windows.
        windows: Vec<isize>,
    },
    /// Broadcast `TaskbarCreated`, so that applications add their notification icons
    /// to Explorer again.
    RebroadcastTaskbarCreated,
    /// Show the native taskbar again without changing its auto-hide state. Written only
    /// as an inherited stand-in for an unreadable marker: a writer that meets a marker it
    /// cannot read or parse keeps the guard's safe default (ADR 0003) among its actions.
    ShowNativeTaskbarAsIs,
    /// Set Windows' window arrangement (Snap) back to the value read before Berth turned it
    /// off. Berth no longer writes it (see [`RestoreAction::EdgeSnapping`]); it is kept for
    /// a marker an older Berth left. A merged marker holds one at most, the first recorded.
    WindowArranging {
        /// Whether arrangement was on before Berth changed it.
        on: bool,
    },
    /// Set Windows' snapping at the screen edges back to the values read before Berth
    /// turned it off. A merged marker holds one at most, the first recorded.
    EdgeSnapping(EdgeSnapping),
}

/// What to undo when a marker exists but cannot be read or parsed: let applications give
/// their icons back to Explorer, then show the native taskbar as it is. The original
/// auto-hide state is unknown, so it is left alone.
///
/// It carries no [`RestoreAction::EdgeSnapping`]: an unreadable marker cannot say the
/// user's values, and Berth's write lasts for the session only, so sign-out gives it back.
pub fn safe_default() -> Vec<RestoreAction> {
    vec![
        RestoreAction::RebroadcastTaskbarCreated,
        RestoreAction::ShowNativeTaskbarAsIs,
    ]
}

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
    /// Written by another process that still runs.
    Live,
    /// Written by another process Windows will not report on: it may still run.
    Unknown,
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
        Seen::Unknown => Claim::Unknown,
        Seen::Running { .. } | Seen::Gone => Claim::Left,
    }
}

fn marker_path() -> PathBuf {
    run_dir().join("guard.json")
}

fn me() -> io::Result<ProcessStamp> {
    current_process()
}

/// Actions taken over from other runs' markers by this process, kept on each write.
static INHERITED: Mutex<Vec<RestoreAction>> = Mutex::new(Vec::new());

/// Writes this process's marker with `actions`, atomically.
///
/// It never drops another run's actions: a marker of an older Berth still quitting, of
/// a Berth Windows will not report on, or of one that ended, has its actions kept after
/// `actions`, on this write and on every later one of this process. A previous marker
/// of this process is replaced. A marker of a newer Berth that still runs is left
/// untouched and nothing is written; the run log says so.
///
/// # Errors
/// Fails when this process's times cannot be read or the file cannot be written.
pub fn write_marker(actions: &[RestoreAction]) -> io::Result<()> {
    let mut inherited = INHERITED.lock().unwrap_or_else(PoisonError::into_inner);
    if !write_merged_at(&marker_path(), me()?, seen, actions, &mut inherited)? {
        log_line("guard: a newer Berth owns the marker; this run's marker was not written");
    }
    Ok(())
}

/// Actions of this process's own marker; `None` when the marker is missing or another
/// process's.
pub fn own_marker() -> Option<Vec<RestoreAction>> {
    let me = me().ok()?;
    actions_at(&marker_path(), me, seen, Claim::Mine)
}

/// Removes the marker if this process owns it and it still holds `read`, the actions
/// [`own_marker`] returned and the caller applied; succeeds when there is none.
///
/// A marker that holds other actions is left: it changed since it was read, or it could
/// not be read and `read` is the safe default, so it is left for the next start.
///
/// # Errors
/// Fails when this process's times cannot be read, or the file cannot be removed.
pub fn clear_marker(read: &[RestoreAction]) -> io::Result<()> {
    clear_at(&marker_path(), me()?, seen, Claim::Mine, read)
}

/// Actions of a marker left by a Berth that no longer runs (it ended without a clean
/// exit, and its guard did not act). `None` when there is no marker, or when its owner
/// still runs.
pub fn pending_marker() -> Option<Vec<RestoreAction>> {
    let me = me().ok()?;
    actions_at(&marker_path(), me, seen, Claim::Left)
}

/// Actions `berth --restore` applies: those of a marker left by a Berth that no longer
/// runs, or of one whose owner Windows will not report on (every action is idempotent, and
/// refusing would leave the taskbar hidden). `None` when there is no marker, or when its
/// owner is known to run.
pub fn restorable_marker() -> Option<Vec<RestoreAction>> {
    restorable_at(&marker_path(), me().ok()?, seen)
}

/// Removes the marker [`restorable_marker`] returned, if it still holds `read`; leaves any
/// other (see [`clear_marker`]).
///
/// # Errors
/// Fails when this process's times cannot be read, or the file cannot be removed.
pub fn clear_restorable_marker(read: &[RestoreAction]) -> io::Result<()> {
    clear_restorable_at(&marker_path(), me()?, seen, read)
}

/// [`restorable_marker`] for the marker at `path`.
pub(crate) fn restorable_at(
    path: &Path,
    me: ProcessStamp,
    look: impl Fn(u32) -> Seen,
) -> Option<Vec<RestoreAction>> {
    actions_at(path, me, &look, Claim::Left).or_else(|| actions_at(path, me, &look, Claim::Unknown))
}

/// [`clear_restorable_marker`] for the marker at `path`.
pub(crate) fn clear_restorable_at(
    path: &Path,
    me: ProcessStamp,
    look: impl Fn(u32) -> Seen,
    read: &[RestoreAction],
) -> io::Result<()> {
    clear_at(path, me, &look, Claim::Left, read)?;
    clear_at(path, me, &look, Claim::Unknown, read)
}

/// Whether a marker file exists, whoever it belongs to and whether it can be read.
pub fn marker_exists() -> bool {
    marker_path().exists()
}

/// Removes a marker left by a Berth that no longer runs, if it still holds `read`, the
/// actions [`pending_marker`] returned and the caller applied; leaves any other (see
/// [`clear_marker`]).
///
/// # Errors
/// Fails when this process's times cannot be read, or the file cannot be removed.
pub fn clear_pending_marker(read: &[RestoreAction]) -> io::Result<()> {
    clear_at(&marker_path(), me()?, seen, Claim::Left, read)
}

/// Writes `me`'s marker at `path` with `actions`, then the actions of other runs;
/// returns whether it wrote.
///
/// A marker of a Berth started after `me` that still runs is left untouched and nothing
/// is written (`false`): `me` is the older run, still exiting, and inheriting the newer
/// run's actions would let `me`'s clean exit undo the newer run's changes while it runs,
/// then delete its marker.
///
/// A marker found there that is not `me`'s (its owner still runs, may run, or is gone)
/// has its actions added to `inherited`, which the caller keeps for the whole run: a
/// later write by `me` replaces `me`'s own actions but keeps them. A marker that cannot
/// be read or parsed may have been another run's: [`safe_default`] is inherited instead.
/// Inherited actions come last, without duplicates: they were recorded first, so an inherited
/// [`RestoreAction::ShowNativeTaskbar`] holds the state from before any Berth changed it,
/// and applying it last makes it the one that stays. [`RestoreAction::EdgeSnapping`] and
/// [`RestoreAction::WindowArranging`] are each kept once, the first recorded: a run started
/// after a crash reads the value the crashed run set, never the user's.
pub(crate) fn write_merged_at(
    path: &Path,
    me: ProcessStamp,
    look: impl Fn(u32) -> Seen,
    actions: &[RestoreAction],
    inherited: &mut Vec<RestoreAction>,
) -> io::Result<bool> {
    match read_at(path) {
        Read::Found(m) => {
            let owner_now = look(m.owner.pid);
            if is_newer_live(m.owner, me, owner_now) {
                return Ok(false);
            }
            if claim(m.owner, me, owner_now) != Claim::Mine {
                merge_into(inherited, m.actions);
            }
        }
        Read::Unreadable => merge_into(inherited, safe_default()),
        Read::Missing => {}
    }
    write_at(path, me, &own_then_inherited(actions, inherited)).map(|()| true)
}

/// Whether the marker of `owner` belongs to a Berth started after `me` that still runs.
/// An owner Windows will not report on is not known to run, so it is not one.
fn is_newer_live(owner: ProcessStamp, me: ProcessStamp, owner_now: Seen) -> bool {
    owner.created > me.created
        && matches!(owner_now, Seen::Running { created } if created == owner.created)
}

/// Actions of the marker at `path` when `me` has the claim `want` on it. A marker that
/// cannot be read or parsed yields [`safe_default`], whatever is wanted, so that the
/// taskbar still comes back; an unparsable one is removed, an unreadable one left.
pub(crate) fn actions_at(
    path: &Path,
    me: ProcessStamp,
    look: impl Fn(u32) -> Seen,
    want: Claim,
) -> Option<Vec<RestoreAction>> {
    match read_at(path) {
        Read::Missing => None,
        Read::Unreadable => Some(safe_default()),
        Read::Found(m) => (claim(m.owner, me, look(m.owner.pid)) == want).then_some(m.actions),
    }
}

/// Removes the marker at `path` when `me` has the claim `want` on it and it holds `read`,
/// the actions applied from it. A marker read as [`safe_default`] but readable now keeps
/// its real actions for the next start. The check and the removal are two steps; a
/// marker written between them by a starting Berth is the accepted race of ADR 0003.
pub(crate) fn clear_at(
    path: &Path,
    me: ProcessStamp,
    look: impl Fn(u32) -> Seen,
    want: Claim,
    read: &[RestoreAction],
) -> io::Result<()> {
    match read_at(path) {
        Read::Found(m) if claim(m.owner, me, look(m.owner.pid)) == want && m.actions == read => {
            remove_at(path)
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
mod arranging_tests;
#[cfg(test)]
mod read_tests;
#[cfg(test)]
mod tests;
