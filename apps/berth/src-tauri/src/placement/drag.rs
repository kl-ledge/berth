//! Placing a window by dragging it by its title bar to a screen edge or corner.
//!
//! One session per move loop that `berth_shell::MoveSizeHook` reports: it opens at the
//! loop's start on a window Berth may place, with its frame and the screens read once.
//! While it lives, a `placement-drag` thread ([`cursor`]) reads the cursor, the button and
//! Ctrl every 16 ms and posts each reading to the main thread, which feeds
//! `berth_core::placement::DragTracker` and shows the preview ([`super::preview`]) on the
//! place the window would take, or hides it. At the loop's end, [`on_drop`] decides and
//! [`super::place_on`] moves the window. A reading with the primary button up ends the
//! session, in case the loop's end was lost.
//!
//! A maximized window is dragged too: Windows restores it inside the loop, once the pointer
//! has moved far enough (`DragTracker::from_maximized`).
//!
//! Ctrl held turns the edges off and the drop zones on (`update_zones`), drawn on the
//! pointer's screen ([`super::zones`]) above the preview; its release hides them and gives
//! the edges back. Esc is Windows': it ends the move loop and puts the window back, so the
//! end frame equals the start and nothing is placed. Berth reads no Esc, swallows no key.
//!
//! The session, the preview and the zones live on the main thread; the hook callback and
//! the cursor thread only post to it. The zones, the dwell and the target are `berth-core`'s.

mod cursor;

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Instant;

use berth_core::layout::{MonitorInfo, Rect};
use berth_core::placement::{cancelled, place_frame, DragTracker, DragZone, PlaceKey};
use berth_shell::{MoveSizeEvent, MoveSizeHook, WindowHandle};
use tauri::{AppHandle, Manager};

use super::preview::{self, Ghost};
use super::zones;
use crate::app::{self, Shared};
use crate::{log, surface, windows};
use cursor::{follow_cursor, zones_screen, Reading};

/// The move-size hook, kept as managed state for the app's life.
struct DragHook {
    _hook: MoveSizeHook,
}

/// One move loop of one window.
struct Session {
    window: WindowHandle,
    /// Tells a cursor reading of this session from one of an older one.
    id: u64,
    /// The window's visible frame when the loop began.
    start: Rect,
    tracker: DragTracker,
    monitors: Vec<MonitorInfo>,
    /// The docks' strips, one per screen that has a dock.
    docks: Vec<Rect>,
    gap: u16,
    /// Whether the window can be resized; one that cannot keeps its size in the place.
    resizable: bool,
    /// The session's clock: `DragTracker` takes milliseconds since this instant.
    since: Instant,
    /// The zone that acts now, as the tracker last said.
    zone: Option<DragZone>,
    /// Whether Ctrl was held at the last reading: the drop zones then replace the edges.
    ctrl: bool,
    /// The pointer's screen while Ctrl is held, whose zones are drawn.
    screen: Option<usize>,
    /// Cleared when the session ends; the cursor thread then stops.
    alive: Arc<AtomicBool>,
}

/// What a reading changed, shown on the main thread outside the session's borrow.
enum Change {
    /// The session ended without its loop's end: the preview hides, the zones close.
    Lost(WindowHandle),
    /// The zone, Ctrl or the pointer's screen changed: where the preview goes and the
    /// zones to draw, `None` hiding either.
    Moved {
        window: WindowHandle,
        at: Option<Ghost>,
        drawn: Option<Drawn>,
    },
}

/// The drop zones of one screen, as [`zones::show`] takes them.
struct Drawn {
    monitor: MonitorInfo,
    index: usize,
    docks: Vec<Rect>,
    gap: u16,
}

thread_local! {
    static SESSION: RefCell<Option<Session>> = const { RefCell::new(None) };
}

static NEXT_ID: AtomicU64 = AtomicU64::new(0);

/// What a drag ending at `end`, begun at `start`, places: the active zone's `key`, unless
/// the loop was a resize or ended where it began (Escape cancelled it).
pub fn on_drop(key: Option<PlaceKey>, resized: bool, start: Rect, end: Rect) -> Option<PlaceKey> {
    key.filter(|_| !resized && !cancelled(start, end))
}

/// Installs the move-size hook and keeps it for the app's life; a refusal is logged and
/// leaves placement to the keyboard.
pub fn start(app: &AppHandle) {
    let handle = app.clone();
    match MoveSizeHook::start(move |event| on_event(&handle, event)) {
        Ok(hook) => {
            app.manage(DragHook { _hook: hook });
        }
        Err(e) => log::line(&format!("placement: drag hook: {e}")),
    }
}

/// Ends the session, which stops the cursor thread, and closes the preview and the zones.
/// Called at the exit, on the main thread.
pub fn stop() {
    if let Some(session) = SESSION.take() {
        session.alive.store(false, Ordering::Relaxed);
    }
    preview::close();
    zones::close();
}

/// On the hook's thread: posts the start and end of a loop to the main thread, and hands
/// a move to [`super::moved`].
fn on_event(app: &AppHandle, event: MoveSizeEvent) {
    match event {
        MoveSizeEvent::Start(window) => {
            windows::later(app, "placement drag", move |app| open(app, window));
        }
        MoveSizeEvent::End(window) => {
            windows::later(app, "placement drag", move |app| close(app, window));
        }
        MoveSizeEvent::Moved(window) => super::moved(app, window),
    }
}

/// Opens a session for `window`, ending any older one whose end was missed.
fn open(app: &AppHandle, window: WindowHandle) {
    if let Some(old) = SESSION.take() {
        old.alive.store(false, Ordering::Relaxed);
        preview::show(app, None, window);
        zones::close();
    }
    preview::drag_ended();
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
    let monitors = berth_shell::monitors()
        .iter()
        .map(app::monitor_info)
        .collect();
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let alive = Arc::new(AtomicBool::new(true));
    if let Err(e) = follow_cursor(app, id, Arc::clone(&alive)) {
        log::line(&format!("placement drag: cursor thread: {e}"));
        return;
    }
    let start = rect(geometry.frame);
    SESSION.set(Some(Session {
        window,
        id,
        start,
        tracker: if geometry.maximized {
            DragTracker::from_maximized(start)
        } else {
            DragTracker::new(start)
        },
        monitors,
        docks,
        gap,
        resizable: geometry.resizable,
        since: Instant::now(),
        zone: None,
        ctrl: false,
        screen: None,
        alive,
    }));
}

/// Feeds a reading to session `id`: to the drop zones while Ctrl is held, to the edges
/// otherwise. When the zone, Ctrl or the pointer's screen changed, moves or hides the
/// preview and shows or hides that screen's zones. A reading of an ended session is
/// dropped; one without the primary button held ends the session, as does a window gone.
fn moved(app: &AppHandle, id: u64, reading: Reading) {
    let Reading { cursor, held, ctrl } = reading;
    let change = SESSION.with_borrow_mut(|session| {
        let s = session.as_mut().filter(|s| s.id == id)?;
        let geometry = berth_shell::window_geometry(s.window).filter(|_| held);
        let Some(geometry) = geometry else {
            // No end will come for this loop: the window went away, or the button is up
            // and the end event was missed.
            s.alive.store(false, Ordering::Relaxed);
            let window = s.window;
            *session = None;
            return Some(Change::Lost(window));
        };
        let frame = rect(geometry.frame);
        let zone = if ctrl {
            s.tracker
                .update_zones(cursor, frame, &s.monitors, &s.docks, s.gap)
        } else {
            let now = u64::try_from(s.since.elapsed().as_millis()).unwrap_or(u64::MAX);
            s.tracker.update(cursor, frame, &s.monitors, &s.docks, now)
        };
        let screen = zones_screen(cursor, &s.monitors, ctrl, s.tracker.resized());
        if zone == s.zone && ctrl == s.ctrl && screen == s.screen {
            return None;
        }
        s.zone = zone;
        s.ctrl = ctrl;
        s.screen = screen;
        let at = zone.and_then(|z| {
            let m = s.monitors.get(z.monitor)?;
            Some(Ghost {
                rect: place_frame(z.key, m, &s.docks, s.gap, frame, s.resizable),
                dpi_scale: m.dpi_scale,
                dashed: false,
            })
        });
        let drawn = screen.and_then(|index| {
            Some(Drawn {
                monitor: s.monitors.get(index)?.clone(),
                index,
                docks: s.docks.clone(),
                gap: s.gap,
            })
        });
        Some(Change::Moved {
            window: s.window,
            at,
            drawn,
        })
    });
    // Outside the session's borrow: opening the frame or the layer runs window procedures.
    match change {
        Some(Change::Lost(window)) => {
            preview::show(app, None, window);
            zones::close();
        }
        Some(Change::Moved { window, at, drawn }) => {
            let above = match drawn {
                Some(d) => zones::show(&d.monitor, d.index, &d.docks, d.gap, zone_rgb(app), window),
                None => {
                    zones::hide();
                    None
                }
            };
            preview::show(app, at, above.unwrap_or(window));
        }
        None => {}
    }
}

/// The accent the zones are outlined in: the one the preview's frame reads, of the worn
/// theme, read each time the zones are shown.
fn zone_rgb(app: &AppHandle) -> [u8; 3] {
    let dark = surface::theme(app.webview_windows().into_values().next()) != Some("light");
    surface::accent_rgb(dark)
}

/// Ends the session of `window`: hides the preview, closes the zones and places the window when
/// [`on_drop`] says so. The end of another window's loop leaves the session alone. A loop
/// cancelled with a zone active, by Esc as Windows reports it, is logged for the bench.
fn close(app: &AppHandle, window: WindowHandle) {
    let Some(session) = SESSION.take() else {
        return;
    };
    if session.window != window {
        SESSION.set(Some(session));
        return;
    }
    session.alive.store(false, Ordering::Relaxed);
    preview::show(app, None, window);
    preview::drag_ended();
    zones::close();
    let Some(zone) = session.zone else {
        return;
    };
    let Some(end) = berth_shell::window_geometry(window).map(|g| rect(g.frame)) else {
        return;
    };
    if cancelled(session.start, end) {
        log::line("placement drag: cancelled, nothing placed");
    }
    if let Some(key) = on_drop(
        Some(zone.key),
        session.tracker.resized(),
        session.start,
        end,
    ) {
        let screen = session.monitors.get(zone.monitor).map(|m| m.id.clone());
        super::place_on(app, window, key, screen.as_ref());
    }
}

fn rect((x, y, w, h): (i32, i32, i32, i32)) -> Rect {
    Rect { x, y, w, h }
}

#[cfg(test)]
mod tests;
