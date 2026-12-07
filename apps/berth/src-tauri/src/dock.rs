//! The dock window: one window labelled `dock` on the primary monitor, registered as an
//! app bar that reserves the bottom strip of that screen.
//!
//! [`sync_dock`] makes the window match `Core::dock_layout()`, through the pure
//! [`changes::dock_changes`]. The window stays on its hover rectangle, at rest and
//! while the pointer is on the shell, so the top edge never moves. While the cursor
//! is off the shell the window lets clicks through ([`mod@pointer`]). The guard marker,
//! the registration after an Explorer restart and the closing at the exit go through
//! [`crate::bar`]'s session, which lists the dock after the bars. The running applications,
//! their icons and what the dock does to them are in [`running`].
//!
//! The strip is reserved with `AppBar::reserve`, which leaves the window alone: the
//! window is narrower than the strip and is placed apart from it with `AppBar::place`,
//! which keeps every later move of the window on that origin, as for the bars.
//!
//! Under a glass surface a plate carries the acrylic behind the shell ([`glass`]).
//!
//! Like the bars, an [`AppBar`] must stay on the main thread, so the window lives in a
//! thread-local that only the main thread reaches, and app bar notices are posted back
//! to the main thread instead of being handled in place (see [`crate::bar`]).

mod accent;
mod changes;
mod glass;
mod pointer;
mod report;
pub mod running;
mod window;

use std::cell::RefCell;

use berth_core::core::DockPlacement;
use berth_core::layout::Rect;
use berth_core::settings::Surface;
use berth_shell::{AppBar, AppBarNotice, Edge, WindowHandle};
use tauri::{AppHandle, Emitter, Manager};

use crate::bar;
use crate::log;
pub use changes::marker_windows;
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
    appbar: AppBar,
    /// The placement applied last.
    placement: DockPlacement,
    /// The glass plate behind the shell; dropped after the app bar.
    glass: DockGlass,
}

impl DockWindow {
    /// Asks the system for the placement's strip, without moving the window.
    fn reserve(&self) {
        let wanted = tuple(self.placement.reserve);
        let granted = self.appbar.reserve(wanted);
        log::line(&format!("dock: reserve {wanted:?} granted {granted:?}"));
    }

    /// The rectangle the window stands on: always its hover rectangle.
    fn target(&self) -> Rect {
        self.placement.hover_rect
    }
}

/// Opens, moves, shows and hides the dock window so that it matches `placement`, dresses
/// it for `surface` (its plate follows), then hands the app bar handles to the guard
/// marker. Main thread only; called by `app::sync_and_publish_later`.
pub fn sync_dock(app: &AppHandle, placement: &DockPlacement, surface: Surface) {
    let previous = DOCK.with_borrow(|dock| dock.as_ref().map(|dock| dock.placement.clone()));
    let changes = dock_changes(previous.as_ref(), placement);
    with_dock(|dock| dock.placement = placement.clone());
    for change in changes {
        match change {
            DockChange::Create => create(app, placement.clone()),
            DockChange::Reserve(_) => with_dock(|dock| dock.reserve()),
            DockChange::Place(rect) => with_dock(|dock| dock.appbar.place(tuple(rect))),
            DockChange::Show(rect) => with_dock(|dock| {
                berth_shell::show(dock.handle);
                dock.appbar.place(tuple(rect));
            }),
            DockChange::Hide => with_dock(|dock| berth_shell::hide(dock.handle)),
        }
    }
    with_dock(|dock| dock.follow(app, surface));
    pointer::apply(app);
    crate::taskbar::bar_windows_now(bar::handles());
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

/// The dock window's handle, while it is open and registered.
pub fn handle() -> Option<WindowHandle> {
    DOCK.with_borrow(|dock| dock.as_ref().map(|dock| dock.handle))
}

/// Registers the dock again (`ABM_REMOVE` then `ABM_NEW`) and asks for its strip again:
/// a restarted Explorer has forgotten every app bar. Main thread only.
pub fn reregister() {
    with_dock(|dock| match dock.appbar.reregister() {
        Ok(()) => dock.reserve(),
        Err(e) => log::line(&format!("dock: reregister: {e}")),
    });
}

/// Closes the dock: the app bar goes first (`ABM_REMOVE`), then its window. Main thread
/// only.
pub fn close(app: &AppHandle) {
    if let Some(dock) = DOCK.with_borrow_mut(Option::take) {
        drop(dock);
        destroy(app);
    }
    // With no dock, the watch stops posting.
    pointer::apply(app);
}

/// Opens the dock window and registers it on the bottom edge; the changes that follow
/// [`DockChange::Create`] reserve, place and show it.
fn create(app: &AppHandle, placement: DockPlacement) {
    let handle = match window::create(app) {
        Ok(handle) => handle,
        Err(e) => {
            log::line(&format!("dock: {e}"));
            return;
        }
    };
    let notices = app.clone();
    let appbar = match AppBar::register(handle, Edge::Bottom, move |notice| {
        notice_later(&notices, notice)
    }) {
        Ok(appbar) => appbar,
        Err(e) => {
            log::line(&format!("dock: {e}"));
            destroy(app);
            return;
        }
    };
    // Clickable until the view reports its shell (`pointer::click_through`).
    DOCK.with_borrow_mut(|dock| {
        *dock = Some(DockWindow {
            handle,
            appbar,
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

/// Posts the handling of an app bar notice to the main thread.
fn notice_later(app: &AppHandle, notice: AppBarNotice) {
    bar::later(app, move |app| match notice {
        AppBarNotice::PosChanged => with_dock(|dock| dock.reserve()),
        AppBarNotice::FullscreenApp { .. } => bar::observe_foreground(app),
    });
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
