//! The size pill: hovering a tile for [`hover::SHOW_DELAY_MS`] shows a small bar of its sizes
//! (1×1, 2×1, 2×2) on its bottom edge; it hides [`hover::LEAVE_GRACE_MS`] after the pointer
//! left the tile and the pill (spec lot C § 1).
//!
//! It is a window of its own because it overhangs the tile, half outside it (spec lot C
//! point 1). It is never activated (spec « À éviter absolument »): `WS_EX_NOACTIVATE`, shown
//! with [`berth_shell::show`], never focused, its buttons never take the focus. The keyboard
//! keeps the right-click menu.
//!
//! The tiles and the pill report the pointer ([`tile_hover`], [`pill_pointer`]); the pure
//! [`Hover`] decides, and one `size-pill` timer thread posts [`tick`] to the main thread at
//! its next deadline. To show, Rust has the view draw the tile ([`PILL_EVENT`], or the URL
//! the first time); the view asks to be shown with its card's size ([`show`]), and the window
//! is put on the tile's bottom edge ([`place::pill_rect`]). The pill follows a gliding tile
//! ([`follow`]), goes with a removed one ([`forget_tile`]), and is dismissed by a grab, the
//! tile menu and the lock ([`dismiss`]); it does not show while a tile menu is open.
//!
//! The resize handle ([`crate::grip`]) comes and goes with the pill, on the same [`Hover`],
//! for a tile that can be resized; the pill makes room for it.

mod hover;
mod place;
mod window;

use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use berth_core::layout::{InstanceId, Rect};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::menu::CardSize;
use crate::{grip, log, windows};
use hover::{Act, Hover};
pub use window::LABEL;

/// Event that reopens the existing pill window on a tile; its payload is a [`PillOpening`].
pub const PILL_EVENT: &str = "berth://size-pill";

/// The payload of [`PILL_EVENT`]: the tile, and the opening's counter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct PillOpening {
    /// The tile whose sizes the pill shows.
    pub id: InstanceId,
    /// Tells this opening from the previous ones.
    pub count: u32,
}

/// What the pill knows between the reports.
#[derive(Default)]
struct Pill {
    /// The pointer's story and the pill shown.
    hover: Hover,
    /// The latest opening's counter.
    count: u32,
    /// The card the view measured, and the opening it measured it for.
    card: Option<(u32, CardSize)>,
    /// The opening whose handle is shown.
    grip: Option<u32>,
    /// The timer thread's mailbox, once started.
    timer: Option<Sender<u64>>,
}

/// The pill's state, shared by the commands, the timer and the main thread.
#[derive(Default)]
pub struct PillState(Mutex<Pill>);

impl PillState {
    fn pill(&self) -> MutexGuard<'_, Pill> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Milliseconds since the module's first use: the [`Hover`]'s clock.
fn now_ms() -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    let elapsed = START.get_or_init(Instant::now).elapsed().as_millis();
    u64::try_from(elapsed).unwrap_or(u64::MAX)
}

/// The pointer entered (`over`) or left tile `id`. Any thread.
pub fn tile_hover(app: &AppHandle, id: InstanceId, over: bool) {
    let open = app.state::<windows::Tiles>().handle(id).is_some();
    record(app, |hover, now| tile_report(hover, open, id, over, now));
}

/// Hands `hover` the report of tile `id`, unless its window is no longer `open`: a removed
/// tile plays its exit outside the tile map, and must not show a pill meanwhile.
fn tile_report(hover: &mut Hover, open: bool, id: InstanceId, over: bool, now_ms: u64) {
    if open {
        hover.tile(id, over, now_ms);
    }
}

/// The pointer entered (`over`) or left the pill. Any thread.
pub fn pill_pointer(app: &AppHandle, over: bool) {
    record(app, |hover, now| hover.pill(over, now));
}

/// The pointer entered (`over`) or left the resize handle. Any thread.
pub fn grip_pointer(app: &AppHandle, over: bool) {
    record(app, |hover, now| hover.grip(over, now));
}

/// Records a report at the current time, then re-arms the timer.
fn record(app: &AppHandle, report: impl FnOnce(&mut Hover, u64)) {
    let state = app.state::<PillState>();
    let mut pill = state.pill();
    report(&mut pill.hover, now_ms());
    arm(app, &mut pill);
}

/// Hands the [`Hover`]'s next deadline to the timer thread, starting it on first use.
fn arm(app: &AppHandle, pill: &mut Pill) {
    let Some(deadline) = pill.hover.deadline() else {
        return;
    };
    if pill.timer.is_none() {
        pill.timer = start_timer(app);
    }
    if let Some(timer) = &pill.timer {
        if timer.send(deadline).is_err() {
            pill.timer = None;
        }
    }
}

/// Starts the `size-pill` thread: it waits for the earliest deadline it was given, then
/// posts [`tick`] to the main thread. An earlier deadline that no longer holds is still
/// checked by [`tick`], which acts on nothing and re-arms the timer with the real one.
fn start_timer(app: &AppHandle) -> Option<Sender<u64>> {
    let (sender, deadlines) = mpsc::channel::<u64>();
    let app = app.clone();
    let spawned = thread::Builder::new()
        .name("size-pill".into())
        .spawn(move || {
            let mut next: Option<u64> = None;
            loop {
                let got = match next {
                    None => deadlines.recv().map_err(|_| RecvTimeoutError::Disconnected),
                    Some(at) => {
                        let wait = at.saturating_sub(now_ms());
                        deadlines.recv_timeout(Duration::from_millis(wait))
                    }
                };
                match got {
                    Ok(at) => next = Some(next.map_or(at, |n| n.min(at))),
                    Err(RecvTimeoutError::Timeout) => {
                        next = None;
                        windows::later(&app, "size pill", tick);
                    }
                    Err(RecvTimeoutError::Disconnected) => return,
                }
            }
        });
    match spawned {
        Ok(_) => Some(sender),
        Err(e) => {
            log::line(&format!("size pill: {e}"));
            None
        }
    }
}

/// Acts on the deadline passed: shows the pill of a tile rested on (creating the window
/// the first time, else telling the view), or hides it. A locked layout, an open tile
/// menu or a corner being dragged spends the entry instead. The core's lock is released before any window call.
/// Main thread only.
fn tick(app: &AppHandle) {
    let locked = app.state::<crate::app::Shared>().lock().settings().locked;
    let held = locked || crate::menu::on_tile(app) || grip::dragging(app);
    let (act, count) = {
        let state = app.state::<PillState>();
        let mut pill = state.pill();
        let act = pill.hover.tick(now_ms(), held);
        if let Act::Show(_) = act {
            pill.count = pill.count.wrapping_add(1);
        }
        arm(app, &mut pill);
        (act, pill.count)
    };
    match act {
        Act::Show(id) => open(app, id, count),
        Act::Hide => hide(app),
        Act::Nothing => {}
    }
}

/// Has the views draw tile `id` for opening `count`, the handle's only when the tile can
/// be resized; each then asks to be shown ([`show`], [`show_grip`]).
fn open(app: &AppHandle, id: InstanceId, count: u32) {
    if spot(app, id).is_some_and(|s| s.grip.is_some()) {
        grip::open(app, id, count);
    }
    if app.get_webview_window(LABEL).is_some() {
        if let Err(e) = app.emit_to(LABEL, PILL_EVENT, PillOpening { id, count }) {
            log::line(&format!("size pill: {e}"));
        }
    } else if let Err(e) = window::create(app, id, count) {
        log::line(&format!("size pill: {e}"));
    }
}

/// Hides the pill window and the handle, those that exist. Main thread only.
fn hide(app: &AppHandle) {
    app.state::<PillState>().pill().grip = None;
    grip::hide(app);
    if let Some(window) = app.get_webview_window(LABEL) {
        match windows::native_handle(&window) {
            Ok(handle) => berth_shell::hide(handle),
            Err(e) => log::line(&format!("size pill: {e}")),
        }
    }
}

/// Hides the pill now and forgets the hover: only a new entry on a tile shows it again
/// (a grab, the tile menu, the lock). Main thread only.
pub fn dismiss(app: &AppHandle) {
    let shown = app.state::<PillState>().pill().hover.dismiss();
    if shown {
        hide(app);
    }
}

/// Answers the view, which has drawn tile `id` for opening `count` on a card of size
/// `card` (logical pixels): while that tile's pill is still wanted and `count` is the
/// latest opening, puts the window on the tile's bottom edge and shows it without
/// activating it. Main thread only.
pub fn show(app: &AppHandle, id: InstanceId, count: u32, card: CardSize) {
    {
        let state = app.state::<PillState>();
        let mut pill = state.pill();
        if pill.hover.shown() != Some(id) || pill.count != count {
            return;
        }
        pill.card = Some((count, card));
    }
    let Some(window) = app.get_webview_window(LABEL) else {
        return;
    };
    let Some(spot) = spot(app, id) else {
        return;
    };
    match windows::native_handle(&window) {
        Ok(handle) => {
            windows::place(handle, spot.pill(card));
            // Above the tile at every show, like the status tip and the dock preview: tiles
            // brought in front of the desktop are restacked topmost after the pill was made,
            // and a show that keeps the z-order would leave it behind them.
            berth_shell::set_layer(&[handle], true);
            berth_shell::show(handle);
        }
        Err(e) => log::line(&format!("size pill: {e}")),
    }
}

/// Answers the handle's view, which has drawn tile `id` for opening `count`: shows its
/// window on the tile's corner, on the same conditions as [`show`]. Main thread only.
pub fn show_grip(app: &AppHandle, id: InstanceId, count: u32) {
    let Some(rect) = spot(app, id).and_then(|s| s.grip) else {
        return;
    };
    {
        let state = app.state::<PillState>();
        let mut pill = state.pill();
        if pill.hover.shown() != Some(id) || pill.count != count {
            return;
        }
        pill.grip = Some(count);
    }
    grip::show_on(app, rect);
}

/// Puts a shown pill of tile `id` and its handle back on the tile's edge, where the tile
/// stands now (a glide's current rectangle, else its place). Main thread only.
pub fn follow(app: &AppHandle, id: InstanceId) {
    let (card, grip_shown) = {
        let state = app.state::<PillState>();
        let pill = state.pill();
        if pill.hover.shown() != Some(id) {
            return;
        }
        let card = pill.card.filter(|(count, _)| *count == pill.count);
        (card.map(|(_, card)| card), pill.grip == Some(pill.count))
    };
    let Some(spot) = spot(app, id) else {
        return;
    };
    if let Some(rect) = spot.grip.filter(|_| grip_shown) {
        grip::follow(app, rect);
    }
    if let (Some(card), Some(window)) = (card, app.get_webview_window(LABEL)) {
        if let Ok(handle) = windows::native_handle(&window) {
            windows::place(handle, spot.pill(card));
        }
    }
}

/// Forgets tile `id`, which is removed: its pill hides, its pending entry is dropped.
/// Main thread only.
pub fn forget_tile(app: &AppHandle, id: InstanceId) {
    let shown = app.state::<PillState>().pill().hover.forget(id);
    if shown {
        hide(app);
    }
}

/// What the pill and the handle of a tile are placed from.
struct Spot {
    /// The tile's card, where it stands now.
    tile: Rect,
    /// Its screen's scale.
    dpi: f64,
    /// Its screen's work area.
    work: Rect,
    /// Its resize handle; `None` when it cannot be resized.
    grip: Option<Rect>,
}

impl Spot {
    /// The pill's rectangle for a view's `card`.
    fn pill(&self, card: CardSize) -> (i32, i32, i32, i32) {
        place::pill_rect(self.tile, card, self.dpi, self.grip, self.work)
    }
}

/// Where tile `id`'s card stands now, and its screen: a gliding tile's window as last put,
/// less the margin between its place's window and card
/// ([`berth_core::core::Core::tile_frame`]), else that card. Reads the core's lock, so never
/// call it holding that lock.
fn spot(app: &AppHandle, id: InstanceId) -> Option<Spot> {
    let (frame, work, resizable) = {
        let shared = app.state::<crate::app::Shared>();
        let core = shared.lock();
        let frame = core.tile_frame(id)?;
        let work = core.gallery_anchor(&frame.monitor).work;
        // There is a size to aim at, wherever the pointer is, when the tile can be resized.
        (frame, work, core.resize_target(id, (0, 0)).is_some())
    };
    let tile = match windows::glide::position(id) {
        Some(now) => shrink(now, frame.window, frame.tile),
        None => frame.tile,
    };
    let dpi = frame.dpi_scale;
    Some(Spot {
        tile,
        dpi,
        work,
        grip: resizable.then(|| grip::place::grip_rect(tile, dpi)),
    })
}

/// `window` less the margin between `placed` (a window) and `card` (its card).
fn shrink(window: Rect, placed: Rect, card: Rect) -> Rect {
    Rect {
        x: window.x + (card.x - placed.x),
        y: window.y + (card.y - placed.y),
        w: window.w - (placed.w - card.w),
        h: window.h - (placed.h - card.h),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tile_whose_window_is_gone_reports_nothing() {
        let mut h = Hover::default();
        tile_report(&mut h, false, InstanceId(4), true, 0);
        assert_eq!(h.deadline(), None);
        tile_report(&mut h, true, InstanceId(4), true, 0);
        assert_eq!(h.deadline(), Some(hover::SHOW_DELAY_MS));
    }

    #[test]
    fn a_gliding_window_loses_the_card_s_margin() {
        let r = |x, y, w, h| Rect { x, y, w, h };
        let placed = r(92, 97, 158, 172);
        let card = r(100, 100, 142, 150);
        assert_eq!(
            shrink(r(10, 20, 200, 220), placed, card),
            r(18, 23, 184, 198)
        );
        assert_eq!(shrink(placed, placed, card), card);
    }
}
