//! The bar's panel window: one `panel` window for every bar, which shows the panels of
//! the top bar (the Berth menu, the application's menus, « Fenêtre », « Aide », the
//! notification area's list, the control center, the clock's panel) as a card of its
//! own, dressed for the Surface setting like the menus ([`crate::popup`]). The bar keeps
//! its strip, and its glass, meanwhile.
//!
//! A bar button opens it ([`open`]): Rust records the opening ([`opening`]) and tells the
//! view what to draw ([`PANEL_EVENT`]); the view draws it, then asks to be shown with its
//! card's size ([`show`]), and the window goes under the bar's strip at the button
//! ([`place`]). Another target while one is open replaces it. Closing ([`close`]) hands
//! the foreground on as the bar's panel did ([`crate::bar::closing`]).
//! The snapshot tells the bars which panel is open (`bar.panel`), for their pressed
//! buttons. The window functions run on the main thread; commands post them.

mod opening;
mod place;
mod window;

use std::cell::RefCell;

use berth_core::bar::{BarPanelView, PanelTarget};
use berth_core::layout::MonitorId;
use tauri::{AppHandle, Emitter, Manager};

use crate::app::{publish_snapshot_later, Shared};
use crate::bar::{self, closing, Choice, Closing};
use crate::foreground::AppAction;
use crate::menu::CardSize;
use crate::{log, popup, windows};
use opening::{at_opening, Panels, Show};

/// The panel window's label; the capability `panel` names it.
pub const LABEL: &str = "panel";

/// Event that tells the panel view what to draw; its payload is a `PanelOpening`.
pub const PANEL_EVENT: &str = "berth://panel";

thread_local! {
    /// The panel's openings; main thread only.
    static PANELS: RefCell<Panels> = RefCell::default();
}

/// Opens the panel on `target`, hanging from the bar of `monitor`, its card's left edge
/// `anchor_x` logical pixels from the bar's left edge, replacing the one open. A hidden
/// bar, or none, opens nothing. Creates the window the first time; a panel already shown
/// stays until the view has drawn the new target and asks to be shown for it.
/// Main thread only.
pub fn open(app: &AppHandle, monitor: MonitorId, target: PanelTarget, anchor_x: f64) {
    let Some(strip) = bar::strip_of(&monitor).filter(|strip| strip.visible) else {
        return;
    };
    let window = app.get_webview_window(LABEL);
    let panel = window
        .as_ref()
        .and_then(|window| windows::native_handle(window).ok());
    let give_back = at_opening(berth_shell::foreground_window(), strip.handle, panel);
    let opening =
        PANELS.with_borrow_mut(|panels| panels.open(monitor.clone(), target, anchor_x, give_back));
    tell_core(app, Some(BarPanelView { monitor, target }));
    match window {
        Some(_) => {
            if let Err(e) = app.emit_to(LABEL, PANEL_EVENT, &opening) {
                log::line(&format!("panel: {e}"));
            }
        }
        None => {
            if let Err(e) = window::create(app, &opening) {
                log::line(&format!("panel: {e}"));
            }
        }
    }
}

/// Answers the view, which has drawn opening number `count` on a card of size `card`:
/// for the latest opening, fits the window to the card under the bar's strip
/// ([`place::panel_rect`]), shows it and gives it the foreground (for the keyboard, and
/// so that losing it closes the panel); for an older one, sends the latest again.
/// Main thread only.
pub fn show(app: &AppHandle, count: u32, card: CardSize) {
    let Some(window) = app.get_webview_window(LABEL) else {
        return;
    };
    let open = match PANELS.with_borrow(|panels| panels.show(count)) {
        Show::At(open) => open,
        Show::Resend(opening) => {
            if let Err(e) = app.emit_to(LABEL, PANEL_EVENT, &opening) {
                log::line(&format!("panel: {e}"));
            }
            return;
        }
        Show::Nothing => return,
    };
    let Some(strip) = bar::strip_of(&open.monitor).filter(|strip| strip.visible) else {
        return;
    };
    let monitors = berth_shell::monitors();
    let Some(monitor) = monitors.iter().find(|m| m.id == open.monitor.0) else {
        return;
    };
    let handle = match windows::native_handle(&window) {
        Ok(handle) => handle,
        Err(e) => {
            log::line(&format!("panel: {e}"));
            return;
        }
    };
    let (x, y, _, height) = strip.rect;
    let anchor = (x + (open.anchor_x * monitor.dpi_scale).round() as i32, y);
    let rect = place::panel_rect(
        anchor,
        card.clamped(),
        popup::glass_on(LABEL),
        monitor,
        height,
    );
    windows::place(handle, rect);
    let _ = window.show();
    // The click that opened the panel went to this process, which may therefore set the
    // foreground (see `give_foreground`).
    berth_shell::give_foreground(handle);
}

/// Closes the panel for `choice` (see [`closing`]): gives the foreground where the choice
/// wants it while the panel still holds it, hides the window, and returns the action to
/// run next, which may block, off the main thread. A choice made while the panel was
/// already closed still gives its window the foreground and returns its action.
/// Main thread only.
pub fn close(app: &AppHandle, choice: Choice) -> Option<AppAction> {
    let window = app.get_webview_window(LABEL);
    let in_front = window
        .as_ref()
        .and_then(|window| windows::native_handle(window).ok())
        .is_some_and(|panel| berth_shell::foreground_window() == Some(panel));
    let open = PANELS.with_borrow_mut(Panels::close);
    let at_opening = open.as_ref().and_then(|open| open.give_back);
    let Closing { give_to, then } = closing(choice, in_front, at_opening);
    if let Some(window) = give_to {
        bar::hand_foreground(window);
    }
    if let Some(window) = window {
        let _ = window.hide();
    }
    if open.is_some() {
        tell_core(app, None);
    }
    then
}

/// Closes the panel without handing the foreground on when it hangs from the bar of
/// `monitor`, which is hiding (a fullscreen window took the foreground) or going away.
/// Main thread only.
pub fn fold(app: &AppHandle, monitor: &MonitorId) {
    let open = PANELS.with_borrow_mut(|panels| {
        let hangs = panels
            .current()
            .is_some_and(|open| open.monitor == *monitor);
        if hangs {
            panels.close()
        } else {
            None
        }
    });
    if open.is_none() {
        return;
    }
    if let Some(window) = app.get_webview_window(LABEL) {
        let _ = window.hide();
    }
    tell_core(app, None);
}

/// The monitor of the bar the window `label` stands for: a bar's own, or, for the panel
/// window, the one its open panel hangs from. Main thread only.
pub fn monitor_of(label: &str) -> Option<MonitorId> {
    if label != LABEL {
        return bar::monitor_of(label);
    }
    PANELS.with_borrow(|panels| panels.current().map(|open| open.monitor.clone()))
}

/// Tells the core which panel is open, then publishes the snapshot, so that the bars
/// press its button.
fn tell_core(app: &AppHandle, panel: Option<BarPanelView>) {
    app.state::<Shared>().lock().set_bar_panel(panel);
    publish_snapshot_later(app);
}

/// Posts `f` to the main thread.
pub fn later(app: &AppHandle, f: impl FnOnce(&AppHandle) + Send + 'static) {
    windows::later(app, "panel", f);
}
