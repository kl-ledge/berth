//! Windows' own snapping at the screen edges while Berth runs: Berth places dragged windows
//! itself, so it turns the edges off at start and gives them back at exit (Ruling 13).
//!
//! Windows' window arrangement, the switch above them, stays on: without it, dragging a
//! maximized window by its title bar no longer restores it, and the window cannot be moved.
//!
//! The values are read before any change: the marker first records them for the guard
//! ([`crate::taskbar::record_edges`]), then they are turned off for the session. Without
//! that record nothing changes, so a crash never leaves Windows without its snapping. It
//! does not place windows ([`super::drag`]).

use std::sync::{Mutex, PoisonError};

use berth_shell::{EdgeSnapping, RestoreAction};

use crate::{log, taskbar};

/// Windows' values from before Berth turned the edges off, until it gives them back.
static TAKEN: Mutex<Option<EdgeSnapping>> = Mutex::new(None);

/// Turns Windows' snapping at the edges off for the session when it is on, once the marker
/// holds the way back. Call once at start, after [`taskbar::start`]; `guarded` says whether
/// the guard runs, without which nothing changes, as for the native taskbar.
///
/// Returns whether Windows snaps nothing at the edges now, turned off here or already off;
/// `false` when it still does or cannot be read, and Berth's drag must then keep out of its
/// way.
pub fn take_over(guarded: bool) -> bool {
    let were = match (
        berth_shell::window_arranging(),
        berth_shell::edge_snapping(),
    ) {
        (Some(false), _) | (_, Some(EdgeSnapping::OFF)) => {
            log::line("arranging: Windows' snapping is already off, left alone");
            return true;
        }
        (Some(true), Some(were)) => were,
        (None, _) | (_, None) => {
            log::line("arranging: unreadable, Windows' snapping left as it is");
            return false;
        }
    };
    if !guarded || !taskbar::record_edges(were) {
        log::line("arranging: no marker to give it back, Windows' snapping stays on");
        return false;
    }
    if berth_shell::set_edge_snapping(EdgeSnapping::OFF) {
        *TAKEN.lock().unwrap_or_else(PoisonError::into_inner) = Some(were);
        log::line("arranging: Windows' snapping at the edges off while Berth runs");
        true
    } else {
        // One of the two may have been written.
        berth_shell::set_edge_snapping(were);
        log::line("arranging: Windows refused, its snapping stays on");
        false
    }
}

/// Puts Windows' snapping at the edges back if Berth turned it off. Returns the marker
/// action it carried out, for the exit to leave out; `None` when there was nothing to give
/// back or Windows refused, in which case the marker's action is applied again by the exit.
pub fn give_back() -> Option<RestoreAction> {
    let were = TAKEN
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take()?;
    if berth_shell::set_edge_snapping(were) {
        log::line("arranging: Windows' snapping given back");
        Some(RestoreAction::EdgeSnapping(were))
    } else {
        log::line("arranging: Windows refused to take its snapping back, the marker tries");
        None
    }
}
