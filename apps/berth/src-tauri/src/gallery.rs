//! The widget gallery: one reusable `gallery` window that rises from the dock of a screen
//! and lists every widget; « Ajouter » places one at the size asked on the first free cell of that
//! screen, flying from its card (spec lot C, « La galerie »).
//!
//! Rust records the opening (its screen, a counter) and tells the view ([`GALLERY_EVENT`]);
//! the view draws, then asks to be shown ([`show`]), and the window, whose size never depends
//! on what it shows, goes above the dock ([`place::gallery_rect`]). It leaves through
//! [`crate::popup::leave`], which plays its exit. Closing after a choice gives the
//! foreground back to the window that had it before; losing the focus to another program
//! leaves it there. The window functions run on the main thread; commands post them. The
//! gallery decides no layout: the core places the widget ([`berth_core::core::Core::add_on_sized`]).

mod place;
mod window;

use std::sync::{Mutex, MutexGuard, PoisonError};

use berth_core::core::Refusal;
use berth_core::layout::{InstanceId, MonitorId, Size, WidgetKind};
use berth_shell::WindowHandle;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

use crate::windows::{self, TileMotion};
use crate::{app, log};
pub use place::{card_center, gallery_rect, CardRect};

/// The gallery window's label; the capability `gallery` names it.
pub const LABEL: &str = "gallery";

/// Event that reopens the existing gallery window; its payload is a [`GalleryOpening`].
pub const GALLERY_EVENT: &str = "berth://gallery";
/// Event that says the gallery is taken off; the view hears nothing else of it without motion.
pub const GALLERY_CLOSED_EVENT: &str = "berth://gallery-closed";

/// Where the gallery is asked to open: the screen of a tile, or of a bar.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum GalleryAt {
    /// The screen tile `id` is shown on.
    Tile {
        /// The tile.
        id: InstanceId,
    },
    /// A screen, by its id (a bar's).
    Monitor {
        /// The screen.
        id: MonitorId,
    },
}

/// The payload of [`GALLERY_EVENT`]: the opening's counter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct GalleryOpening {
    /// Tells this opening from the previous ones.
    pub count: u32,
}

/// The gallery's latest opening.
#[derive(Debug, Default)]
struct Opening {
    /// The latest opening's counter.
    count: u32,
    /// The screen it opens on; `None` before the first opening.
    monitor: Option<MonitorId>,
    /// The foreign window that had the foreground before the gallery took it.
    previous: Option<WindowHandle>,
}

/// The gallery's opening, shared by the commands and the window's focus handler.
#[derive(Default)]
pub struct GalleryState(Mutex<Opening>);

impl GalleryState {
    fn opening(&self) -> MutexGuard<'_, Opening> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Opens the gallery on `monitor`: records the opening and the foreign window in front
/// (as [`crate::menu::open`] does), then has the view draw it, which asks to be shown
/// ([`show`]). Creates the window the first time. Main thread only.
pub fn open(app: &AppHandle, monitor: MonitorId) {
    let foreground = berth_shell::foreground_window().filter(|w| !berth_shell::is_own_window(*w));
    let count = {
        let state = app.state::<GalleryState>();
        let mut opening = state.opening();
        opening.count = opening.count.wrapping_add(1);
        opening.monitor = Some(monitor);
        if foreground.is_some() {
            opening.previous = foreground;
        }
        opening.count
    };
    if app.get_webview_window(LABEL).is_some() {
        if let Err(e) = app.emit_to(LABEL, GALLERY_EVENT, GalleryOpening { count }) {
            log::line(&format!("gallery: {e}"));
        }
    } else if let Err(e) = window::create(app, count) {
        log::line(&format!("gallery: {e}"));
    }
}

/// Answers the view, which has drawn opening `count`: for the latest opening, puts the window
/// above its screen's dock, shows and focuses it, and tells the view to rise from the dock; an older opening is ignored (its event follows).
/// Main thread only.
pub fn show(app: &AppHandle, count: u32) {
    let Some(window) = app.get_webview_window(LABEL) else {
        return;
    };
    let monitor = {
        let state = app.state::<GalleryState>();
        let opening = state.opening();
        match &opening.monitor {
            Some(monitor) if opening.count == count => monitor.clone(),
            _ => return,
        }
    };
    let anchor = app
        .state::<crate::app::Shared>()
        .lock()
        .gallery_anchor(&monitor);
    let rect = gallery_rect(&anchor, crate::popup::glass_on(LABEL));
    match windows::native_handle(&window) {
        Ok(handle) => windows::place(handle, rect),
        Err(e) => log::line(&format!("gallery: {e}")),
    }
    let _ = window.show();
    let _ = window.set_focus();
    crate::popup::shown(
        app,
        LABEL,
        Some(count),
        (anchor.center_x, anchor.bottom),
        rect,
    );
}

/// Closes the gallery: while it still holds the foreground, gives it back to the window
/// that had it before the gallery opened, then has the gallery leave. Main thread only.
pub fn close(app: &AppHandle) {
    let in_front = app
        .get_webview_window(LABEL)
        .and_then(|w| windows::native_handle(&w).ok())
        .is_some_and(|gallery| berth_shell::foreground_window() == Some(gallery));
    let previous = app.state::<GalleryState>().opening().previous.take();
    if let Some(previous) = previous.filter(|_| in_front) {
        berth_shell::give_foreground(previous);
    }
    leave(app);
}

/// Takes the gallery off and tells its view, which then lets the preview and the wallpaper go:
/// without motion the window is hidden at once and nothing else would say so. Main thread only.
fn leave(app: &AppHandle) {
    crate::popup::leave(app, LABEL);
    if let Err(e) = app.emit_to(LABEL, GALLERY_CLOSED_EVENT, ()) {
        log::line(&format!("gallery: {e}"));
    }
}

/// The gallery lost the focus to `own` (a Berth window) or to another program; the latter
/// takes it off and keeps the foreground. Main thread only.
fn lost_focus(app: &AppHandle, own: bool) {
    if own {
        return;
    }
    app.state::<GalleryState>().opening().previous = None;
    leave(app);
}

/// Adds a widget of `kind` at `size` on the gallery's screen; it flies from `card`, the
/// widget's place in the gallery view. Resolves to the new tile's id and posts [`close`].
///
/// # Errors
///
/// [`Refusal::BadValue`] when the widget does not allow `size`; [`Refusal::NoRoom`] when that
/// screen has no free cell. The gallery stays open.
pub fn add(
    app: &AppHandle,
    kind: WidgetKind,
    size: Size,
    card: CardRect,
) -> Result<InstanceId, Refusal> {
    let monitor = opened_on(app);
    let origin = app
        .get_webview_window(LABEL)
        .and_then(|w| w.outer_position().ok())
        .map(|p| (p.x, p.y));
    // Asked inside the intent, under the core lock: the sync it posts sees the request.
    let motion = app.state::<TileMotion>();
    let id = app::intent(app, |core| {
        let dpi = core.gallery_anchor(&monitor).dpi_scale;
        let id = core.add_on_sized(kind, size, &monitor)?;
        if let Some(origin) = origin {
            motion.expect_birth(id, card_center(origin, card, dpi));
        }
        Ok(id)
    })?;
    later(app, close);
    Ok(id)
}

/// The desktop picture of the gallery's screen as a `data:` URL; `None` when there is none to
/// read. Blocks: never on the main thread.
pub fn wallpaper(app: &AppHandle) -> Option<String> {
    let asked = opened_on(app);
    let core = app.state::<crate::app::Shared>();
    let monitor = core.lock().gallery_anchor(&asked).monitor;
    berth_shell::wallpaper_png(&monitor.0).map(|png| crate::png::png_data_url(&png))
}

/// The screen of the latest opening; an id no screen has, which means the primary one, before
/// the first.
fn opened_on(app: &AppHandle) -> MonitorId {
    let monitor = app.state::<GalleryState>().opening().monitor.clone();
    monitor.unwrap_or_else(|| MonitorId(String::new()))
}

/// Posts `f` to the main thread.
pub fn later(app: &AppHandle, f: impl FnOnce(&AppHandle) + Send + 'static) {
    windows::later(app, "gallery", f);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gallery_at_reads_its_two_forms() {
        let tile: GalleryAt = serde_json::from_str(r#"{"kind":"tile","id":3}"#).unwrap();
        assert_eq!(tile, GalleryAt::Tile { id: InstanceId(3) });
        let monitor: GalleryAt =
            serde_json::from_str(r#"{"kind":"monitor","id":"DISPLAY1"}"#).unwrap();
        assert_eq!(
            monitor,
            GalleryAt::Monitor {
                id: MonitorId("DISPLAY1".into())
            }
        );
    }
}
