//! The `placement-drag` thread: while a session lives, it reads the cursor, the primary
//! button and Ctrl every [`TICK`] and posts the three together, as one [`Reading`], to the
//! main thread.
//!
//! It decides nothing and keeps nothing; [`super::moved`] does. Ctrl is polled here, not
//! hooked: the thread runs only during a move loop and never sees a keystroke go by.
//! [`zones_screen`] says on which screen the drop zones are drawn.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use berth_core::layout::MonitorInfo;
use berth_core::placement::screen_at;
use tauri::AppHandle;

use crate::windows;

/// How often the cursor is read during a drag: about one frame at 60 Hz.
const TICK: Duration = Duration::from_millis(16);

/// What one tick read.
#[derive(Debug, Clone, Copy)]
pub(super) struct Reading {
    /// The cursor, in physical pixels.
    pub cursor: (i32, i32),
    /// Whether the primary button is held.
    pub held: bool,
    /// Whether Ctrl is held, AltGr not counted.
    pub ctrl: bool,
}

/// Reads the cursor, the primary button and Ctrl every [`TICK`] while `alive` holds, and
/// posts each reading to session `id`.
pub(super) fn follow_cursor(
    app: &AppHandle,
    id: u64,
    alive: Arc<AtomicBool>,
) -> std::io::Result<()> {
    let app = app.clone();
    thread::Builder::new()
        .name("placement-drag".into())
        .spawn(move || {
            while alive.load(Ordering::Relaxed) {
                thread::sleep(TICK);
                let reading = Reading {
                    cursor: berth_shell::cursor_position(),
                    held: berth_shell::primary_button_down(),
                    ctrl: berth_shell::ctrl_held(),
                };
                windows::later(&app, "placement drag", move |app| {
                    super::moved(app, id, reading);
                });
            }
        })
        .map(|_| ())
}

/// The screen under `cursor` whose drop zones are drawn: only while Ctrl is held and the
/// loop is a move. A resize loop never shows zones (ADR 0011, Ruling 21).
pub(super) fn zones_screen(
    cursor: (i32, i32),
    monitors: &[MonitorInfo],
    ctrl: bool,
    resized: bool,
) -> Option<usize> {
    screen_at(cursor, monitors).filter(|_| ctrl && !resized)
}
