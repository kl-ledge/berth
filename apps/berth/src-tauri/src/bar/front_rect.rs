//! The frame of the window in front, told to the core for « Fenêtre qui le touche »
//! (`Core::set_front_rect`): the dock steps aside while that frame crosses its plate.
//!
//! The window in front is the last window of another program that had the foreground:
//! Berth's own windows (tiles, bar, dock, menus, panels, preview, search, settings) never
//! count, and while one of them is in front the window before it still sits where it was.
//! A window gone, hidden or minimized, the desktop and the shell's own windows give no
//! frame (`berth_shell::front_frame`).
//!
//! [`wake`] asks for a reading from any thread without waiting: the move-size hook's
//! thread at each move or resize of the window in front (`crate::placement::moved`), the
//! listener's at each foreground switch (`crate::app::events`), minimizing or restoring
//! included. A `front-rect` thread of its own reads the frame, off the hooks' threads and
//! never under the core lock, then tells the core, and syncs and publishes only when
//! that shows or hides a dock. It reads at most once per frame ([`FRAME`]): the wakes that
//! come meanwhile fold into one, read once the frame is over, so a drag does not flood the
//! core and its last position is always read.

use std::sync::mpsc::{self, Receiver, SyncSender};
use std::sync::OnceLock;
use std::thread;
use std::time::Duration;

use berth_core::layout::Rect;
use berth_shell::WindowHandle;
use tauri::{AppHandle, Manager};

use crate::app::{self, Shared};
use crate::log;

/// The shortest time between two readings: one frame at 60 Hz.
const FRAME: Duration = Duration::from_millis(16);

/// Wakes the `front-rect` thread; set once by [`start`].
static WAKE: OnceLock<SyncSender<()>> = OnceLock::new();

/// Asks the `front-rect` thread to read the window in front again. Never waits: a reading
/// already asked for covers this one. Nothing happens before [`start`].
pub(crate) fn wake() {
    if let Some(wake) = WAKE.get() {
        // Full: a reading is already pending, and will see this change too.
        let _ = wake.try_send(());
    }
}

/// Starts the `front-rect` thread for the life of the process and asks for a first
/// reading. A second call does nothing.
pub(crate) fn start(app: &AppHandle) {
    // One slot: the wakes that come while it is full fold into the reading pending.
    let (wake_tx, wake_rx) = mpsc::sync_channel(1);
    if WAKE.set(wake_tx).is_err() {
        return;
    }
    let app = app.clone();
    let spawned = thread::Builder::new()
        .name("front-rect".into())
        .spawn(move || watch(&app, &wake_rx));
    match spawned {
        Ok(_) => wake(),
        Err(e) => log::line(&format!("front rect: {e}")),
    }
}

/// Body of the `front-rect` thread: one reading per wake, at most one per [`FRAME`].
fn watch(app: &AppHandle, wakes: &Receiver<()>) {
    let mut last = None;
    while wakes.recv().is_ok() {
        report(app, &mut last);
        thread::sleep(FRAME);
    }
}

/// Reads the frame of the window in front (`last` is the one counted at the previous
/// reading) and tells the core; syncs and publishes when a dock shows or hides.
fn report(app: &AppHandle, last: &mut Option<isize>) {
    let foreground = berth_shell::foreground_window()
        .map(|window| (window.0, berth_shell::is_own_window(window)));
    *last = counted(foreground, *last);
    let rect = last
        .and_then(|window| berth_shell::front_frame(WindowHandle(window)))
        .map(|(x, y, w, h)| Rect { x, y, w, h });
    let shared = app.state::<Shared>();
    let changed = {
        let mut core = shared.lock();
        let before = core.dock_layouts();
        core.set_front_rect(rect);
        core.dock_layouts() != before
    };
    if changed {
        app::sync_and_publish_later(app);
    }
}

/// The window whose frame counts, as a raw handle: the window in front
/// (`foreground`, with whether it is one of Berth's) when it is another program's,
/// otherwise the one that counted before (`last`), which a Berth window in front, or no
/// window at all for a moment, leaves where it was.
pub(super) fn counted(foreground: Option<(isize, bool)>, last: Option<isize>) -> Option<isize> {
    match foreground {
        Some((window, false)) => Some(window),
        _ => last,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn berth_windows_in_front_leave_the_last_window_counted() {
        assert_eq!(counted(Some((7, false)), None), Some(7));
        assert_eq!(counted(Some((8, false)), Some(7)), Some(8));
        // The dock's menu or the settings in front: the window before still counts.
        assert_eq!(counted(Some((99, true)), Some(8)), Some(8));
        assert_eq!(counted(Some((99, true)), None), None);
        // No window in front, for a moment.
        assert_eq!(counted(None, Some(8)), Some(8));
    }
}
