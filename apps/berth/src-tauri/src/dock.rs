//! The dock window: one window labelled `dock` on the primary monitor, always on top,
//! that reserves no strip.
//!
//! [`sync_dock`] makes the window match `Core::dock_layout()`, through the pure
//! [`changes::dock_changes`]. The window stays on its hover rectangle, at rest and
//! while the pointer is on the shell, so the top edge never moves. While the cursor
//! is off the shell the window lets clicks through ([`mod@pointer`]). The closing at the
//! exit goes through [`crate::bar`]'s session, after the bars. The running applications,
//! their icons and what the dock does to them are in [`running`].
//!
//! The dock is no app bar: a maximized window reaches the bottom of the screen and the
//! dock steps aside for it, until the pointer touches the bottom edge or the window no
//! longer leads ([`mod@pointer`]). ADR 0011 gives the reason; it replaces the « App bar of
//! the bottom edge » part of ADR 0007. So the window is placed by `SetWindowPos` like a
//! tile, is not in the guard marker and is not registered again after Explorer restarts.
//! The free zone and the tile grids stop above its strip by themselves
//! (`berth_core::placement::free_zone`). The notice that a fullscreen window opened
//! comes from the bars' app bars.
//!
//! Under a glass surface a plate carries the acrylic behind the shell ([`glass`]). Hiding
//! and coming back slide the window and its plate down and up together ([`slide`]).
//!
//! The window lives in a thread-local that only the main thread reaches, like the bars,
//! since the main thread owns it.

mod accent;
mod changes;
mod glass;
mod pointer;
mod report;
pub mod running;
mod slide;
mod window;

use std::cell::RefCell;
use std::time::Instant;

use berth_core::core::DockPlacement;
use berth_core::dock::Slide;
use berth_core::layout::Rect;
use berth_core::settings::Surface;
use berth_shell::WindowHandle;
use tauri::{AppHandle, Emitter, Manager};

use crate::log;
use crate::windows::place;
use changes::{dock_changes, DockChange};
use glass::DockGlass;
pub use glass::{glass_on, retheme, set_shell, ShellRect};
pub use report::ReportStamp;

thread_local! {
    /// The dock window once opened; main thread only (see the module docs).
    static DOCK: RefCell<Option<DockWindow>> = RefCell::default();
}

/// The open dock window.
struct DockWindow {
    handle: WindowHandle,
    /// The placement applied last.
    placement: DockPlacement,
    /// The glass plate behind the shell.
    glass: DockGlass,
    /// How far the dock stands between shown and hidden ([`slide`]).
    slide: Slide,
    /// When the slide last stepped; `None` while it stands still.
    clock: Option<Instant>,
}

/// Opens, moves, shows and hides the dock window so that it matches `placement`, dresses
/// it for `surface` (its plate follows), then checks the cursor against it. Main thread
/// only; called by `app::sync_and_publish_later`.
///
/// The window is moved twice ([`place`]): the primary monitor may change to one of
/// another scale, and the move onto it makes the window library keep the window's
/// logical size.
pub fn sync_dock(app: &AppHandle, placement: &DockPlacement, surface: Surface) {
    let previous = DOCK.with_borrow(|dock| dock.as_ref().map(|dock| dock.placement.clone()));
    let changes = dock_changes(previous.as_ref(), placement);
    with_dock(|dock| dock.placement = placement.clone());
    for change in changes {
        match change {
            DockChange::Create => create(app, placement.clone()),
            DockChange::Place(_) => with_dock(|dock| place(dock.handle, tuple(dock.at()))),
            DockChange::Show => with_dock(|dock| dock.show(app, slide::animate())),
            DockChange::Hide => with_dock(|dock| dock.hide(app, slide::animate())),
        }
    }
    with_dock(|dock| dock.follow(app, surface));
    pointer::apply(app);
}

/// Event that tells the dock view a menu is shown (`true`) or hidden (`false`).
///
/// The name pill stays up on hover, and the pointer is still over the icon while
/// the menu covers it, so the view hides the pill for as long as this says the
/// menu is open. Only a dock menu sends `true`.
pub const DOCK_MENU_EVENT: &str = "dock-menu";

/// Tells the dock view whether `open` (a dock menu is shown).
pub fn menu_open(app: &AppHandle, open: bool) {
    if let Err(e) = app.emit_to(window::LABEL, DOCK_MENU_EVENT, open) {
        log::line(&format!("dock menu: {e}"));
    }
}

/// Closes the dock window. Main thread only.
pub fn close(app: &AppHandle) {
    slide::stop();
    if let Some(dock) = DOCK.with_borrow_mut(Option::take) {
        drop(dock);
        destroy(app);
    }
    // With no dock, the watch stops posting.
    pointer::apply(app);
}

/// Opens the dock window; the changes that follow [`DockChange::Create`] place and show
/// it.
fn create(app: &AppHandle, placement: DockPlacement) {
    let handle = match window::create(app) {
        Ok(handle) => handle,
        Err(e) => {
            log::line(&format!("dock: {e}"));
            return;
        }
    };
    // Clickable until the view reports its shell (`pointer::click_through`).
    DOCK.with_borrow_mut(|dock| {
        *dock = Some(DockWindow {
            handle,
            slide: Slide::settled(!placement.visible),
            clock: None,
            placement,
            glass: DockGlass::default(),
        });
    });
    pointer::start(app.clone());
}

fn destroy(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(window::LABEL) {
        let _ = window.destroy();
    }
}

/// Runs `f` on the dock window, if it is open.
fn with_dock(f: impl FnOnce(&mut DockWindow)) {
    DOCK.with_borrow_mut(|dock| {
        if let Some(dock) = dock {
            f(dock);
        }
    });
}

fn tuple(rect: Rect) -> (i32, i32, i32, i32) {
    (rect.x, rect.y, rect.w, rect.h)
}
