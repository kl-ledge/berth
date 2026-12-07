//! What the session needs from the app bars beyond their placement: their raw handles
//! for the guard marker, their registration again after Explorer restarts, and their
//! closing at the exit. The app bars are the top bars, then the dock ([`crate::dock`]).
//!
//! Main thread only, like the registries it reads. Deciding when either happens is
//! [`crate::taskbar`]'s job.

use berth_core::layout::MonitorId;
use tauri::AppHandle;

use super::{close, BARS};
use crate::dock;
use crate::log;

/// Raw handles of the registered app bar windows: the bars in the registry's order, then
/// the dock.
pub fn handles() -> Vec<isize> {
    let bars = BARS.with_borrow(|bars| bars.windows.iter().map(|bar| bar.handle.0).collect());
    dock::marker_windows(bars, dock::handle())
}

/// Registers every bar and the dock again (`ABM_REMOVE` then `ABM_NEW`) and asks for
/// their rectangles again: a restarted Explorer has forgotten every app bar, and the
/// placements, being unchanged, would not trigger a new reservation.
pub fn reregister_all() {
    BARS.with_borrow_mut(|bars| {
        for bar in &mut bars.windows {
            match bar.appbar.reregister() {
                Ok(()) => bar.reserve(),
                Err(e) => log::line(&format!("bar {}: reregister: {e}", bar.label)),
            }
        }
    });
    dock::reregister();
}

/// Closes every bar and the dock, releasing the reserved space.
pub fn close_all(app: &AppHandle) {
    let monitors: Vec<MonitorId> = BARS.with_borrow(|bars| {
        bars.windows
            .iter()
            .map(|bar| bar.placement.monitor.clone())
            .collect()
    });
    for monitor in monitors {
        close(app, &monitor);
    }
    dock::close(app);
}
