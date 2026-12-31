//! The resize handle: a round grip on the bottom right corner of a hovered tile, and the
//! gesture that starts on it (spec widget surfaces § 1).
//!
//! The handle is a window of its own, like the size pill, because it passes the tile's
//! corner. The pill's hover drives both ([`crate::pill`]): this module shows and hides the
//! window when told to. It is never activated and takes no focus: the right-click menu is
//! the keyboard's way.
//!
//! During the gesture ([`grab`]) `berth_shell::track_cursor` reports the pointer, the core
//! says the size it gives ([`berth_core::core::Core::resize_target`]), the placement
//! preview's frame shows it on the cells, dashed when it cannot be taken, and the handle's
//! window becomes the label in its middle ([`TARGET_EVENT`]). The tile itself does not
//! change before the button is released on a size that fits. The core's lock is never held
//! while a window is moved.

pub mod place;
mod window;

use std::sync::{Mutex, MutexGuard, PoisonError};

use berth_core::core::{Fit, Refusal, ResizeTarget};
use berth_core::layout::{InstanceId, Rect, Size};
use berth_shell::{TrackEnd, WindowHandle};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::app::{self, Shared};
use crate::placement::preview::{self, Ghost};
use crate::windows::{self, TileMotion};
use crate::{log, pill};
pub use window::LABEL;

/// Event that reopens the existing handle window on a tile; its payload is a
/// [`GripOpening`].
pub const GRIP_EVENT: &str = "berth://size-grip";

/// Event that tells the handle's view what the gesture aims at; its payload is an
/// [`Aim`], `null` when the gesture ends.
pub const TARGET_EVENT: &str = "berth://resize-target";

/// The payload of [`GRIP_EVENT`]: the tile, and the opening's counter, the pill's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct GripOpening {
    /// The tile whose handle shows.
    pub id: InstanceId,
    /// Tells this opening from the previous ones.
    pub count: u32,
}

/// The payload of [`TARGET_EVENT`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Aim {
    /// The size under the pointer.
    pub size: Size,
    /// Whether it may be dropped.
    pub fit: Fit,
}

/// The gesture under way.
#[derive(Debug, Clone, Copy)]
struct Gesture {
    id: InstanceId,
    /// What the last report aimed at.
    target: Option<ResizeTarget>,
}

impl Gesture {
    /// Records what the pointer aims at now; true when it is not what is drawn already.
    fn aim(&mut self, target: ResizeTarget) -> bool {
        self.target.replace(target) != Some(target)
    }

    /// The size to give the tile when the gesture ends so.
    fn dropped(&self, end: TrackEnd) -> Option<Size> {
        self.target
            .filter(|t| end == TrackEnd::Released && t.fit == Fit::Ok)
            .map(|t| t.size)
    }
}

/// The gesture's state, shared by the command, the tracking thread and the main thread.
#[derive(Default)]
pub struct GripState(Mutex<Option<Gesture>>);

impl GripState {
    fn gesture(&self) -> MutexGuard<'_, Option<Gesture>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Whether a corner is being dragged: no pill nor handle opens meanwhile.
pub fn dragging(app: &AppHandle) -> bool {
    app.state::<GripState>().gesture().is_some()
}

/// Has the view draw the handle of tile `id` for opening `count`; it then asks to be shown
/// (`show_size_grip`). Main thread only.
pub fn open(app: &AppHandle, id: InstanceId, count: u32) {
    if app.get_webview_window(LABEL).is_some() {
        if let Err(e) = app.emit_to(LABEL, GRIP_EVENT, GripOpening { id, count }) {
            log::line(&format!("size grip: {e}"));
        }
    } else if let Err(e) = window::create(app, id, count) {
        log::line(&format!("size grip: {e}"));
    }
}

/// The handle's window, once made.
fn handle(app: &AppHandle) -> Option<WindowHandle> {
    let window = app.get_webview_window(LABEL)?;
    windows::native_handle(&window)
        .map_err(|e| log::line(&format!("size grip: {e}")))
        .ok()
}

/// Puts the window on `rect` and shows it above the tiles, without activating it: like the
/// pill, at every show, since the tiles may have been restacked. Main thread only.
pub fn show_on(app: &AppHandle, rect: Rect) {
    if let Some(handle) = handle(app) {
        move_to(handle, rect);
        berth_shell::set_layer(&[handle], true);
        berth_shell::show(handle);
    }
}

/// Moves the window without showing it nor changing its layer. Main thread only.
pub fn follow(app: &AppHandle, rect: Rect) {
    if let Some(handle) = handle(app) {
        move_to(handle, rect);
    }
}

fn move_to(handle: WindowHandle, rect: Rect) {
    windows::place(handle, (rect.x, rect.y, rect.w, rect.h));
}

/// Hides the window, unless it is a gesture's label. Main thread only.
pub fn hide(app: &AppHandle) {
    if !dragging(app) {
        if let Some(handle) = handle(app) {
            berth_shell::hide(handle);
        }
    }
}

/// Starts dragging the corner of tile `id`, whose handle was just pressed. A second press
/// while a drag runs is ignored.
///
/// # Errors
///
/// [`Refusal::Locked`] while the layout is locked, [`Refusal::UnknownInstance`] when the
/// tile is not shown or has a single size.
pub fn grab(app: &AppHandle, id: InstanceId) -> Result<(), Refusal> {
    {
        let shared = app.state::<Shared>();
        let core = shared.lock();
        if core.settings().locked {
            return Err(Refusal::Locked);
        }
        core.resize_target(id, berth_shell::cursor_position())
            .ok_or(Refusal::UnknownInstance)?;
    }
    {
        let state = app.state::<GripState>();
        let mut gesture = state.gesture();
        if gesture.is_some() {
            return Ok(());
        }
        *gesture = Some(Gesture { id, target: None });
    }
    // The gesture is recorded: this hides the pill and leaves the handle, now the label.
    windows::later(app, "size grip", pill::dismiss);
    let (moving, ending) = (app.clone(), app.clone());
    let started = berth_shell::track_cursor(
        move |pointer| moved(&moving, id, pointer),
        move |end| ended(&ending, end),
    );
    if !started {
        windows::later(app, "size grip", finish);
    }
    Ok(())
}

/// The pointer is at `pointer`: draws what it aims at when that changed. False when there
/// is nothing to aim at any more (the layout locked, the tile gone), which ends the
/// gesture. Tracking thread.
fn moved(app: &AppHandle, id: InstanceId, pointer: (i32, i32)) -> bool {
    let target = app.state::<Shared>().lock().resize_target(id, pointer);
    let Some(target) = target else {
        return false;
    };
    let changed = {
        let state = app.state::<GripState>();
        let mut gesture = state.gesture();
        gesture.as_mut().is_some_and(|g| g.aim(target))
    };
    if changed {
        windows::later(app, "size grip", move |app| draw(app, target));
    }
    true
}

/// Shows the frame on the cells aimed at and the label in its middle. Main thread only.
fn draw(app: &AppHandle, target: ResizeTarget) {
    let aim = Aim {
        size: target.size,
        fit: target.fit,
    };
    if let Err(e) = app.emit_to(LABEL, TARGET_EVENT, Some(aim)) {
        log::line(&format!("size grip: {e}"));
    }
    show_on(app, place::label_rect(target.tile, target.dpi_scale));
    let ghost = Ghost {
        rect: target.tile,
        dpi_scale: target.dpi_scale,
        dashed: target.fit != Fit::Ok,
    };
    preview::show(app, Some(ghost), handle(app).unwrap_or(WindowHandle(0)));
}

/// The gesture ended: gives the tile the size it was released on, if it fits, then takes
/// the frame and the label off. Tracking thread.
fn ended(app: &AppHandle, end: TrackEnd) {
    let gesture = *app.state::<GripState>().gesture();
    if let Some((id, size)) = gesture.and_then(|g| Some((g.id, g.dropped(end)?))) {
        // Asked inside the intent, under the core lock: the sync it posts sees the request.
        let motion = app.state::<TileMotion>();
        let result = app::intent(app, |core| {
            core.resize_in_place(id, size)?;
            motion.expect_moves();
            Ok(())
        });
        log::line(&format!("resize {} to {size}: {result:?}", id.0));
    }
    windows::later(app, "size grip", finish);
}

/// Takes the frame and the label off and ends the gesture. The draws posted before it have
/// run: the main thread keeps the order. Main thread only.
fn finish(app: &AppHandle) {
    *app.state::<GripState>().gesture() = None;
    preview::show(app, None, WindowHandle(0));
    preview::drag_ended();
    // The window was the label: its view may never have said that the pointer left it.
    pill::dismiss(app);
    hide(app);
    if let Err(e) = app.emit_to(LABEL, TARGET_EVENT, None::<Aim>) {
        log::line(&format!("size grip: {e}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(size: Size, fit: Fit) -> ResizeTarget {
        ResizeTarget {
            size,
            tile: Rect {
                x: 0,
                y: 0,
                w: 298,
                h: 150,
            },
            fit,
            dpi_scale: 1.0,
        }
    }

    fn aimed(fit: Fit) -> Gesture {
        Gesture {
            id: InstanceId(1),
            target: Some(target(Size::WIDE, fit)),
        }
    }

    #[test]
    fn only_a_release_on_a_size_that_fits_changes_the_tile() {
        assert_eq!(aimed(Fit::Ok).dropped(TrackEnd::Released), Some(Size::WIDE));
        assert_eq!(aimed(Fit::Ok).dropped(TrackEnd::Cancelled), None);
        assert_eq!(aimed(Fit::NoRoom).dropped(TrackEnd::Released), None);
        assert_eq!(aimed(Fit::NotAllowed).dropped(TrackEnd::Released), None);
        let still = Gesture {
            id: InstanceId(1),
            target: None,
        };
        assert_eq!(still.dropped(TrackEnd::Released), None);
    }

    #[test]
    fn the_same_target_is_drawn_once() {
        let mut gesture = aimed(Fit::Ok);
        assert!(!gesture.aim(target(Size::WIDE, Fit::Ok)));
        assert!(gesture.aim(target(Size::WIDE, Fit::NoRoom)));
        assert!(gesture.aim(target(Size::LARGE, Fit::NoRoom)));
    }

    #[test]
    fn the_payloads_are_the_contract_with_the_view() {
        let json = |v| serde_json::to_value(v).unwrap();
        let aim = Aim {
            size: Size::new(2, 4).unwrap(),
            fit: Fit::NoRoom,
        };
        assert_eq!(
            json(Some(aim)),
            serde_json::json!({ "size": "2x4", "fit": "noRoom" })
        );
        assert_eq!(json(None), serde_json::Value::Null);
        let opening = GripOpening {
            id: InstanceId(3),
            count: 2,
        };
        assert_eq!(
            serde_json::to_value(opening).unwrap(),
            serde_json::json!({ "id": 3, "count": 2 })
        );
    }
}
