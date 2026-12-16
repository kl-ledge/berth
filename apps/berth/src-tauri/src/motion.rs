//! The motion level windows animate at: the « Animations » setting and Windows'
//! « Animation effects » together.

use berth_core::motion::{motion_level, MotionLevel};
use tauri::{AppHandle, Manager};

#[allow(dead_code)] // the popups and window tweens of lots A to C read it
/// The level now, read at each call so a switch acts at once. Reads the core's lock, so
/// never call it holding that lock.
pub fn level(app: &AppHandle) -> MotionLevel {
    let choice = app.state::<crate::app::Shared>().lock().settings().motion;
    motion_level(choice, berth_shell::animations_enabled())
}
