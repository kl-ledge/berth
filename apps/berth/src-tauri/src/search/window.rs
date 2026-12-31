//! The `search` window: created hidden at start, then shown and hidden, so that it opens
//! without waiting for a webview.
//!
//! It opens on the monitor under the cursor, the card placed by
//! [`berth_core::search::panel_rect`], and keeps that monitor until the next opening.
//! It follows the Surface setting at once, as the tiles do (ADR 0004): under glass it
//! wears Windows' acrylic with DWM's rounded corners and shadow, and the window is the
//! card alone; opaque, it keeps a margin for the card's own shadow. Each change DWM
//! accepts is reported to the view ([`SEARCH_GLASS_EVENT`]), and the state again at each
//! opening; the view is see-through only while the acrylic is really behind it.
//! Closing it on purpose (Escape, Alt+Space, a copied calculation) gives the foreground back
//! to the window that had it; losing the focus or opening a result leaves the foreground
//! where it went.
//! Every function here runs on the main thread; others post them with [`later`].

use berth_core::search::panel_rect;
use berth_core::settings::Surface;
use berth_shell::Corners;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};

use super::SearchState;
use crate::app::monitor_info;
use crate::bar::glass_change;
use crate::log;
use crate::{surface, windows};

const SEARCH_LABEL: &str = "search";

/// Bounds of the card height the view reports, in logical px: the field alone, and well
/// past the 14 rows the panel shows.
pub const MIN_CARD_HEIGHT: f64 = 56.0;
const MAX_CARD_HEIGHT: f64 = 800.0;

/// Event sent to the `search` window at each opening, without payload: the view empties
/// its field, asks for the empty query and takes the focus.
pub const SEARCH_OPEN_EVENT: &str = "berth://search-open";

/// Sent to the `search` window each time its acrylic goes on or off; the payload is a
/// boolean.
pub const SEARCH_GLASS_EVENT: &str = "search-glass";

/// Creates the hidden `search` window; it hides itself when it loses the focus.
///
/// # Errors
///
/// When Tauri cannot build the window.
pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let url = format!(
        "index.html?view=search{}",
        surface::theme_query(surface::bench_theme())
    );
    let url = WebviewUrl::App(url.into());
    let window = WebviewWindowBuilder::new(app, SEARCH_LABEL, url)
        .general_autofill_enabled(false)
        .initialization_script_for_all_frames(crate::external::serve::NO_WEBRTC)
        .title("Berth")
        .transparent(true)
        .decorations(false)
        .shadow(false)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        .visible(false)
        .build()?;
    let handle = app.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::Focused(false) = event {
            hide(&handle);
        }
    });
    Ok(())
}

/// Opens the panel, or closes it (giving the foreground back) when it is shown.
pub fn toggle(app: &AppHandle) {
    let shown = app
        .get_webview_window(SEARCH_LABEL)
        .is_some_and(|w| w.is_visible().unwrap_or(false));
    if shown {
        close(app);
    } else {
        open(app);
    }
}

/// Records the foreign window in front and the monitor under the cursor, places the
/// window there at the last card height, tells the view its glass and the opening, then
/// shows and focuses it.
/// Lists the applications again when the last listing is old. Forgets the newest file
/// query seen: the view's query ids need only grow within one opening.
pub fn open(app: &AppHandle) {
    let Some(window) = app.get_webview_window(SEARCH_LABEL) else {
        return;
    };
    let previous = berth_shell::foreground_window().filter(|w| !berth_shell::is_own_window(*w));
    let screen = screen_under_cursor();
    {
        let state = app.state::<SearchState>();
        let mut inner = state.lock();
        inner.previous = previous;
        inner.screen = screen;
        inner.newest_files = 0;
    }
    super::rescan_if_stale(app);
    place(app);
    // The view asks for the glass when it loads and hears of each change. Yet after a start
    // under glass it was seen without it while Rust had it on (bench of the lot 5 fixes,
    // R1), likely an event sent before the page had its handler (see `app::setup`).
    // Telling it again as the panel shows makes the card match its window regardless.
    if let Err(e) = window.emit_to(SEARCH_LABEL, SEARCH_GLASS_EVENT, glass(app)) {
        log::line(&format!("search window: {e}"));
    }
    if let Err(e) = window.emit_to(SEARCH_LABEL, SEARCH_OPEN_EVENT, ()) {
        log::line(&format!("search window: {e}"));
    }
    let _ = window.show();
    let _ = window.set_focus();
}

/// Closes the panel: while it still holds the foreground (only the foreground process may
/// pass it on), gives it back to the window recorded at the opening, then hides it.
pub fn close(app: &AppHandle) {
    let window = app.get_webview_window(SEARCH_LABEL);
    let in_front = window
        .as_ref()
        .and_then(|w| windows::native_handle(w).ok())
        .is_some_and(|panel| berth_shell::foreground_window() == Some(panel));
    let previous = app.state::<SearchState>().lock().previous.take();
    if let (true, Some(previous)) = (in_front, previous) {
        berth_shell::give_foreground(previous);
    }
    if let Some(window) = window {
        let _ = window.hide();
    }
}

/// Hides the panel and leaves the foreground where it is.
pub fn hide(app: &AppHandle) {
    app.state::<SearchState>().lock().previous = None;
    if let Some(window) = app.get_webview_window(SEARCH_LABEL) {
        let _ = window.hide();
    }
}

/// Dresses the search window's glass again in the forced theme, after the Theme setting
/// changed; bare, it is left as it is. Main thread only.
pub fn redress(app: &AppHandle) {
    let Some(window) = app.get_webview_window(SEARCH_LABEL) else {
        return;
    };
    if !glass(app) {
        return;
    }
    if let Ok(handle) = windows::native_handle(&window) {
        surface::wear(handle, Some(Corners::Round), surface::forced_theme());
    }
}

/// The card height the view reports, bounded; a value that is not a number gives the
/// field's height.
pub fn card_height(height: f64) -> f64 {
    if height.is_nan() {
        MIN_CARD_HEIGHT
    } else {
        height.clamp(MIN_CARD_HEIGHT, MAX_CARD_HEIGHT)
    }
}

/// Keeps `height` (already bounded) as the card height and places the window again on
/// the monitor it opened on.
pub fn resize(app: &AppHandle, height: f64) {
    app.state::<SearchState>().lock().height = height;
    place(app);
}

/// Puts the acrylic on or takes it off as `surface` asks, then places the window again,
/// since its margin depends on the glass. Records and reports the change only once DWM
/// accepted it, so that a refusal is tried again at the next sync and the view never
/// shows a see-through card over no acrylic. Main thread only.
pub fn follow(app: &AppHandle, surface: Surface) {
    let Some(window) = app.get_webview_window(SEARCH_LABEL) else {
        return;
    };
    let worn = glass(app);
    let Some(on) = glass_change(worn, surface) else {
        return;
    };
    let handle = match windows::native_handle(&window) {
        Ok(handle) => handle,
        Err(e) => {
            log::line(&format!("search window: {e}"));
            return;
        }
    };
    if !surface::wear(
        handle,
        on.then_some(Corners::Round),
        surface::forced_theme(),
    ) {
        return;
    }
    app.state::<SearchState>().lock().glass = on;
    // The view's card follows the event, the window follows `place`. Whichever comes
    // first, the card is never see-through over no acrylic: with the acrylic on, the
    // window shrinks first; with it off, the card turns opaque first.
    if on {
        place(app);
    }
    if let Err(e) = window.emit_to(SEARCH_LABEL, SEARCH_GLASS_EVENT, on) {
        log::line(&format!("search window: {e}"));
    }
    if !on {
        place(app);
    }
}

/// Whether the search window wears Windows' acrylic now.
pub fn glass(app: &AppHandle) -> bool {
    app.state::<SearchState>().lock().glass
}

/// Posts `f` to the main thread.
pub fn later(app: &AppHandle, f: impl FnOnce(&AppHandle) + Send + 'static) {
    windows::later(app, "search window", f);
}

/// Places the window for the recorded monitor and card height; nothing before the first
/// opening.
fn place(app: &AppHandle) {
    let Some(window) = app.get_webview_window(SEARCH_LABEL) else {
        return;
    };
    let (screen, height, glass) = {
        let state = app.state::<SearchState>();
        let inner = state.lock();
        (inner.screen, inner.height, inner.glass)
    };
    let Some((work, scale)) = screen else {
        return;
    };
    let rect = panel_rect(work, scale, height, glass);
    match windows::native_handle(&window) {
        Ok(handle) => windows::place(handle, (rect.x, rect.y, rect.w, rect.h)),
        Err(e) => log::line(&format!("search window: {e}")),
    }
}

/// Work area and scale of the monitor under the cursor; the primary one, else the first,
/// when the cursor is on none.
fn screen_under_cursor() -> Option<(berth_core::layout::Rect, f64)> {
    let monitors = berth_shell::monitors();
    let under = berth_shell::monitor_at(berth_shell::cursor_position());
    let monitor = under
        .and_then(|id| monitors.iter().find(|m| m.id == id))
        .or_else(|| monitors.iter().find(|m| m.primary))
        .or_else(|| monitors.first())?;
    Some((monitor_info(monitor).work, monitor.dpi_scale))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn card_height_is_bounded() {
        assert_eq!(card_height(10.0), 56.0);
        assert_eq!(card_height(300.0), 300.0);
        assert_eq!(card_height(5000.0), 800.0);
        assert_eq!(card_height(f64::NAN), 56.0);
        assert_eq!(card_height(f64::INFINITY), 800.0);
    }
}
