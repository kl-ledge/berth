//! Dragging a tile: start on a press, snap to the grid on release.
//!
//! The window follows the cursor through `berth_shell::follow_cursor`; the
//! core decides the cell. A refused drop puts the window back through the
//! sync that every intent ends with.

use berth_core::core::Refusal;
use berth_core::layout::{InstanceId, MonitorId};
use berth_shell::WindowHandle;
use tauri::{AppHandle, Manager};

use crate::app::{intent, Shared};
use crate::log;
use crate::windows::Tiles;

/// Starts dragging a tile with the cursor; the drop snaps it to the grid.
///
/// # Errors
///
/// [`Refusal::Locked`] while the layout is locked (no drag starts), and
/// [`Refusal::UnknownInstance`] when the tile has no window.
pub fn grab(app: &AppHandle, id: InstanceId) -> Result<(), Refusal> {
    if app.state::<Shared>().lock().settings().locked {
        return Err(Refusal::Locked);
    }
    let handle = app
        .state::<Tiles>()
        .handle(id)
        .ok_or(Refusal::UnknownInstance)?;
    // Before the cursor takes the tile: a glide's next step would pull it back, and the
    // size pill would stay behind.
    crate::windows::later(app, "drag", move |app| {
        crate::windows::glide::stop(app, id);
        crate::pill::dismiss(app);
    });
    let app = app.clone();
    berth_shell::follow_cursor(handle, move |top_left| dropped(&app, id, handle, top_left));
    Ok(())
}

/// Ends a drag: the window's top-left corner landed at `top_left`, on the
/// monitor under the cursor, else on the one the tile was shown on.
fn dropped(app: &AppHandle, id: InstanceId, handle: WindowHandle, top_left: (i32, i32)) {
    let under = berth_shell::monitor_at(berth_shell::cursor_position()).map(MonitorId);
    let result = intent(app, |core| {
        let shown_on = || {
            core.placed()
                .into_iter()
                .find(|p| p.instance.id == id)
                .map(|p| p.shown_on)
        };
        let monitor = under.or_else(shown_on).ok_or(Refusal::UnknownInstance)?;
        core.drop_window_at(id, &monitor, top_left)
    });
    log::line(&format!("drop {} at {top_left:?}: {result:?}", id.0));
    berth_shell::set_layer(&[handle], app.state::<Shared>().desktop_in_front());
}
