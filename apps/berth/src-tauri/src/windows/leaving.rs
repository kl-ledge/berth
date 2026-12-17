//! A removed tile's exit: it leaves the tile map at once (no restack or drag reaches it),
//! its view plays its exit ([`TILE_LEAVING_EVENT`]), and its window is destroyed once the
//! exit's deadline has passed, or at once when motion is off.

use std::thread;
use std::time::Duration;

use berth_core::layout::InstanceId;
use berth_core::motion::{MotionLevel, OUT_DEADLINE_MS};
use tauri::{AppHandle, Emitter, Manager};

use super::{birth, glide, tile_label};

/// Event a removed tile's view gets: it plays its exit.
pub(crate) const TILE_LEAVING_EVENT: &str = "berth://tile-leaving";

/// How long a removed tile stays on screen for its exit: lot A's exit deadline, 160 ms,
/// under full and reduced motion; none without motion.
pub fn leave_delay(level: MotionLevel) -> Option<Duration> {
    match level {
        MotionLevel::Full | MotionLevel::Reduced => {
            Some(Duration::from_millis(OUT_DEADLINE_MS.into()))
        }
        MotionLevel::None => None,
    }
}

/// Takes tile `id`'s window away: stops its glide, its birth's wait and its size pill,
/// then destroys the window after its exit ([`leave_delay`]), or at once without motion.
/// The caller has already removed it from the tile map. Main thread only.
pub fn leave(app: &AppHandle, id: InstanceId, level: MotionLevel) {
    glide::stop(app, id);
    birth::forget(id);
    crate::pill::forget_tile(app, id);
    let label = tile_label(id);
    let Some(window) = app.get_webview_window(&label) else {
        return;
    };
    let Some(delay) = leave_delay(level) else {
        let _ = window.destroy();
        return;
    };
    if let Err(e) = app.emit_to(label.as_str(), TILE_LEAVING_EVENT, ()) {
        crate::log::line(&format!("tile {}: {e}", id.0));
    }
    let (posted, leaving) = (app.clone(), window.clone());
    let timer = thread::Builder::new()
        .name("berth-leaving".into())
        .spawn(move || {
            thread::sleep(delay);
            super::later(&posted, "tile leaving", move |_| {
                let _ = leaving.destroy();
            });
        });
    if let Err(e) = timer {
        crate::log::line(&format!("tile leaving: {e}"));
        let _ = window.destroy();
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn a_removed_tile_fades_for_160_ms_unless_motion_is_off() {
        let fade = Some(Duration::from_millis(160));
        assert_eq!(leave_delay(MotionLevel::Full), fade);
        assert_eq!(leave_delay(MotionLevel::Reduced), fade);
        assert_eq!(leave_delay(MotionLevel::None), None);
    }
}
