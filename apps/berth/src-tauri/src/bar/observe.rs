//! What the window in front covers or fills, told to the core.
//!
//! The bars' app bars hear that a fullscreen window opened or closed, and the move-size
//! hook sees the window in front maximized or restored (`crate::placement::moved`); both
//! lead to [`observe_foreground`]. [`maximized_in_front`] is also read by every other
//! observation, since `Observation::maximized_on` always describes the window in front,
//! whatever window is observed. Deciding what the bars and the dock do about it is the
//! core's job.

use berth_core::bar::{Observation, WindowId};
use berth_core::layout::{MonitorId, MonitorInfo, Rect};
use berth_core::placement::screen_of;
use tauri::{AppHandle, Manager};

use crate::app::{self, Shared};

/// Records what the foreground window covers and where it is maximized, then syncs and
/// publishes when that shows or hides a bar or the dock. The fullscreen notice does not
/// say which window or which screen; the foreground window is the one that just went
/// fullscreen or left it.
pub(crate) fn observe_foreground(app: &AppHandle) {
    let Some(window) = berth_shell::foreground_window() else {
        return;
    };
    let observation = Observation {
        window: WindowId(window.0),
        covers: berth_shell::fullscreen_monitor(window).map(MonitorId),
        maximized_on: maximized_in_front(),
    };
    let shared = app.state::<Shared>();
    let changed = {
        let mut core = shared.lock();
        let before = (core.bar_layout(), core.dock_layouts());
        core.observe_window(observation);
        (core.bar_layout(), core.dock_layouts()) != before
    };
    if changed {
        app::sync_and_publish_later(app);
    }
}

/// The monitor the window in front is maximized on: the one holding most of its visible
/// frame. `None` when no window has the foreground, when it is one of Berth's other than the
/// settings window, or when it is not maximized.
pub(crate) fn maximized_in_front() -> Option<MonitorId> {
    let window = berth_shell::foreground_window()?;
    let ours =
        berth_shell::is_own_window(window) && crate::windows::settings_handle() != Some(window);
    if ours || !berth_shell::is_maximized(window) {
        return None;
    }
    let (x, y, w, h) = berth_shell::window_geometry(window)?.frame;
    let monitors: Vec<MonitorInfo> = berth_shell::monitors()
        .iter()
        .map(app::monitor_info)
        .collect();
    let at = screen_of(Rect { x, y, w, h }, &monitors)?;
    monitors.get(at).map(|m| m.id.clone())
}
