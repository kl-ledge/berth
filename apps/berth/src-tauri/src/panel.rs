//! The bar's panel window: one `panel` window for every bar, which shows the panels of
//! the top bar (the Berth menu, the application's menus, « Fenêtre », « Aide », the
//! notification area's list, the control center, the clock's panel, the menu of a bar
//! widget, the bar editor's drawer) as a card of its own, dressed for the Surface setting
//! like the menus ([`crate::popup`]). The bar keeps its strip, and its glass, meanwhile.
//!
//! A bar button opens it ([`open`]): Rust records the opening ([`opening`]) and tells the
//! view what to draw ([`PANEL_EVENT`]); the view draws it, then asks to be shown with its
//! card's size ([`show`]), and the window goes under the bar's strip at the button
//! ([`place`]; the bar editor's drawer goes centred under the bar instead,
//! `place::drawer_rect`). Another target while one is open replaces it; the shown one
//! asked again closes. Closing ([`close`]) hands the foreground on as decided by
//! [`crate::bar::closing`]. A shown panel also closes when the foreground goes to another
//! window than itself or a bar ([`foreground_changed`]), even one Windows never let take
//! the foreground; a tray menu opened from its list holds it ([`crate::bar::hold`]).
//! ← and → in a menu are relayed to the bar ([`walk`]), which opens the neighbouring one.
//! The snapshot tells the bars which panel is open (`bar.panel`), for their pressed
//! buttons. The window functions run on the main thread; commands post them.

mod opening;
mod place;
mod window;

use std::cell::RefCell;

use berth_core::bar::{BarPanelView, PanelTarget};
use berth_core::layout::MonitorId;
use berth_shell::WindowHandle;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

use crate::app::{publish_snapshot_later, Shared};
use crate::bar::{self, closing, hold, Choice, Closing};
use crate::foreground::AppAction;
use crate::menu::CardSize;
use crate::{log, popup, windows};
use opening::{
    at_opening, dismisses, focus_loss_closes, outdated, toggles, Front, Panels, Show, Walk,
};

/// The panel window's label; the capability `panel` names it.
pub const LABEL: &str = "panel";

/// Event that tells the panel view what to draw; its payload is a `PanelOpening`.
pub const PANEL_EVENT: &str = "berth://panel";

/// Event that tells the panel view Rust closed the panel, so that it takes the panel off
/// too; its payload is the closed opening's count.
pub const PANEL_CLOSED_EVENT: &str = "berth://panel-closed";

/// Event that tells the bar under the panel to open its menu before or after the open
/// one; its payload is a [`Walk`].
pub const PANEL_WALK_EVENT: &str = "bar-panel-walk";

thread_local! {
    /// The panel's openings; main thread only.
    static PANELS: RefCell<Panels> = RefCell::default();
}

/// Opens the panel on `target`, hanging from the bar of `monitor`, its card's left edge
/// `anchor_x` logical pixels from the bar's left edge, its first item focused when
/// `focus_first`, replacing the one open. The same panel, already shown, closes instead
/// ([`toggles`]). A hidden bar, or none, opens nothing. Creates the window the first
/// time; a panel already shown stays until the view has drawn the new target and asks to
/// be shown for it. Main thread only.
pub fn open(
    app: &AppHandle,
    monitor: MonitorId,
    target: PanelTarget,
    anchor_x: f64,
    focus_first: bool,
) {
    let Some(strip) = bar::strip_of(&monitor).filter(|strip| strip.visible) else {
        return;
    };
    let window = app.get_webview_window(LABEL);
    let again = PANELS.with_borrow(|panels| {
        toggles(
            panels.current(),
            &monitor,
            &target,
            window.as_ref().is_some_and(shown),
        )
    });
    if again {
        close(app, Choice::Dismiss);
        return;
    }
    let panel = window
        .as_ref()
        .and_then(|window| windows::native_handle(window).ok());
    let give_back = at_opening(berth_shell::foreground_window(), strip.handle, panel);
    let pointer = Some(berth_shell::cursor_position());
    let opening = PANELS.with_borrow_mut(|panels| {
        panels.open(
            monitor.clone(),
            target.clone(),
            anchor_x,
            pointer,
            focus_first,
            give_back,
        )
    });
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
/// so that losing it closes the panel), its card growing from the click that opened it
/// ([`place::origin_anchor`]); for an older one, sends the latest again. When
/// its bar is gone or hidden, its screen unknown or the window unreachable, the panel
/// folds instead, so that its bar's button is not left pressed. Main thread only.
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
        fold(app, &open.monitor);
        return;
    };
    let monitors = berth_shell::monitors();
    let Some(monitor) = monitors.iter().find(|m| m.id == open.monitor.0) else {
        fold(app, &open.monitor);
        return;
    };
    let handle = match windows::native_handle(&window) {
        Ok(handle) => handle,
        Err(e) => {
            log::line(&format!("panel: {e}"));
            fold(app, &open.monitor);
            return;
        }
    };
    let (x, y, _, height) = strip.rect;
    let glass = popup::glass_on(LABEL);
    let anchor = (x + (open.anchor_x * monitor.dpi_scale).round() as i32, y);
    // The bar editor hangs centred under its bar, whatever button asked; the others hang at
    // the button, their card growing from the click.
    let (rect, origin) = if open.target == PanelTarget::BarEdit {
        let rect = place::drawer_rect(strip.rect, card.clamped(), glass, monitor);
        (rect, place::drawer_anchor(strip.rect, rect))
    } else {
        let rect = place::panel_rect(anchor, card.clamped(), glass, monitor, height);
        (
            rect,
            place::origin_anchor(open.pointer, strip.rect, anchor.0),
        )
    };
    windows::place(handle, rect);
    let _ = window.show();
    // The click that opened the panel went to this process, which may therefore set the
    // foreground (see `give_foreground`).
    berth_shell::give_foreground(handle);
    popup::shown(app, LABEL, Some(open.count), origin, rect);
}

/// Closes the panel for `choice` (see [`closing`]): gives the foreground where the choice
/// wants it while the panel still holds it, has the window leave ([`popup::leave`]), and
/// returns the action to run next, which may block, off the main thread. A choice made
/// while the panel was already closed still gives its window the foreground and returns
/// its action. Main thread only.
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
        hand_foreground(window);
    }
    popup::leave(app, LABEL);
    if let Some(open) = open {
        closed(app, open.count);
    }
    then
}

/// Closes the panel as the view asked for opening number `count` ([`close`]), unless
/// another opening is in progress by then ([`outdated`]): a late close never takes a newer
/// panel. Without a count (a bar's close), closes whatever is open. Main thread only.
pub fn close_from(app: &AppHandle, choice: Choice, count: Option<u32>) -> Option<AppAction> {
    if PANELS.with_borrow(|panels| outdated(panels.current(), count)) {
        return None;
    }
    close(app, choice)
}

/// Closes the panel without handing the foreground on when it hangs from the bar of
/// `monitor`: that bar is hiding (a fullscreen window took the foreground) or going away,
/// or the panel cannot be shown under it, or a tray menu ended without giving it the
/// foreground back. Main thread only.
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
    let Some(open) = open else {
        return;
    };
    popup::leave(app, LABEL);
    closed(app, open.count);
}

/// Tells the core and the view that opening number `count` closed: the bars release
/// their pressed button, and the view takes the panel off, so that the hidden window runs
/// nothing (the clock's ticking, a resize, a stale close).
fn closed(app: &AppHandle, count: u32) {
    tell_core(app, None);
    if let Err(e) = app.emit_to(LABEL, PANEL_CLOSED_EVENT, count) {
        log::line(&format!("panel: {e}"));
    }
}

/// Closes the shown panel when the foreground has gone to another window than itself or
/// a bar, unless a tray menu holds it ([`dismisses`]): the foreground stays where it went.
/// Reads the window in front now, not the one an event named, which may be stale by the
/// time this runs. Main thread only.
pub fn foreground_changed(app: &AppHandle) {
    let Some(window) = app.get_webview_window(LABEL) else {
        return;
    };
    if dismisses(shown(&window), front(&window), hold::holding(app)) {
        close(app, Choice::Dismiss);
    }
}

/// Closes the shown panel that lost the focus, unless the foreground went to a bar or
/// back to the panel, or a tray menu holds it ([`focus_loss_closes`]). Main thread only.
pub fn focus_lost(app: &AppHandle) {
    let Some(window) = app.get_webview_window(LABEL) else {
        return;
    };
    if shown(&window) && focus_loss_closes(front(&window), hold::holding(app)) {
        close(app, Choice::Dismiss);
    }
}

/// What has the foreground now, as the panel `window` sees it; `None` when no window has it.
fn front(window: &WebviewWindow) -> Option<Front> {
    let panel = windows::native_handle(window).ok();
    berth_shell::foreground_window().map(|front| {
        if Some(front) == panel {
            Front::Panel
        } else if bar::is_bar(front) {
            Front::Bar
        } else {
            Front::Other
        }
    })
}

/// Ends a tray menu's hold: a shown panel without the foreground takes it back when
/// Windows allows it, else it folds, the foreground left where it is. Main thread only.
pub fn reclaim(app: &AppHandle) {
    let Some(window) = app.get_webview_window(LABEL) else {
        return;
    };
    let Ok(handle) = windows::native_handle(&window) else {
        return;
    };
    if !shown(&window)
        || berth_shell::foreground_window() == Some(handle)
        || berth_shell::give_foreground(handle)
    {
        return;
    }
    let Some(monitor) = PANELS.with_borrow(|panels| panels.current().map(|o| o.monitor.clone()))
    else {
        return;
    };
    log::line("panel: folded after a tray menu");
    fold(app, &monitor);
}

/// Tells the bar under the open panel to open its menu `step` away from the open one
/// (`1`: →, `-1`: ←). Nothing when no panel is open or its bar is gone. Main thread only.
pub fn walk(app: &AppHandle, step: i8) {
    let Some((monitor, target)) = PANELS.with_borrow(|panels| {
        panels
            .current()
            .map(|o| (o.monitor.clone(), o.target.clone()))
    }) else {
        return;
    };
    let Some(label) = bar::label_of(&monitor) else {
        return;
    };
    if let Err(e) = app.emit_to(label.as_str(), PANEL_WALK_EVENT, Walk { target, step }) {
        log::line(&format!("panel: {e}"));
    }
}

/// Gives the foreground to `window` as a closing panel does: a Berth window (Réglages)
/// only if it is still alive and shown, which `give_foreground` checks; another one is
/// activated, restored first when minimized.
fn hand_foreground(window: WindowHandle) {
    if berth_shell::is_own_window(window) {
        berth_shell::give_foreground(window);
    } else {
        berth_shell::activate(window);
    }
}

/// Whether the panel window is on screen and staying: a panel playing its exit neither
/// toggles, nor is dismissed again, nor takes the foreground back.
fn shown(window: &WebviewWindow) -> bool {
    window.is_visible().unwrap_or(false) && !popup::leaving(LABEL)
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
/// press its button. The status bubble closes and stays closed while one is
/// ([`crate::status_tip::block`]).
fn tell_core(app: &AppHandle, panel: Option<BarPanelView>) {
    let open = panel.is_some();
    app.state::<Shared>().lock().set_bar_panel(panel);
    crate::status_tip::block(app, open);
    publish_snapshot_later(app);
}

/// Posts `f` to the main thread.
pub fn later(app: &AppHandle, f: impl FnOnce(&AppHandle) + Send + 'static) {
    windows::later(app, "panel", f);
}
