//! Berth's life cycle around the core: the marker and guard at start, start with
//! Windows, and the clean exit. See ADR 0003.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use berth_shell::{PreviousExit, RestoreAction};

use crate::log;

/// Environment variable that lets a debug build register itself to start with
/// Windows, for the autostart bench only.
pub const AUTOSTART_DEBUG_VAR: &str = "BERTH_AUTOSTART_DEBUG";

/// Applies and removes a marker left by a Berth that no longer runs (it ended without
/// a clean exit and its guard did not act). A marker of a Berth still running (quitting
/// while this one starts) is left to that Berth and its guard.
pub fn restore_previous_run() {
    if let Some(actions) = berth_shell::pending_marker() {
        let restored = berth_shell::restore(&actions);
        if let Err(e) = berth_shell::clear_pending_marker(&actions) {
            log::line(&format!("start: cannot remove the guard marker: {e}"));
        }
        log::line(&format!(
            "start: previous run did not exit cleanly, restored {restored} action(s)"
        ));
    }
}

/// What `berth --restore` applies, given the marker it may apply (`pending`: left by a
/// Berth that no longer runs, or by one Windows will not report on) and whether a marker
/// file exists at all.
///
/// The pending marker holds the real auto-hide state, so it wins. A marker that exists but
/// is not pending belongs to a Berth known to run: nothing is applied, since that Berth
/// would hide the taskbar again and its own tray window would be shown. Without any
/// marker, the taskbar is shown with auto-hide off, the owner's setting (ADR 0005).
pub fn restore_request(
    pending: Option<Vec<RestoreAction>>,
    marker_exists: bool,
) -> Option<Vec<RestoreAction>> {
    match pending {
        Some(actions) => Some(actions),
        None if marker_exists => None,
        None => Some(vec![
            RestoreAction::ShowNativeTaskbar { autohide: false },
            RestoreAction::RebroadcastTaskbarCreated,
        ]),
    }
}

/// Body of `berth --restore`: applies [`restore_request`], removes the pending marker it
/// applied, and logs what it did.
pub fn restore_on_request() {
    let pending = berth_shell::restorable_marker();
    let from_marker = pending.is_some();
    let Some(actions) = restore_request(pending, berth_shell::marker_exists()) else {
        log::line("restore: a running Berth owns the marker; quit it first, nothing done");
        return;
    };
    berth_shell::restore(&actions);
    if from_marker {
        if let Err(e) = berth_shell::clear_restorable_marker(&actions) {
            log::line(&format!("restore: cannot remove the guard marker: {e}"));
        }
    }
    log::line(&format!(
        "restore: native taskbar given back on request, {}",
        if from_marker {
            "from the marker of a previous run"
        } else {
            "auto-hide off (no marker)"
        }
    ));
}

/// Writes the marker, then starts the guard. In this order, a crash between the two
/// leaves the marker for the next start; the reverse could let the guard find no
/// marker for a run that then crashed. Returns whether the guard runs: without it a
/// crash would leave the native taskbar hidden, so the caller must not hide it
/// (`CLAUDE.md` rule 8).
pub fn arm_guard() -> bool {
    if let Err(e) = berth_shell::write_marker(&[]) {
        log::line(&format!("guard: cannot write the marker, no guard: {e}"));
        return false;
    }
    if let Err(e) = berth_shell::spawn_guard() {
        log::line(&format!("guard: cannot start: {e}"));
        return false;
    }
    true
}

/// Whether to write the Run value, given the setting, the build and the opt-in: a
/// debug build never registers its temporary path unless the bench asks for it.
/// `false` means the value is deleted.
pub fn registers(on: bool, debug_build: bool, debug_opt_in: bool) -> bool {
    on && (!debug_build || debug_opt_in)
}

/// Brings the registry in line with the setting `on` (see [`registers`]); a failure is
/// logged and the setting keeps its value.
pub fn align_autostart(on: bool) {
    let opt_in = std::env::var_os(AUTOSTART_DEBUG_VAR).is_some_and(|v| v == "1");
    let register = registers(on, cfg!(debug_assertions), opt_in);
    if on && !register {
        log::line("autostart: not registered from a debug build");
    }
    if let Err(e) = berth_shell::set_autostart(register) {
        log::line(&format!(
            "autostart: cannot turn {}: {e}",
            if register { "on" } else { "off" }
        ));
    }
}

/// The actions of the own marker still to apply at a clean exit: those the exit has not
/// already undone itself, in the marker's order.
///
/// What remains is mostly what this run took over from other runs' markers, such as
/// an older run's `ShowNativeTaskbar` holding the auto-hide state from before any Berth;
/// it still comes last, so it stays the state that wins. Skipping what was undone keeps
/// the native taskbar from being set and shown twice.
pub fn left_to_undo(marker: Vec<RestoreAction>, undone: &[RestoreAction]) -> Vec<RestoreAction> {
    marker
        .into_iter()
        .filter(|action| !undone.contains(action))
        .collect()
}

static EXITED: AtomicBool = AtomicBool::new(false);

/// Applies what is left of the own marker once the exit undid `undone` (see
/// [`left_to_undo`]), then removes the marker, so that the guard ends without doing
/// anything. Runs once, on the first of the app's exit and the session's end; the
/// exit order is in [`crate::taskbar`].
pub fn clean_exit(undone: &[RestoreAction]) {
    if EXITED.swap(true, Ordering::SeqCst) {
        return;
    }
    let marker = berth_shell::own_marker().unwrap_or_default();
    berth_shell::restore(&left_to_undo(marker.clone(), undone));
    if let Err(e) = berth_shell::clear_marker(&marker) {
        log::line(&format!("quit: cannot remove the guard marker: {e}"));
    }
    log::line("quit: clean exit");
}

/// Longest wait, at start, for a Berth that is quitting. Its exit takes well under a
/// second (bench D3); past this, it is taken as hung, and the single-instance lock
/// decides as before.
const LONGEST_EXIT: Duration = Duration::from_secs(10);

static QUITTING: AtomicBool = AtomicBool::new(false);

/// Whether this Berth began to quit: it does not come back from there.
pub fn is_quitting() -> bool {
    QUITTING.load(Ordering::SeqCst)
}

/// The session ends, and Berth with it: nothing is repaired nor started again. No exit is
/// announced, since no Berth starts now.
pub fn session_ends() {
    QUITTING.store(true, Ordering::SeqCst);
}

/// Tells a Berth that starts now that this one is quitting, so that it waits for the end
/// of this exit instead of handing its command line to it. First thing of every exit.
pub fn announce_exit(identifier: &str) {
    QUITTING.store(true, Ordering::SeqCst);
    if let Err(e) = berth_shell::announce_exit(identifier) {
        log::line(&format!("quit: exit not announced: {e}"));
    }
}

/// Exits Berth, announcing it first (see [`announce_exit`]): the event loop reaches
/// `ExitRequested` only later, and a Berth started meanwhile would be handed to this one.
pub fn exit(app: &tauri::AppHandle) {
    announce_exit(&app.config().identifier);
    app.exit(0);
}

/// Exits as [`exit`] does and starts Berth again with the flag `arg`.
pub fn start_again(app: &tauri::AppHandle, arg: &str) {
    // First: the new one waits for the end of this exit.
    announce_exit(&app.config().identifier);
    let started = std::env::current_exe()
        .and_then(|berth| berth_shell::spawn(std::process::Command::new(berth).arg(arg)));
    if let Err(e) = started {
        log::line(&format!("quit: Berth not started again: {e}"));
    }
    app.exit(0);
}

/// At start, before the single-instance lock: waits for a Berth under `identifier` that
/// announced its exit to end, so that a quick relaunch is not handed to it and lost.
pub fn wait_for_previous_exit(identifier: &str) {
    match berth_shell::wait_for_exit(identifier, LONGEST_EXIT) {
        PreviousExit::None => {}
        PreviousExit::Ended => log::line("start: waited for the previous Berth to quit"),
        PreviousExit::StillRunning => log::line(&format!(
            "start: the previous Berth still quits after {} s",
            LONGEST_EXIT.as_secs()
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_build_follows_the_setting() {
        assert!(registers(true, false, false));
        assert!(!registers(false, false, false));
    }

    #[test]
    fn debug_build_never_registers_without_the_opt_in() {
        assert!(!registers(true, true, false));
        assert!(!registers(false, true, false));
    }

    #[test]
    fn exit_skips_what_it_already_undid() {
        let marker = vec![
            RestoreAction::RemoveAppBars { windows: vec![1] },
            RestoreAction::RebroadcastTaskbarCreated,
            RestoreAction::ShowNativeTaskbar { autohide: false },
        ];
        let undone = [
            RestoreAction::RemoveAppBars { windows: vec![1] },
            RestoreAction::ShowNativeTaskbar { autohide: false },
        ];
        assert_eq!(
            left_to_undo(marker, &undone),
            vec![RestoreAction::RebroadcastTaskbarCreated]
        );
    }

    #[test]
    fn exit_keeps_another_runs_actions_last() {
        let marker = vec![
            RestoreAction::RemoveAppBars { windows: vec![1] },
            RestoreAction::ShowNativeTaskbar { autohide: true },
            RestoreAction::RemoveAppBars { windows: vec![7] },
            RestoreAction::ShowNativeTaskbar { autohide: false },
        ];
        let undone = [
            RestoreAction::RemoveAppBars { windows: vec![1] },
            RestoreAction::ShowNativeTaskbar { autohide: true },
        ];
        assert_eq!(
            left_to_undo(marker, &undone),
            vec![
                RestoreAction::RemoveAppBars { windows: vec![7] },
                RestoreAction::ShowNativeTaskbar { autohide: false },
            ]
        );
    }

    #[test]
    fn exit_that_undid_nothing_applies_the_whole_marker() {
        let marker = vec![
            RestoreAction::RebroadcastTaskbarCreated,
            RestoreAction::ShowNativeTaskbar { autohide: false },
        ];
        assert_eq!(left_to_undo(marker.clone(), &[]), marker);
    }

    #[test]
    fn restore_on_request_applies_the_pending_marker() {
        let marker = vec![
            RestoreAction::RebroadcastTaskbarCreated,
            RestoreAction::ShowNativeTaskbar { autohide: true },
        ];
        assert_eq!(restore_request(Some(marker.clone()), true), Some(marker));
    }

    #[test]
    fn restore_on_request_without_a_marker_shows_the_taskbar() {
        assert_eq!(
            restore_request(None, false),
            Some(vec![
                RestoreAction::ShowNativeTaskbar { autohide: false },
                RestoreAction::RebroadcastTaskbarCreated,
            ])
        );
    }

    #[test]
    fn restore_on_request_leaves_a_running_berth_alone() {
        assert_eq!(restore_request(None, true), None);
    }

    #[test]
    fn debug_build_registers_with_the_opt_in() {
        assert!(registers(true, true, true));
        assert!(!registers(false, true, true));
    }
}
