//! Guard process: gives Windows back what Berth changed when Berth dies without a
//! clean exit.
//!
//! While Berth runs, its marker (see [`marker`]) lists the [`RestoreAction`]s that undo
//! its changes to the session. A clean exit applies them and removes the marker; the
//! guard, a second Berth process started with `--guard <pid> <created>`, waits for that
//! very process to end and applies its marker if it is still there. The guard never
//! starts Berth again. When to write or clear the marker is the app's job.

pub mod marker;

use std::io;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};

use windows::Win32::Foundation::ERROR_ACCESS_DENIED;
use windows::Win32::System::Threading::{
    CREATE_BREAKAWAY_FROM_JOB, CREATE_NO_WINDOW, DETACHED_PROCESS,
};

use crate::arranging::{set_edge_snapping, set_window_arranging};
use crate::log::log_line;
use crate::paths::run_dir;
use crate::process::{current_process, seen, wait_for_exit, ProcessStamp, Waited};
use crate::taskbar::{
    rebroadcast_taskbar_created, remove_app_bars, restore_native_taskbar, show_native_taskbar,
};
use marker::{actions_at, clear_at, Claim, RestoreAction};

/// Command-line flag that starts the executable as the guard of the process whose id
/// and creation time follow it.
pub const GUARD_ARG: &str = "--guard";

/// Applies `actions` in order and returns how many were applied.
///
/// Safe to call twice with the same list (the next start and the crashed run's guard may
/// both apply it): every [`RestoreAction`] can be repeated.
pub fn restore(actions: &[RestoreAction]) -> usize {
    actions.iter().map(apply).count()
}

fn apply(action: &RestoreAction) {
    match action {
        RestoreAction::ShowNativeTaskbar { autohide } => restore_native_taskbar(*autohide),
        RestoreAction::RemoveAppBars { windows } => remove_app_bars(windows),
        RestoreAction::RebroadcastTaskbarCreated => rebroadcast_taskbar_created(),
        RestoreAction::ShowNativeTaskbarAsIs => show_native_taskbar(),
        RestoreAction::WindowArranging { on } => {
            set_window_arranging(*on);
        }
        RestoreAction::EdgeSnapping(was) => {
            set_edge_snapping(*was);
        }
    }
}

/// Starts this executable again as the guard of the calling process, detached from it:
/// no console, no inherited standard handles, and out of the caller's job when the job
/// allows it, so that ending the job does not end the guard too.
///
/// # Errors
/// Fails when the executable path or this process's times cannot be read, or the
/// process cannot be created.
pub fn spawn_guard() -> io::Result<()> {
    let me = current_process()?;
    let exe = std::env::current_exe()?;
    let spawn = |flags: u32| {
        let mut guard = Command::new(&exe);
        guard
            .arg(GUARD_ARG)
            .arg(me.pid.to_string())
            .arg(me.created.to_string())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(flags);
        crate::spawn::spawn(&mut guard)
    };
    let detached = DETACHED_PROCESS.0 | CREATE_NO_WINDOW.0;
    // A job without JOB_OBJECT_LIMIT_BREAKAWAY_OK refuses the flag with ERROR_ACCESS_DENIED.
    // Source: <https://learn.microsoft.com/windows/win32/procthread/process-creation-flags>
    match spawn(detached | CREATE_BREAKAWAY_FROM_JOB.0) {
        Ok(_) => log_line("guard: spawned outside any job"),
        Err(e) if e.raw_os_error() == Some(ERROR_ACCESS_DENIED.0 as i32) => {
            spawn(detached)?;
            log_line("guard: spawned inside the job, which refuses breakaway");
        }
        Err(e) => return Err(e),
    }
    Ok(())
}

/// Body of the guard process: waits until the process `parent` ends, applies and
/// removes its marker if it is still there, logs what happened, then exits. A marker
/// of another run is left alone. When the parent cannot be watched, the guard leaves
/// everything as it is: the next start handles a marker whose owner is gone. Never
/// starts Berth again.
pub fn run_guard(parent: ProcessStamp) -> ! {
    log_line(&format!("guard: started for {}", parent.pid));
    match wait_for_exit(parent) {
        Waited::Exited | Waited::AlreadyGone => {
            log_line(&settle(&run_dir().join("guard.json"), parent));
        }
        Waited::Failed(e) => log_line(&format!(
            "guard: cannot watch {} ({e}), marker left for the next start",
            parent.pid
        )),
    }
    std::process::exit(0)
}

/// Handles the marker at `path` once `parent` has ended; returns the line to log.
fn settle(path: &Path, parent: ProcessStamp) -> String {
    match actions_at(path, parent, seen, Claim::Mine) {
        Some(actions) => {
            let restored = restore(&actions);
            if let Err(e) = clear_at(path, parent, seen, Claim::Mine, &actions) {
                log_line(&format!("guard: cannot remove the marker: {e}"));
            }
            format!("guard: parent exited, restored {restored} action(s)")
        }
        None if path.exists() => {
            "guard: parent exited cleanly; the marker of another run is left alone".into()
        }
        None => "guard: parent exited cleanly".into(),
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::marker::write_at;
    use super::*;

    const PARENT: ProcessStamp = ProcessStamp {
        pid: 100,
        created: 7,
    };

    fn marker() -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("run").join("guard.json");
        (dir, path)
    }

    #[test]
    fn settle_restores_and_removes_the_parents_marker() {
        let (_d, path) = marker();
        write_at(&path, PARENT, &[]).unwrap();
        assert_eq!(
            settle(&path, PARENT),
            "guard: parent exited, restored 0 action(s)"
        );
        assert!(!path.exists());
    }

    #[test]
    fn settle_without_marker_reports_a_clean_exit() {
        let (_d, path) = marker();
        assert_eq!(settle(&path, PARENT), "guard: parent exited cleanly");
    }

    #[test]
    fn settle_leaves_the_marker_of_a_newer_run_alone() {
        let (_d, path) = marker();
        let newer = current_process().unwrap();
        write_at(&path, newer, &[]).unwrap();
        assert_eq!(
            settle(&path, PARENT),
            "guard: parent exited cleanly; the marker of another run is left alone"
        );
        assert!(path.exists());
    }
}
