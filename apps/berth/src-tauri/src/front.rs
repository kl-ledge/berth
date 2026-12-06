//! Keeps a pressed tile on the desktop layer: when a tile takes the foreground, it goes
//! back down and the window that had the foreground gets it back (see
//! [`Foreground::own`]).
//!
//! Records every foreground change on the main thread, in the order they happened; the
//! settings and tile windows' handles are read there without waiting on another thread.

mod foreground;

use std::sync::{Mutex, MutexGuard, PoisonError};

use berth_shell::WindowHandle;
use tauri::{AppHandle, Manager};

use crate::app::Shared;
use crate::log;
use crate::windows::{self, Tiles, SETTINGS_LABEL};
use foreground::{Answer, Foreground, Moment, OwnWindow};

/// The [`Foreground`] record. Only the main thread uses it; the mutex makes it managed
/// state.
#[derive(Default)]
pub struct FrontState(Mutex<Foreground>);

impl FrontState {
    fn record(&self) -> MutexGuard<'_, Foreground> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Posts to the main thread: a window of another program came to the foreground.
pub fn foreign_later(app: &AppHandle, window: WindowHandle) {
    later(app, move |app| {
        app.state::<FrontState>().record().foreign(window)
    });
}

/// Posts to the main thread: `window`, one of Berth's, came to the foreground, with the
/// secondary mouse button held (`secondary_down`) or not when it did. Read on the
/// listener thread, at the event, so that a short right-click still counts.
pub fn own_later(app: &AppHandle, window: WindowHandle, secondary_down: bool) {
    later(app, move |app| own(app, window, secondary_down));
}

fn own(app: &AppHandle, window: WindowHandle, secondary_down: bool) {
    let kind = if app.state::<Tiles>().all().contains(&window) {
        OwnWindow::Tile(window)
    } else if settings_handle(app) == Some(window) {
        OwnWindow::Settings(window)
    } else {
        OwnWindow::Other
    };
    let moment = Moment {
        desktop_in_front: app.state::<Shared>().desktop_in_front(),
        secondary_down,
        in_front: berth_shell::foreground_window(),
    };
    let answer = app.state::<FrontState>().record().own(kind, moment);
    if let Answer::ReturnTile { tile, give_back } = answer {
        berth_shell::set_layer(&[tile], false);
        // The tile still holds the foreground, so this process may pass it on.
        if let Some(previous) = give_back {
            berth_shell::give_foreground(previous);
        }
    }
}

fn settings_handle(app: &AppHandle) -> Option<WindowHandle> {
    let window = app.get_webview_window(SETTINGS_LABEL)?;
    windows::native_handle(&window).ok()
}

fn later(app: &AppHandle, f: impl FnOnce(&AppHandle) + Send + 'static) {
    let handle = app.clone();
    if let Err(e) = app.run_on_main_thread(move || f(&handle)) {
        log::line(&format!("front: {e}"));
    }
}
