//! The native taskbar's life cycle around Berth's: hidden at start, its undo kept in the
//! guard marker while Berth runs, given back at a clean exit, hidden again after an
//! Explorer restart. See ADR 0003 (marker, exit order) and ADR 0005 (the technique).
//!
//! This module decides when; `berth_shell::NativeTaskbar` and the guard do the Win32
//! work. It does not place the bars ([`crate::bar`]) and does not read the marker at
//! start ([`crate::lifecycle`]).
//!
//! [`NativeTaskbar`] is `Send`, so the state sits behind a mutex any thread may take:
//! the session's end is handled on the event listener's thread.

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use berth_shell::{NativeTaskbar, RestoreAction};
use tauri::AppHandle;

use crate::bar;
use crate::lifecycle;
use crate::log;
use crate::placement::arranging;
use crate::tray;

/// What this run changed in the session, and whether it is still allowed to record it.
struct State {
    /// The hidden native taskbar; `None` when hiding failed or once given back.
    taskbar: Option<NativeTaskbar>,
    /// The auto-hide state read before hiding, as written in the marker; `None` when the
    /// marker could not be written and the taskbar was left alone.
    autohide_was: Option<bool>,
    /// Raw handles of the registered app bar windows (bars, then the dock), as last
    /// written in the marker.
    bar_windows: Vec<isize>,
    /// Whether the marker asks the guard to turn Windows' snapping back on
    /// ([`crate::placement::arranging`]).
    arranging_taken: bool,
    /// Set by the exit: the marker is no longer written, so that a bar change late in
    /// the exit cannot bring back a marker the exit removed.
    stopping: bool,
}

static STATE: Mutex<State> = Mutex::new(State {
    taskbar: None,
    autohide_was: None,
    bar_windows: Vec::new(),
    arranging_taken: false,
    stopping: false,
});

fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What the guard must undo for this run, in this order: unregister the bars, let
/// applications give their icons back to Explorer, show the native taskbar with the
/// auto-hide state it had, then turn Windows' snapping back on when Berth turned it off
/// (`arranging_taken`). Without bars there is nothing to unregister; when the taskbar is
/// not to be hidden (`autohide_was` is `None`) there is no taskbar to show.
pub fn marker_actions(
    bar_windows: &[isize],
    autohide_was: Option<bool>,
    arranging_taken: bool,
) -> Vec<RestoreAction> {
    let mut actions = Vec::new();
    if !bar_windows.is_empty() {
        actions.push(RestoreAction::RemoveAppBars {
            windows: bar_windows.to_vec(),
        });
    }
    actions.push(RestoreAction::RebroadcastTaskbarCreated);
    if let Some(autohide) = autohide_was {
        actions.push(RestoreAction::ShowNativeTaskbar { autohide });
    }
    if arranging_taken {
        actions.push(RestoreAction::WindowArranging { on: true });
    }
    actions
}

/// Writes the marker that gives the native taskbar back, then hides it. Call once,
/// after the pending marker of a previous run was applied and the guard armed;
/// `guarded` says whether the guard runs. Without a guard nothing is hidden: a crash
/// would leave Windows without a taskbar until the next start.
///
/// The auto-hide state is read first and written in the marker before anything changes
/// (`CLAUDE.md` rule 8): a crash at any point after the write leaves a marker that
/// restores the original state. If the marker cannot be written, or hiding fails, Berth
/// runs beside the visible native taskbar; the bars still reserve their space.
pub fn start(guarded: bool) {
    if !guarded {
        log::line("taskbar: no guard to restore it, the native taskbar stays visible");
        return;
    }
    let autohide = NativeTaskbar::autohide_now();
    let written = {
        let mut state = state();
        state.autohide_was = Some(autohide);
        let written = write(&state);
        if !written {
            state.autohide_was = None;
        }
        written
    };
    if !written {
        log::line("taskbar: no marker to restore it, the native taskbar stays visible");
        return;
    }
    // Outside the lock: hiding waits on Explorer.
    match NativeTaskbar::hide() {
        Ok((taskbar, found)) => {
            log::line(&format!(
                "taskbar: native taskbar hidden, auto-hide was {}",
                if autohide { "on" } else { "off" }
            ));
            if found != autohide {
                // The value read before hiding is the one in the marker; keep it.
                log::line("taskbar: auto-hide changed between the read and the hiding");
            }
            state().taskbar = Some(taskbar);
        }
        // The marker keeps `ShowNativeTaskbar` with the original state: applying it to a
        // taskbar `hide` already gave back changes nothing.
        Err(e) => log::line(&format!(
            "taskbar: cannot hide the native taskbar, Berth runs beside it: {e}"
        )),
    }
}

/// Records the app bar windows registered now (bars, then the dock), rewriting the
/// marker when they changed. Called by [`bar::sync_bars`] and `dock::sync_dock` after
/// each pass; does nothing once the exit began.
pub fn bar_windows_now(windows: Vec<isize>) {
    let mut state = state();
    if state.stopping || state.bar_windows == windows {
        return;
    }
    state.bar_windows = windows;
    let _ = write(&state);
}

/// Records in the marker that the guard must turn Windows' snapping back on, before
/// Berth turns it off; returns whether the marker now holds it. Refused once the exit
/// began.
pub fn record_arranging() -> bool {
    let mut state = state();
    if state.stopping {
        return false;
    }
    state.arranging_taken = true;
    let written = write(&state);
    if !written {
        state.arranging_taken = false;
    }
    written
}

/// Writes the marker for `state`; returns whether it was written.
fn write(state: &State) -> bool {
    let actions = marker_actions(
        &state.bar_windows,
        state.autohide_was,
        state.arranging_taken,
    );
    match berth_shell::write_marker(&actions) {
        Ok(()) => true,
        Err(e) => {
            log::line(&format!("guard: cannot write the marker: {e}"));
            false
        }
    }
}

/// Answers an Explorer restart (decision A of the plan): hides the new taskbars,
/// registers the bars and the dock again on the main thread, then places the tiles
/// once that reservation is visible ([`crate::app::settle_monitors`]). The notification
/// area is collected again afterwards. Tiles are not placed here, before the work area
/// returns.
pub fn explorer_restarted(app: &AppHandle) {
    if let Some(taskbar) = &state().taskbar {
        taskbar.hide_again();
    }
    bar::later(app, |app| {
        bar::reregister_all();
        crate::app::settle_monitors(app);
    });
    tray::mark_restart(app);
    tray::recollect_later(app);
}

/// How long ago Explorer last showed the hidden native taskbar; `None` when Berth does not
/// hide it or it never showed.
pub fn since_last_show() -> Option<Duration> {
    state().taskbar.as_ref()?.since_last_show()
}

/// Destroys the tray host at the exit, after the bars and before the native taskbar comes
/// back. Destroying it broadcasts `TaskbarCreated`, so that applications give their icons
/// back to Explorer: when it did, that broadcast is what the marker no longer needs.
fn release_tray(app: &AppHandle) -> Option<RestoreAction> {
    tray::release(app).then_some(RestoreAction::RebroadcastTaskbarCreated)
}

/// Clean exit from the main thread (`RunEvent::Exit`, reached by « Quitter Berth »): the
/// bars are destroyed (each sends `ABM_REMOVE`), then the tray host, then the native
/// taskbar is given back, then the marker is settled and removed. Safe to call again.
pub fn stop(app: &AppHandle) {
    let bar_windows = begin_stop();
    bar::close_all(app);
    let removed = (!bar_windows.is_empty()).then_some(RestoreAction::RemoveAppBars {
        windows: bar_windows,
    });
    let broadcast = release_tray(app);
    finish(removed.into_iter().chain(broadcast).collect());
}

/// Clean exit from the event listener's thread when the session ends. The bars and the
/// tray host belong to the main thread and are not touched: the marker's
/// `RemoveAppBars` and `RebroadcastTaskbarCreated`, safe from any thread, undo them.
/// Windows may end the process as soon as this returns, so it finishes everything.
pub fn session_ending() {
    begin_stop();
    finish(Vec::new());
}

/// Stops the marker writes and returns the bar windows it last recorded.
fn begin_stop() -> Vec<isize> {
    let mut state = state();
    state.stopping = true;
    state.bar_windows.clone()
}

/// Gives the native taskbar back by dropping it, outside the lock since the drop waits
/// on its thread and on Explorer, then settles the marker. `already_undone` holds the
/// actions the caller carried out (bars removed, `TaskbarCreated` broadcast).
fn finish(already_undone: Vec<RestoreAction>) {
    let (taskbar, autohide_was) = {
        let mut state = state();
        (state.taskbar.take(), state.autohide_was)
    };
    let mut undone = already_undone;
    undone.extend(arranging::give_back());
    if let Some(taskbar) = taskbar {
        drop(taskbar);
        if let Some(autohide) = autohide_was {
            undone.push(RestoreAction::ShowNativeTaskbar { autohide });
        }
    }
    lifecycle::clean_exit(&undone);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marker_lists_bars_then_broadcast_then_taskbar() {
        assert_eq!(
            marker_actions(&[0x10, 0x20], Some(false), false),
            vec![
                RestoreAction::RemoveAppBars {
                    windows: vec![0x10, 0x20]
                },
                RestoreAction::RebroadcastTaskbarCreated,
                RestoreAction::ShowNativeTaskbar { autohide: false },
            ]
        );
    }

    #[test]
    fn marker_gives_snapping_back_last_only_when_berth_took_it() {
        assert_eq!(
            marker_actions(&[], Some(false), true).last(),
            Some(&RestoreAction::WindowArranging { on: true })
        );
        assert!(!marker_actions(&[], Some(false), false)
            .iter()
            .any(|a| matches!(a, RestoreAction::WindowArranging { .. })));
    }

    #[test]
    fn marker_keeps_the_original_autohide() {
        assert_eq!(
            marker_actions(&[0x10], Some(true), false).last(),
            Some(&RestoreAction::ShowNativeTaskbar { autohide: true })
        );
    }

    #[test]
    fn marker_without_bars_has_nothing_to_unregister() {
        assert_eq!(
            marker_actions(&[], Some(false), false),
            vec![
                RestoreAction::RebroadcastTaskbarCreated,
                RestoreAction::ShowNativeTaskbar { autohide: false },
            ]
        );
    }

    #[test]
    fn marker_of_a_taskbar_left_alone_shows_none() {
        assert_eq!(
            marker_actions(&[0x10], None, false),
            vec![
                RestoreAction::RemoveAppBars {
                    windows: vec![0x10]
                },
                RestoreAction::RebroadcastTaskbarCreated,
            ]
        );
    }
}
