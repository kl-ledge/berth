//! Whether a move of the window in front tells the core it was maximized or restored.
//!
//! Maximizing or restoring a window leaves the foreground where it is, so no foreground
//! event tells; the move-size hook does ([`moved`]). It remembers the window in front and
//! whether it was maximized, seeded at each foreground switch ([`front_changed`]) so a
//! window that changed state in the background is compared with its real state. It
//! decides nothing about the dock: [`crate::bar::observe_foreground`] tells the core.

use std::sync::Mutex;

use berth_shell::WindowHandle;
use tauri::AppHandle;

use crate::windows;

/// The window in front, shared by the listener thread (foreground switches) and the
/// move-size hook's thread (moves).
static FRONT: Mutex<FrontState> = Mutex::new(FrontState(None));

/// The last window known in front, as a raw handle, and whether it was maximized then.
#[derive(Debug, Default)]
pub(super) struct FrontState(Option<(isize, bool)>);

impl FrontState {
    /// `window` came to the front, `maximized` or not.
    pub(super) fn front_changed(&mut self, window: isize, maximized: bool) {
        self.0 = Some((window, maximized));
    }

    /// `window`, in front, moved and is `maximized` or not; returns whether the core is
    /// told ([`should_observe`]).
    pub(super) fn moved(&mut self, window: isize, maximized: bool) -> bool {
        let observe = should_observe(self.0, window, maximized);
        self.0 = Some((window, maximized));
        observe
    }
}

/// A window came to the front (the listener thread): remembers whether it is maximized.
pub(crate) fn front_changed(window: WindowHandle) {
    let maximized = berth_shell::is_maximized(window);
    lock().front_changed(window.0, maximized);
}

/// A window moved or changed size (the drag's hook, on its thread). When it is the window
/// in front and [`should_observe`] says so, the core hears where it is maximized now
/// ([`crate::bar::observe_foreground`]). A window that stays restored is not observed, so
/// a drag posts nothing for it.
pub(crate) fn moved(app: &AppHandle, window: WindowHandle) {
    if to_observe(window) {
        windows::later(app, "placement", crate::bar::observe_foreground);
    }
}

/// [`moved`] for one of Berth's windows, whose moves the hook skips: called from its window
/// event, on the main thread. Posted from another thread, as a post from the main thread
/// runs at once and would move the dock's windows inside that event.
pub(crate) fn own_moved(app: &AppHandle, window: WindowHandle) {
    if to_observe(window) {
        observe_after_event(app);
    }
}

/// One of Berth's windows was hidden, which no move tells: the core hears where the window
/// now in front is maximized, so that the dock comes back after a maximized settings window.
pub(crate) fn own_hidden(app: &AppHandle) {
    observe_after_event(app);
}

/// Posts [`crate::bar::observe_foreground`] from another thread, to run after the window
/// event being handled.
fn observe_after_event(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        windows::later(&app, "placement", crate::bar::observe_foreground);
    });
}

/// Whether `window`, which moved, is in front and changed as [`should_observe`] says;
/// remembers its state.
fn to_observe(window: WindowHandle) -> bool {
    if berth_shell::foreground_window() != Some(window) {
        return false;
    }
    let maximized = berth_shell::is_maximized(window);
    lock().moved(window.0, maximized)
}

/// Whether a move of `window`, in front and `maximized` or not, is told to the core,
/// given the `last` window known in front and whether it was maximized: when the window
/// is another one, or its maximized state changed. Keyed to the window, as a window may
/// come to the front already maximized and be restored at its first move.
pub(super) fn should_observe(last: Option<(isize, bool)>, window: isize, maximized: bool) -> bool {
    last != Some((window, maximized))
}

fn lock() -> std::sync::MutexGuard<'static, FrontState> {
    FRONT.lock().unwrap_or_else(|e| e.into_inner())
}
