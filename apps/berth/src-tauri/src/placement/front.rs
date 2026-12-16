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
/// in front, its frame is read again ([`crate::bar::front_rect::wake`]), and when
/// [`should_observe`] says so, the core hears where it is maximized now
/// ([`crate::bar::observe_foreground`]). A window that stays restored is not observed, so
/// a drag posts nothing for it.
pub(crate) fn moved(app: &AppHandle, window: WindowHandle) {
    if berth_shell::foreground_window() != Some(window) {
        return;
    }
    // Where it stands now, for « Fenêtre qui le touche »: read on the `front-rect` thread.
    crate::bar::front_rect::wake();
    let maximized = berth_shell::is_maximized(window);
    if lock().moved(window.0, maximized) {
        windows::later(app, "placement", crate::bar::observe_foreground);
    }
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
