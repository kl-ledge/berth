//! Where the tiles go after Explorer restarts.
//!
//! [`crate::bar::reregister_all`] reserves the dock's strip again. The tiles are
//! placed only once the primary work area ends at that strip. Placing them from
//! the reading taken while Explorer has forgotten the strip leaves them in it:
//! the reservation may not be followed by another display event. One reading
//! 500 ms later covers a work area that returns without one, and does not move
//! the tiles when they were already placed from a clear reading.
//!
//! The 500 ms sits after the display listener's 300 ms coalescing of work-area
//! changes (`berth_shell` events).

use std::time::Duration;

use berth_core::dock::{dock_reserve, work_area_clears_strip, Reading};
use berth_core::layout::{primary_of, MonitorInfo};
use tauri::{AppHandle, Manager};

use super::{current_monitors, sync_and_publish_later, Shared};

/// How long to wait for the work area when no display event follows the reservation.
const RETRY_AFTER: Duration = Duration::from_millis(500);

/// The strip was just lost. A later reading places the tiles once it is back.
pub(crate) fn explorer_restarted(app: &AppHandle) {
    app.state::<Shared>().strip_catch_up().lost();
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(RETRY_AFTER).await;
        let monitors = current_monitors();
        let clear = strip_is_clear(&app, &monitors);
        let reading = app.state::<Shared>().strip_catch_up().retry(clear);
        if reading == Reading::Place {
            place(&app, monitors);
        }
    });
}

/// Places the tiles from the monitors Windows reports now, unless the strip is
/// still missing after a restart.
pub(crate) fn settle_monitors(app: &AppHandle) {
    let monitors = current_monitors();
    let clear = strip_is_clear(app, &monitors);
    let reading = app.state::<Shared>().strip_catch_up().reading(clear);
    if reading == Reading::Place {
        place(app, monitors);
    }
}

/// Whether the primary monitor's work area already ends at the dock strip.
fn strip_is_clear(app: &AppHandle, monitors: &[MonitorInfo]) -> bool {
    let pct = app.state::<Shared>().lock().settings().dock_pct;
    primary_of(monitors)
        .is_some_and(|monitor| work_area_clears_strip(monitor.work, dock_reserve(monitor, pct)))
}

/// Stores `monitors` and syncs the windows from them.
fn place(app: &AppHandle, monitors: Vec<MonitorInfo>) {
    app.state::<Shared>().lock().set_monitors(monitors);
    sync_and_publish_later(app);
}
