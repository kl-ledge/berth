//! The `placement-drag` thread: while a session lives, it reads the cursor, the primary
//! button and Ctrl every [`TICK`] and posts the three together, as one [`Reading`], to the
//! main thread.
//!
//! It decides nothing and keeps nothing; [`super::moved`] does. Ctrl is polled here, not
//! hooked: the thread runs only during a move loop and never sees a keystroke go by.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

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
