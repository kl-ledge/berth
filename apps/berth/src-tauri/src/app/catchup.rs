//! Where the tiles go while Berth's bar strips are being reserved: at the start, and
//! after Explorer restarts.
//!
//! Berth reads the monitors it starts from before its bars reserve their strips, and a
//! restarted Explorer forgets every strip until [`crate::bar::reregister_all`] reserves
//! them again. The dock reserves none: it is no app bar since ADR 0011, which replaces the
//! « App bar of the bottom edge » part of ADR 0007, and the tile grids stop above its
//! strip by themselves. The tiles are placed only once every work area leaves the bar
//! strips out ([`strips_clear`]): the grid hangs from the top of the work area, so a
//! reading without the bar strip leaves the tiles a bar's height too high. The
//! reservations may not be followed by a display event, so the work area is read right
//! after them and once more 500 ms later; that late reading does not move the tiles when
//! they were already placed from a clear one, and when it still covers a strip it is
//! placed only if the tiles stand on no clear reading (at the start), since it cannot be
//! worse.
//!
//! The 500 ms sits after the display listener's 300 ms coalescing of work-area
//! changes (`berth_shell` events).

use std::time::Duration;

use berth_core::dock::{strips_clear, Reading};
use berth_core::layout::MonitorInfo;
use tauri::{AppHandle, Manager};

use super::{current_monitors, sync_and_publish_later, Shared};

/// How long to wait for the work area when no display event follows the reservations.
const RETRY_AFTER: Duration = Duration::from_millis(500);

/// The strips are being reserved (again). Holds the tiles until a reading clears them,
/// and takes one more reading [`RETRY_AFTER`] from now.
pub(crate) fn strips_reserving(app: &AppHandle) {
    app.state::<Shared>().strip_catch_up().reserving();
    retry_later(app);
}

/// The one late reading of a reservation, when the strips were still waited for.
fn retry_later(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(RETRY_AFTER).await;
        let monitors = current_monitors();
        let clear = clear(&app, &monitors);
        let reading = app.state::<Shared>().strip_catch_up().retry(clear);
        if reading == Reading::Place {
            place(&app, monitors);
        }
    });
}

/// Places the tiles from the monitors Windows reports now, unless the strips are
/// still being reserved.
pub(crate) fn settle_monitors(app: &AppHandle) {
    let monitors = current_monitors();
    let clear = clear(app, &monitors);
    let reading = app.state::<Shared>().strip_catch_up().reading(clear);
    if reading == Reading::Place {
        place(app, monitors);
    }
}

/// Whether every work area in `monitors` already leaves out the bar strips Berth reserves.
fn clear(app: &AppHandle, monitors: &[MonitorInfo]) -> bool {
    let shared = app.state::<Shared>();
    let bar_pct = shared.lock().settings().bar_pct;
    strips_clear(monitors, bar_pct)
}

/// Stores `monitors` and syncs the windows from them.
fn place(app: &AppHandle, monitors: Vec<MonitorInfo>) {
    app.state::<Shared>().lock().set_monitors(monitors);
    sync_and_publish_later(app);
}
