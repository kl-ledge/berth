//! Placing a window by dragging it by its title bar to a screen edge or corner.
//!
//! One session per move loop that `berth_shell::MoveSizeHook` reports: it opens at the
//! loop's start on a window Berth may place, with its frame and the screens read once.
//! While it lives, a `placement-drag` thread reads the cursor every 16 ms and posts each
//! reading to the main thread, which feeds `berth_core::placement::DragTracker` and shows
//! the preview, a [`Plate`] on the place the window would take, or hides it. At the loop's
//! end, [`on_drop`] decides and [`super::place_on`] moves the window.
//!
//! The session and the preview live on the main thread, like the dock's plate; the hook
//! callback and the cursor thread only post to it. It decides no geometry: the zones,
//! the dwell and the target are `berth-core`'s.

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use berth_core::layout::{MonitorInfo, Rect};
use berth_core::placement::{
    cancelled, free_zone, margin_px, target_rect, DragTracker, DragZone, PlaceKey,
};
use berth_shell::{Corners, MoveSizeEvent, MoveSizeHook, Plate, WindowHandle};
use tauri::{AppHandle, Manager};

use crate::app::{self, Shared};
use crate::{log, surface, windows};

/// How often the cursor is read during a drag: about one frame at 60 Hz.
const TICK: Duration = Duration::from_millis(16);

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
    dock: Option<Rect>,
    gap: u16,
    /// The session's clock: `DragTracker` takes milliseconds since this instant.
    since: Instant,
    /// The zone that acts now, as the tracker last said.
    zone: Option<DragZone>,
    /// Cleared when the session ends; the cursor thread then stops.
    alive: Arc<AtomicBool>,
}

thread_local! {
    static SESSION: RefCell<Option<Session>> = const { RefCell::new(None) };
    /// Made at the first drag that reaches a zone, then hidden and shown again.
    static PREVIEW: RefCell<Option<Plate>> = const { RefCell::new(None) };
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

/// Ends the session, which stops the cursor thread, and closes the preview. Called at
/// the exit, on the main thread like the dock's plate.
pub fn stop() {
    if let Some(session) = SESSION.take() {
        session.alive.store(false, Ordering::Relaxed);
    }
    PREVIEW.take();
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
        show_preview(app, None, window);
    }
    if !berth_shell::placeable(window) {
        return;
    }
    let Some(geometry) = berth_shell::window_geometry(window) else {
        return;
    };
    let shared = app.state::<Shared>();
    let (gap, dock) = {
        let core = shared.lock();
        (core.window_gap(), core.dock_strip())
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
        tracker: DragTracker::new(start),
        monitors,
        dock,
        gap,
        since: Instant::now(),
        zone: None,
        alive,
    }));
}

/// Reads the cursor every [`TICK`] while `alive` holds, and posts each reading.
fn follow_cursor(app: &AppHandle, id: u64, alive: Arc<AtomicBool>) -> std::io::Result<()> {
    let app = app.clone();
    thread::Builder::new()
        .name("placement-drag".into())
        .spawn(move || {
            while alive.load(Ordering::Relaxed) {
                thread::sleep(TICK);
                let cursor = berth_shell::cursor_position();
                windows::later(&app, "placement drag", move |app| moved(app, id, cursor));
            }
        })
        .map(|_| ())
}

/// Feeds a cursor reading to session `id`, and moves or hides the preview when the zone
/// changed. A reading of an ended session is dropped.
fn moved(app: &AppHandle, id: u64, cursor: (i32, i32)) {
    let change = SESSION.with_borrow_mut(|session| {
        let s = session.as_mut().filter(|s| s.id == id)?;
        let Some(geometry) = berth_shell::window_geometry(s.window) else {
            // The window went away during its loop: no end will come for it.
            s.alive.store(false, Ordering::Relaxed);
            let window = s.window;
            *session = None;
            return Some((None, window));
        };
        let frame = rect(geometry.frame);
        let now = u64::try_from(s.since.elapsed().as_millis()).unwrap_or(u64::MAX);
        let zone = s.tracker.update(cursor, frame, &s.monitors, s.dock, now);
        if zone == s.zone {
            return None;
        }
        s.zone = zone;
        let at = zone.and_then(|z| preview_rect(z, &s.monitors, s.dock, s.gap, frame));
        Some((at, s.window))
    });
    // Outside the session's borrow: opening the plate runs window procedures.
    if let Some((at, window)) = change {
        show_preview(app, at, window);
    }
}

/// Ends the session of `window`: hides the preview and places the window when
/// [`on_drop`] says so. The end of another window's loop leaves the session alone.
fn close(app: &AppHandle, window: WindowHandle) {
    let Some(session) = SESSION.take() else {
        return;
    };
    if session.window != window {
        SESSION.set(Some(session));
        return;
    }
    session.alive.store(false, Ordering::Relaxed);
    show_preview(app, None, window);
    let Some(zone) = session.zone else {
        return;
    };
    let Some(end) = berth_shell::window_geometry(window).map(|g| rect(g.frame)) else {
        return;
    };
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

/// Where the window's visible frame would go for `zone`: the same target as the keyboard
/// gives, on the pointer's screen.
fn preview_rect(
    zone: DragZone,
    monitors: &[MonitorInfo],
    dock: Option<Rect>,
    gap: u16,
    frame: Rect,
) -> Option<Rect> {
    let m = monitors.get(zone.monitor)?;
    let margin = margin_px(gap, m.dpi_scale);
    Some(target_rect(zone.key, free_zone(m, dock), margin, frame))
}

/// Shows the preview on `at`, just under `above`, or hides it (`None`).
fn show_preview(app: &AppHandle, at: Option<Rect>, above: WindowHandle) {
    PREVIEW.with_borrow_mut(|preview| match at {
        Some(Rect { x, y, w, h }) => {
            if preview.is_none() {
                *preview = open_preview(app);
            }
            if let Some(plate) = preview {
                plate.place_below((x, y, w, h), above);
            }
        }
        None => {
            if let Some(plate) = preview {
                berth_shell::hide(plate.handle());
            }
        }
    });
}

/// Opens the preview's plate, unowned, and puts the acrylic on it. A refusal is logged
/// and the plate kept: it then wears DWM's fallback tint (Ruling 12).
fn open_preview(app: &AppHandle) -> Option<Plate> {
    let plate = Plate::open(WindowHandle(0))
        .map_err(|e| log::line(&format!("placement preview: {e}")))
        .ok()?;
    if surface::wear(
        plate.handle(),
        Some(Corners::Round),
        surface::theme(app.webview_windows().into_values().next()),
    ) {
        log::line(&format!(
            "placement preview: \"{}\" open, acrylic accepted (hwnd {:#x})",
            berth_shell::PLATE_TITLE,
            plate.handle().0
        ));
    } else {
        log::line("placement preview: acrylic refused, DWM's fallback tint shows");
    }
    Some(plate)
}

fn rect((x, y, w, h): (i32, i32, i32, i32)) -> Rect {
    Rect { x, y, w, h }
}

#[cfg(test)]
mod tests {
    use super::*;

    const F: Rect = Rect {
        x: 100,
        y: 100,
        w: 800,
        h: 600,
    };
    const F_MOVED: Rect = Rect {
        x: 500,
        y: 300,
        w: 800,
        h: 600,
    };

    #[test]
    fn drop_places_only_an_active_unresized_uncancelled_drag() {
        assert_eq!(
            on_drop(Some(PlaceKey::LeftHalf), false, F, F_MOVED),
            Some(PlaceKey::LeftHalf)
        );
        assert_eq!(on_drop(Some(PlaceKey::LeftHalf), true, F, F_MOVED), None);
        assert_eq!(on_drop(Some(PlaceKey::LeftHalf), false, F, F), None);
        assert_eq!(on_drop(None, false, F, F_MOVED), None);
    }
}
