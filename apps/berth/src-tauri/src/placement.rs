//! Window placement: the one path that moves an application's window, or Berth's
//! settings window, to a place, and the keyboard shortcuts that lead to it.
//!
//! Every placement goes through one path, `place_in`: the shortcuts and the active
//! application's menu through [`place`], which may wait for a maximized window to be
//! restored, the drag ([`drag`]) through [`place_on`], which names the pointer's screen
//! and never waits. The geometry is `berth-core::placement`'s; the Win32 calls are
//! `berth-shell`'s. Under full motion a move glides ([`glide`]): the only path that moves a
//! window over time; every other move puts the window on its place at once. It keeps no
//! state of its own besides the keyboard hook ([`win_hook`],
//! which carries the Ctrl left-Alt chords ([`chords`]) and, with snapping off, the
//! Win+arrows), the drag's session and zones, the window in front ([`front`], which tells
//! the core when a window in front is maximized or restored), and the windows gliding.
//!
//! Lock rule: a press runs on the `placement-keys` thread (chords and Win+arrows alike)
//! and takes the core lock only to read the margin and the dock strips; no Win32 call
//! happens under it. The motion level is read before it, as reading it takes that lock.

pub mod arranging;
mod chords;
mod decide;
mod drag;
mod front;
mod ghost;
mod glide;
mod keys;
pub mod preview;
mod win_arrows;
mod win_hook;
mod zones;

use std::time::Duration;

use berth_core::layout::{MonitorId, MonitorInfo, Rect};
use berth_core::motion::MotionLevel;
use berth_core::placement::{glides, plan_move, screen_of, step, Direction, PlaceKey, WindowState};
use berth_shell::{WindowGeometry, WindowHandle};
use tauri::{AppHandle, Manager};

use crate::app::{self, Shared};
use crate::{log, motion, windows};
pub(crate) use front::{front_changed, moved, own_hidden, own_moved};

/// How long a placement waits for a maximized window to be restored before placing it
/// with its maximized geometry.
const RESTORE_WAIT: Duration = Duration::from_millis(300);

/// Puts `window` in `key`'s place on the screen it mostly sits on.
///
/// Gives up on a window Berth may not place (see [`windows::placeable`]) or that no
/// longer exists. A maximized window is restored first and its restored geometry read
/// again, which may block up to [`RESTORE_WAIT`]: call it off the main thread (the keys
/// thread, or a blocking task for the menu). It never sends the
/// window a message, so a frozen application costs that bound and no more.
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
    if !windows::placeable(window) {
        return;
    }
    let Some(read) = berth_shell::window_geometry(window) else {
        return;
    };
    // A gliding window is planned from its glide's place, not from where it stands.
    let gliding = glide::target(window);
    let before = aimed(read, gliding);
    let restore = || {
        let restored = berth_shell::restore_and_wait(window, RESTORE_WAIT);
        if !restored {
            log::line(&format!(
                "placement: window {:#x} not restored within {} ms, placed as maximized",
                window.0,
                RESTORE_WAIT.as_millis()
            ));
        }
        restored
    };
    let reread = || berth_shell::window_geometry(window);
    let Some(geometry) = planning_geometry(before, may_wait, restore, reread) else {
        return;
    };
    // The level takes the core's lock: read it before taking that lock here.
    let level = motion::level(app);
    let shared = app.state::<Shared>();
    let (gap, docks) = {
        let core = shared.lock();
        (core.window_gap(), core.dock_strips())
    };
    let all = berth_shell::monitors()
        .iter()
        .map(app::monitor_info)
        .collect();
    let monitors = target_screens(all, screen, &before);
    let Some(planned) = plan_move(key, &window_state(&geometry), &monitors, &docks, gap) else {
        return;
    };
    let from = window_state(&geometry).window;
    let to = planned.outer;
    match how(level, planned.restore_first, from, to, gliding.is_some()) {
        Go::Stay => {}
        Go::Glide => glide::start(app, window, from, to),
        Go::Jump if gliding.is_some() => glide::jump(app, window, to, planned.restore_first),
        Go::Jump => {
            let Rect { x, y, w, h } = to;
            berth_shell::move_window(window, (x, y, w, h), planned.restore_first);
        }
    }
}

/// How a placement moves a window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Go {
    /// Not at all: the window already glides to that place.
    Stay,
    /// It glides there ([`glide::start`]).
    Glide,
    /// At once.
    Jump,
}

/// How a window planned `from` (its glide's place when `gliding`) goes `to` under `level`.
/// A gliding window sent to the place it glides to is left to its glide; otherwise
/// [`glides`] decides.
fn how(level: MotionLevel, restore_first: bool, from: Rect, to: Rect, gliding: bool) -> Go {
    if gliding && from == to && !restore_first {
        Go::Stay
    } else if glides(level, restore_first, from, to) {
        Go::Glide
    } else {
        Go::Jump
    }
}

/// The geometry to plan with: `geometry` as read, or, for a window gliding to `to`, the
/// window as if it stood there already, its invisible borders as they are now. A Win+arrow
/// or a placement made mid-glide then decides from the place the window is going to, not
/// from the half-way rectangle it passes through.
fn aimed(geometry: WindowGeometry, to: Option<Rect>) -> WindowGeometry {
    let Some(to) = to else {
        return geometry;
    };
    let (wx, wy, ww, wh) = geometry.window;
    let (fx, fy, fw, fh) = geometry.frame;
    let (left, top) = (fx - wx, fy - wy);
    let (right, bottom) = ((wx + ww) - (fx + fw), (wy + wh) - (fy + fh));
    WindowGeometry {
        window: (to.x, to.y, to.w, to.h),
        frame: (
            to.x + left,
            to.y + top,
            to.w - left - right,
            to.h - top - bottom,
        ),
        ..geometry
    }
}

/// Installs the drag's hook ([`drag::start`], only with Windows' snapping off) and the
/// keyboard hook ([`win_hook::start`]), which carries the Ctrl left-Alt chords always and
/// the Win+arrows with snapping off.
///
/// `snapping_off` is [`arranging::take_over`]'s answer. While Windows' snapping is still
/// on, the drag and the Win+arrows are left to Windows, as two snapping systems on one
/// drag would fight; the chords are taken in every case, by the hook, so that AltGr
/// typing (Ctrl plus right Alt) always reaches the application (issue #67).
pub fn start(app: &AppHandle, snapping_off: bool) {
    if !snapping_off {
        log::line("placement: Windows' snapping is on, the drag and Win+arrows stay Windows'");
    }
    if snapping_off {
        drag::start(app);
    }
    win_hook::start(app, snapping_off);
}

/// The screens a placement may use: the one `screen` names, else, for a window that was
/// maximized `before` the placement restored it, the screen it was maximized on (its
/// restored rectangle may lie mostly on another one, and a placement keeps a window on
/// its screen), else every screen, for [`plan_move`] to pick the one holding most of it.
fn target_screens(
    monitors: Vec<MonitorInfo>,
    screen: Option<&MonitorId>,
    before: &WindowGeometry,
) -> Vec<MonitorInfo> {
    let kept = match screen {
        Some(id) => Some(id.clone()),
        None if before.maximized => {
            let (x, y, w, h) = before.frame;
            screen_of(Rect { x, y, w, h }, &monitors).map(|i| monitors[i].id.clone())
        }
        None => None,
    };
    match kept {
        Some(id) => monitors.into_iter().filter(|m| m.id == id).collect(),
        None => monitors,
    }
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

/// Ends any drag session and closes its preview, removes the keyboard hook of the
/// Win+arrows, and puts every gliding window on its place, at the exit. Main thread only.
pub fn stop() {
    drag::stop();
    win_hook::stop();
    glide::stop();
}

/// Puts the window in front in `key`'s place: a Ctrl Alt shortcut.
fn press(app: &AppHandle, key: PlaceKey) {
    if let Some(window) = berth_shell::foreground_window() {
        place(app, window, key);
    }
}

/// Sends the window in front `direction`'s way: a Win+arrow. Its arrow's place on its own
/// screen, or the next screen that way when it is already there
/// ([`berth_core::placement::step`]). The decision reads the window before a maximized
/// one is restored (a gliding window as if it stood on its glide's place, see [`aimed`]),
/// then the move takes [`place`]'s path, on the screen chosen, and may wait as it does:
/// call it off the main thread.
fn step_press(app: &AppHandle, direction: Direction) {
    let Some(window) = berth_shell::foreground_window() else {
        return;
    };
    if !windows::placeable(window) {
        return;
    }
    let Some(geometry) = berth_shell::window_geometry(window) else {
        return;
    };
    let shared = app.state::<Shared>();
    let (gap, docks) = {
        let core = shared.lock();
        (core.window_gap(), core.dock_strips())
    };
    let monitors: Vec<MonitorInfo> = berth_shell::monitors()
        .iter()
        .map(app::monitor_info)
        .collect();
    let geometry = aimed(geometry, glide::target(window));
    let Some(planned) = step(direction, &window_state(&geometry), &monitors, &docks, gap) else {
        return;
    };
    let screen = monitors[planned.monitor].id.clone();
    place_in(app, window, planned.key, Some(&screen), true);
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
