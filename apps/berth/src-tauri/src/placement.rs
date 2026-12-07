//! Window placement: the one path that moves another application's window to a place,
//! and the keyboard shortcuts that lead to it.
//!
//! [`place`] is the single entry: the shortcuts, the active application's menu and the
//! drag ([`drag`], through [`place_on`], which names the pointer's screen and never
//! waits) all go through it. The geometry is `berth-core::placement`'s; the Win32 calls are
//! `berth-shell`'s. It keeps no state of its own besides the registered shortcuts,
//! the drag's session and the last window in front seen moving with whether it was
//! maximized ([`moved`], which tells the core when a window in front is maximized or
//! restored).
//!
//! Lock rule: a press runs on the hotkey thread and takes the core lock only to read the
//! margin and the dock strip; no Win32 call happens under it.

pub mod arranging;
mod drag;
mod keys;
mod preview;

use std::sync::Mutex;
use std::time::Duration;

use berth_core::layout::{MonitorId, MonitorInfo, Rect};
use berth_core::placement::{plan_move, PlaceKey, WindowState};
use berth_shell::{Chord, HotkeySet, WindowAction, WindowGeometry, WindowHandle};
use tauri::{AppHandle, Manager};

use crate::app::{self, Shared};
use crate::{log, windows};
use keys::{bindings, KeyAction};

/// How long a placement waits for a maximized window to be restored before placing it
/// with its maximized geometry.
const RESTORE_WAIT: Duration = Duration::from_millis(300);

/// Puts `window` in `key`'s place on the screen it mostly sits on.
///
/// Gives up on a window Berth may not place (see [`berth_shell::placeable`]) or that no
/// longer exists. A maximized window is restored first and its restored geometry read
/// again, which may block up to [`RESTORE_WAIT`]: call it off the main thread (the hotkey
/// thread, or a blocking task for the menu). It never sends the window a message, so a
/// frozen application costs that bound and no more.
pub fn place(app: &AppHandle, window: WindowHandle, key: PlaceKey) {
    place_in(app, window, key, None, true);
}

/// Puts `window` in `key`'s place on `screen`, or, without one, on the screen it mostly
/// sits on, as [`place`] does, but never waits: a maximized window is planned with its
/// maximized geometry. The drag calls it on the main thread and names the pointer's
/// screen: near an edge shared with another screen, most of the window may hang over the
/// neighbour.
pub fn place_on(app: &AppHandle, window: WindowHandle, key: PlaceKey, screen: Option<&MonitorId>) {
    place_in(app, window, key, screen, false);
}

/// [`place`] and [`place_on`]: `may_wait` says whether a maximized window may be restored
/// and waited for.
fn place_in(
    app: &AppHandle,
    window: WindowHandle,
    key: PlaceKey,
    screen: Option<&MonitorId>,
    may_wait: bool,
) {
    if !berth_shell::placeable(window) {
        return;
    }
    let Some(geometry) = berth_shell::window_geometry(window) else {
        return;
    };
    let restore = || {
        let restored = berth_shell::restore_and_wait(window, RESTORE_WAIT);
        if !restored {
            log::line(&format!(
                "placement: window {:#x} still maximized after {} ms, placed as maximized",
                window.0,
                RESTORE_WAIT.as_millis()
            ));
        }
        restored
    };
    let reread = || berth_shell::window_geometry(window);
    let Some(geometry) = planning_geometry(geometry, may_wait, restore, reread) else {
        return;
    };
    let shared = app.state::<Shared>();
    let (gap, dock) = {
        let core = shared.lock();
        (core.window_gap(), core.dock_strip())
    };
    let monitors: Vec<MonitorInfo> = berth_shell::monitors()
        .iter()
        .map(app::monitor_info)
        .filter(|m| screen.is_none_or(|id| m.id == *id))
        .collect();
    if let Some(planned) = plan_move(key, &window_state(&geometry), &monitors, dock, gap) {
        let Rect { x, y, w, h } = planned.outer;
        berth_shell::move_window(window, (x, y, w, h), planned.restore_first);
    }
}

/// Registers the placement shortcuts and keeps them as managed state, for the app's life,
/// then installs the drag's hook ([`drag::start`]). Records in the core the Ctrl Alt ones
/// that could not be registered (all eight when the set itself fails), then publishes; a
/// Win one only gets a line in the run log, as the settings page does not list them.
///
/// `snapping_off` is [`arranging::take_over`]'s answer. While Windows' snapping is still
/// on, the drag and the Win chords are left to Windows, as two snapping systems on one
/// drag would fight; the Ctrl Alt chords are registered in every case.
/// Blocks while the hotkey thread registers: call it at start, never from a press.
pub fn start(app: &AppHandle, snapping_off: bool) {
    if !snapping_off {
        log::line("placement: Windows' snapping is on, the drag and Win+arrows stay Windows'");
    }
    let bound = bindings(snapping_off);
    let chords = bound.iter().map(|&(chord, _)| chord).collect();
    let actions: Vec<KeyAction> = bound.iter().map(|&(_, action)| action).collect();
    let handle = app.clone();
    let on_press = move |index: usize| {
        if let Some(&action) = actions.get(index) {
            press(&handle, action);
        }
    };
    match HotkeySet::register(chords, on_press) {
        Ok((set, taken)) => {
            app.manage(set);
            let (places, wins) = split_taken(&bound, &taken);
            for chord in wins {
                log::line(&format!(
                    "placement: {} could not be registered",
                    keys::win_label(chord)
                ));
            }
            app.state::<Shared>().lock().set_place_keys_taken(places);
            app::sync_and_publish_later(app);
        }
        Err(e) => {
            log::line(&format!("placement: shortcuts: {e}"));
            // None registered: the Fenêtres page says so for all eight.
            app.state::<Shared>()
                .lock()
                .set_place_keys_taken(PlaceKey::ALL.to_vec());
            app::sync_and_publish_later(app);
        }
    }
    if snapping_off {
        drag::start(app);
    }
}

/// A window moved or changed size (the drag's hook, on its thread). When it is the window
/// in front and [`should_observe`] says so, the core hears where it is maximized now
/// ([`crate::bar::observe_foreground`]): maximizing or restoring a window leaves the
/// foreground where it is, so no foreground event tells. A window that stays restored is
/// not observed, so a drag posts nothing for it.
pub(crate) fn moved(app: &AppHandle, window: WindowHandle) {
    // The last window in front seen moving, and whether it was maximized then.
    static LAST: Mutex<Option<(isize, bool)>> = Mutex::new(None);
    if berth_shell::foreground_window() != Some(window) {
        return;
    }
    let maximized = berth_shell::is_maximized(window);
    let observe = {
        let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
        let observe = should_observe(*last, window.0, maximized);
        *last = Some((window.0, maximized));
        observe
    };
    if observe {
        windows::later(app, "placement", crate::bar::observe_foreground);
    }
}

/// Whether a move of `window`, in front and `maximized` or not, is told to the core,
/// given the `last` window in front seen moving and whether it was maximized: when the
/// window is another one, or its maximized state changed. Keyed to the window, as a
/// window may come to the front already maximized and be restored at its first move.
fn should_observe(last: Option<(isize, bool)>, window: isize, maximized: bool) -> bool {
    last != Some((window, maximized))
}

/// The geometry to plan a placement with, from the window's `geometry` read before.
///
/// A maximized window's invisible borders are not its restored ones, so when `may_wait`
/// it is restored first (`restore`, which says whether it is restored now) and its
/// geometry read again (`reread`, `None` when the window is gone, which places nothing).
/// A window still maximized, or one that may not be waited for, is planned with its
/// maximized geometry, and the move restores it first.
fn planning_geometry(
    geometry: WindowGeometry,
    may_wait: bool,
    restore: impl FnOnce() -> bool,
    reread: impl FnOnce() -> Option<WindowGeometry>,
) -> Option<WindowGeometry> {
    if !geometry.maximized || !may_wait || !restore() {
        return Some(geometry);
    }
    reread()
}

/// Ends any drag session and closes its preview, at the exit. Main thread only.
pub fn stop_drag() {
    drag::stop();
}

/// Carries out a press on the window in front.
fn press(app: &AppHandle, action: KeyAction) {
    let Some(window) = berth_shell::foreground_window() else {
        return;
    };
    match action {
        KeyAction::Place(key) => place(app, window, key),
        KeyAction::Maximize | KeyAction::RestoreOrMinimize => {
            if !berth_shell::placeable(window) {
                return;
            }
            if let Some(request) = window_request(action, berth_shell::is_maximized(window)) {
                berth_shell::act(window, request);
            }
        }
    }
}

/// The request Win+↑ or Win+↓ makes of a window that is `maximized` or not: Win+↑
/// maximizes and leaves a maximized window alone; Win+↓ restores a maximized window, else
/// minimizes it. `None` for a place, which is no window request.
fn window_request(action: KeyAction, maximized: bool) -> Option<WindowAction> {
    match (action, maximized) {
        (KeyAction::Maximize, false) | (KeyAction::RestoreOrMinimize, true) => {
            Some(WindowAction::ToggleMaximize)
        }
        (KeyAction::RestoreOrMinimize, false) => Some(WindowAction::Minimize),
        (KeyAction::Maximize, true) | (KeyAction::Place(_), _) => None,
    }
}

/// Splits the `taken` indices into `bound`: the places of the Ctrl Alt shortcuts, for the
/// core, and the Win chords, for the run log.
fn split_taken(bound: &[(Chord, KeyAction)], taken: &[usize]) -> (Vec<PlaceKey>, Vec<Chord>) {
    let mut places = Vec::new();
    let mut wins = Vec::new();
    for &(chord, action) in taken.iter().filter_map(|&i| bound.get(i)) {
        match action {
            KeyAction::Place(key) if !chord.win => places.push(key),
            _ => wins.push(chord),
        }
    }
    (places, wins)
}

/// The core's view of a window's geometry.
fn window_state(geometry: &WindowGeometry) -> WindowState {
    let rect = |(x, y, w, h): (i32, i32, i32, i32)| Rect { x, y, w, h };
    WindowState {
        window: rect(geometry.window),
        frame: rect(geometry.frame),
        resizable: geometry.resizable,
        maximized: geometry.maximized,
    }
}

#[cfg(test)]
mod tests;
