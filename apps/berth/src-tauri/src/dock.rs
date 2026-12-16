//! The dock windows: one window labelled `dock-<n>` per monitor that has a dock (the
//! primary alone, or every monitor, as the setting `dockScreens` asks), always on top,
//! that reserves no strip. Every dock shows the same apps.
//!
//! [`sync_docks`] makes the windows match `Core::dock_layouts()`, through the pure
//! [`changes::dock_changes`] for each monitor and [`changes::closed`] for the monitors
//! that lost their dock. Each window stays on its hover rectangle, at rest and
//! while the pointer is on the shell, so the top edge never moves. While the cursor
//! is off a dock's shell its window lets clicks through ([`mod@pointer`]). The closing at
//! the exit goes through [`crate::bar`]'s session, after the bars. The running
//! applications, their icons and what the dock does to them are in [`running`].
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
//! The windows live in a thread-local that only the main thread reaches, like the bars,
//! since the main thread owns them.

mod accent;
mod changes;
mod glass;
pub mod min_rect;
mod pointer;
mod report;
pub mod running;
mod slide;
mod window;

use std::cell::RefCell;
use std::time::Instant;

use berth_core::core::DockPlacement;
use berth_core::dock::Slide;
use berth_core::layout::{MonitorId, Rect};
use berth_core::settings::{Motion, Surface};
use berth_shell::WindowHandle;
use tauri::{AppHandle, Emitter, Manager};

use crate::log;
use crate::preview::{self, content};
use crate::windows::place;
use changes::{dock_changes, DockChange};
use glass::DockGlass;
pub use glass::{glass_on, retheme, set_shell, ShellRect};
pub(crate) use pointer::cursor_on_shell;
use report::PointerMessages;
pub use report::ReportStamp;

thread_local! {
    /// The open dock windows; main thread only (see the module docs).
    static DOCKS: RefCell<Docks> = RefCell::default();
}

/// The open dock windows, one per monitor that has a dock.
#[derive(Default)]
struct Docks {
    windows: Vec<DockWindow>,
    /// Number of the last window opened; labels count up because monitor identifiers
    /// are not valid window labels.
    last: u32,
}

/// One monitor's dock window.
struct DockWindow {
    /// The window's label, `dock-<n>`.
    label: String,
    handle: WindowHandle,
    /// The placement applied last.
    placement: DockPlacement,
    /// The glass plate behind the shell.
    glass: DockGlass,
    /// How far the dock stands between shown and hidden ([`slide`]).
    slide: Slide,
    /// When the slide last stepped; `None` while it stands still.
    clock: Option<Instant>,
    /// The order of its view's pointer messages.
    pointer: PointerMessages,
}

/// Opens, moves, shows, hides and closes the dock windows so that they match `layout`,
/// one per monitor that has a dock, dresses them for `surface` (their plates follow),
/// then checks the cursor against them and refreshes the minimize table
/// ([`min_rect::refresh`]). Main thread only; called by
/// `app::sync_and_publish_later`.
///
/// A window is moved twice ([`place`]): its monitor may change scale, and the move onto
/// it makes the window library keep the window's logical size.
pub fn sync_docks(app: &AppHandle, layout: &[DockPlacement], surface: Surface, motion: Motion) {
    let previous: Vec<MonitorId> = DOCKS.with_borrow(|docks| {
        docks
            .windows
            .iter()
            .map(|dock| dock.placement.monitor.clone())
            .collect()
    });
    for monitor in changes::closed(&previous, layout) {
        close_one(app, &monitor);
    }
    for placement in layout {
        sync_one(app, placement, motion);
    }
    with_docks(|dock| dock.follow(app, surface));
    // A dock moved with its screen or its scale: its plate at rest moved with it.
    glass::report_plates(app);
    pointer::apply(app);
    // The docks, their icons and the motion setting as they stand now, for the shell
    // hook's minimize answer. No lock of the app is held here.
    min_rect::refresh(app);
}

/// Brings the dock window of `placement`'s monitor in line with it, opening it first if
/// the monitor has none yet.
fn sync_one(app: &AppHandle, placement: &DockPlacement, motion: Motion) {
    let monitor = &placement.monitor;
    let previous = DOCKS.with_borrow(|docks| docks.get(monitor).map(|d| d.placement.clone()));
    let changes = dock_changes(previous.as_ref(), placement);
    with_dock(monitor, |dock| dock.placement = placement.clone());
    // The panel stands above an icon: it goes with the dock, and does not follow it.
    if changes
        .iter()
        .any(|c| matches!(c, DockChange::Hide | DockChange::Place(_)))
    {
        preview::dismiss_on(app, monitor);
    }
    for change in changes {
        match change {
            DockChange::Create => create(app, placement.clone()),
            DockChange::Place(_) => with_dock(monitor, |dock| place(dock.handle, tuple(dock.at()))),
            DockChange::Show => with_dock(monitor, |dock| dock.show(app, slide::animate(motion))),
            DockChange::Hide => with_dock(monitor, |dock| dock.hide(app, slide::animate(motion))),
        }
    }
}

/// Event that tells the dock view a menu is shown (`true`) or hidden (`false`).
///
/// The name pill stays up on hover, and the pointer is still over the icon while
/// the menu covers it, so the view hides the pill for as long as this says the
/// menu is open. Only a dock menu sends `true`.
pub const DOCK_MENU_EVENT: &str = "dock-menu";

/// Event that tells the dock view the preview panel is shown (`true`) or hidden (`false`):
/// it stands where the name pill does.
pub const DOCK_PREVIEW_EVENT: &str = "dock-preview";

/// Tells every dock view whether `open` (a dock menu is shown), keeps the preview panel
/// closed meanwhile, and holds a revealed dock under the menu (`pointer::hold_for_menu`).
/// Only the dock under the pointer shows a name pill, the others ignore it. Main thread only.
pub fn menu_open(app: &AppHandle, open: bool) {
    preview::block(app, open);
    tell(app, DOCK_MENU_EVENT, open);
    pointer::hold_for_menu(app, open);
}

/// Tells every dock view whether the preview panel is shown.
pub fn preview_open(app: &AppHandle, open: bool) {
    tell(app, DOCK_PREVIEW_EVENT, open);
}

/// Sends `event` with `on` to every dock view.
fn tell(app: &AppHandle, event: &str, on: bool) {
    for label in labels() {
        if let Err(e) = app.emit_to(label.as_str(), event, on) {
            log::line(&format!("{event}: {e}"));
        }
    }
}

/// The dock view `label` reports the app under the pointer, `None` between two icons, in a
/// message stamped `stamp`: one sent before the last taken from that dock is dropped. It
/// counts only with the cursor on that dock's shell now ([`content::accepted`]), and while
/// the dock is asked to be shown: one held on its way out would get a panel that the cursor
/// watch, asleep with every dock hidden, never closes. Main thread only.
pub fn hover(app: &AppHandle, label: &str, hover: Option<content::Hover>, stamp: ReportStamp) {
    let cursor = berth_shell::cursor_position();
    let read = DOCKS.with_borrow_mut(|docks| {
        let dock = docks.sender(label, stamp)?;
        let monitor = dock.placement.monitor.clone();
        let scale = dock.scale(app);
        let shell = dock.shell_screen(scale).filter(|_| dock.placement.visible);
        let target = content::accepted(hover, cursor, shell).map(|hover| preview::Target {
            key: hover.key,
            monitor: monitor.clone(),
            center_x: dock.at().x + (hover.center * scale).round() as i32,
        });
        Some((monitor, target))
    });
    if let Some((monitor, target)) = read {
        preview::hover(app, &monitor, target);
    }
}

/// The dock view `label` asks to close the preview panel, in a message stamped `stamp` that
/// counts among its hovers: one sent before it no longer brings the panel back. Main thread
/// only.
pub fn dismiss_preview(app: &AppHandle, label: &str, stamp: ReportStamp) {
    let counts = DOCKS.with_borrow_mut(|docks| docks.sender(label, stamp).is_some());
    if counts {
        preview::dismiss(app);
    }
}

/// Checks the cursor against the docks and the preview panel ([`mod@pointer`]), after the
/// panel changed under a still cursor. Main thread only.
pub fn check_cursor(app: &AppHandle) {
    pointer::apply(app);
}

/// Closes the preview panel and every dock window. Main thread only.
pub fn close(app: &AppHandle) {
    slide::stop();
    preview::destroy(app);
    let closed = DOCKS.with_borrow_mut(|docks| std::mem::take(&mut docks.windows));
    for dock in closed {
        let label = dock.label.clone();
        drop(dock);
        destroy(app, &label);
    }
    // With no dock, the watch stops posting.
    pointer::apply(app);
}

/// Closes the dock window of `monitor`, its plate with it.
fn close_one(app: &AppHandle, monitor: &MonitorId) {
    preview::dismiss_on(app, monitor);
    let closed = DOCKS.with_borrow_mut(|docks| {
        let at = docks
            .windows
            .iter()
            .position(|dock| &dock.placement.monitor == monitor)?;
        Some(docks.windows.remove(at))
    });
    if let Some(dock) = closed {
        let label = dock.label.clone();
        drop(dock);
        destroy(app, &label);
    }
}

/// Opens the dock window of `placement`'s monitor; the changes that follow
/// [`DockChange::Create`] place and show it.
fn create(app: &AppHandle, placement: DockPlacement) {
    let number = DOCKS.with_borrow_mut(|docks| {
        docks.last += 1;
        docks.last
    });
    let label = format!("{}{number}", window::LABEL_PREFIX);
    let handle = match window::create(app, &label) {
        Ok(handle) => handle,
        Err(e) => {
            log::line(&format!("dock {label}: {e}"));
            return;
        }
    };
    // Clickable until the view reports its shell (`pointer::click_through`).
    DOCKS.with_borrow_mut(|docks| {
        docks.windows.push(DockWindow {
            label,
            handle,
            slide: Slide::settled(!placement.visible),
            clock: None,
            pointer: PointerMessages::default(),
            placement,
            glass: DockGlass::default(),
        });
    });
    pointer::start(app.clone());
}

fn destroy(app: &AppHandle, label: &str) {
    if let Some(window) = app.get_webview_window(label) {
        let _ = window.destroy();
    }
}

impl Docks {
    fn get(&self, monitor: &MonitorId) -> Option<&DockWindow> {
        self.windows
            .iter()
            .find(|dock| &dock.placement.monitor == monitor)
    }

    fn get_mut(&mut self, monitor: &MonitorId) -> Option<&mut DockWindow> {
        self.windows
            .iter_mut()
            .find(|dock| &dock.placement.monitor == monitor)
    }

    fn by_label(&mut self, label: &str) -> Option<&mut DockWindow> {
        self.windows.iter_mut().find(|dock| dock.label == label)
    }

    /// The dock `label` that sent a pointer message stamped `stamp`, when it counts: `None`
    /// for one that comes before the last taken from that dock.
    fn sender(&mut self, label: &str, stamp: ReportStamp) -> Option<&mut DockWindow> {
        let dock = self.by_label(label)?;
        dock.pointer.take(stamp).then_some(dock)
    }
}

/// The labels of the open dock windows.
fn labels() -> Vec<String> {
    DOCKS.with_borrow(|docks| docks.windows.iter().map(|d| d.label.clone()).collect())
}

/// Runs `f` on the dock window of `monitor`, if it is open.
fn with_dock(monitor: &MonitorId, f: impl FnOnce(&mut DockWindow)) {
    DOCKS.with_borrow_mut(|docks| {
        if let Some(dock) = docks.get_mut(monitor) {
            f(dock);
        }
    });
}

/// Runs `f` on every open dock window.
fn with_docks(f: impl FnMut(&mut DockWindow)) {
    DOCKS.with_borrow_mut(|docks| docks.windows.iter_mut().for_each(f));
}

fn tuple(rect: Rect) -> (i32, i32, i32, i32) {
    (rect.x, rect.y, rect.w, rect.h)
}
