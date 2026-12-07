//! Windows' own snapping (window arrangement) while Berth runs: Berth places dragged
//! windows itself, so it turns Windows' snapping off at start and gives it back at exit
//! (Ruling 13).
//!
//! The value is read before any change. Only an `on` read is acted on: the marker first
//! records that the guard must turn it back on ([`crate::taskbar::record_arranging`]),
//! then it is turned off for the session. Without that record nothing changes, so a crash
//! never leaves Windows without its snapping. It does not place windows ([`super::drag`]).

use std::sync::atomic::{AtomicBool, Ordering};

use berth_shell::RestoreAction;

use crate::{log, taskbar};

/// Set once Berth turned Windows' snapping off, until it gives it back.
static TAKEN: AtomicBool = AtomicBool::new(false);

/// Turns Windows' snapping off for the session when it is on, once the marker holds the
/// way back. Call once at start, after [`taskbar::start`]; `guarded` says whether the
/// guard runs, without which nothing changes, as for the native taskbar.
///
/// Returns whether Windows' snapping is off now, turned off here or already off; `false`
/// when it stays on or cannot be read, and Berth's drag must then keep out of its way.
pub fn take_over(guarded: bool) -> bool {
    match berth_shell::window_arranging() {
        Some(true) => {}
        Some(false) => {
            log::line("arranging: Windows' snapping is already off, left alone");
            return true;
        }
        None => {
            log::line("arranging: unreadable, Windows' snapping left as it is");
            return false;
        }
    }
    if !guarded || !taskbar::record_arranging() {
        log::line("arranging: no marker to give it back, Windows' snapping stays on");
        return false;
    }
    if berth_shell::set_window_arranging(false) {
        TAKEN.store(true, Ordering::SeqCst);
        log::line("arranging: Windows' snapping off while Berth runs");
        true
    } else {
        log::line("arranging: Windows refused, its snapping stays on");
        false
    }
}

/// Turns Windows' snapping back on if Berth turned it off. Returns the marker action it
/// carried out, for the exit to leave out; `None` when there was nothing to give back or
/// Windows refused, in which case the marker's action is applied again by the exit.
pub fn give_back() -> Option<RestoreAction> {
    if !TAKEN.swap(false, Ordering::SeqCst) {
        return None;
    }
    if berth_shell::set_window_arranging(true) {
        log::line("arranging: Windows' snapping given back");
        Some(RestoreAction::WindowArranging { on: true })
    } else {
        log::line("arranging: Windows refused to take its snapping back, the marker tries");
        None
    }
}
