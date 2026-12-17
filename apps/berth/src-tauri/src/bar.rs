//! The top bar windows: one window per monitor, labelled `bar-<n>`, registered as an app
//! bar that reserves the top of its screen.
//!
//! [`sync_bars`] makes the windows match `Core::bar_layout()`, through the pure
//! [`changes::bar_changes`], and dresses them for the Surface setting ([`glass`]). A bar
//! window is its strip alone: the panels its buttons open are drawn by the panel window
//! ([`crate::panel`]), which hangs from a bar's strip ([`strip_of`]) and decides how it
//! closes with [`closing`]. None decides a placement.
//! Hiding the native taskbar is not this module's business; [`session`] gives the bars'
//! handles, registers them again after Explorer and closes them all at the exit, then
//! closes the dock ([`crate::dock`]), which is no app bar. What the window in front covers
//! or fills is told to the core by [`observe`], and where it stands by [`front_rect`].
//!
//! An [`AppBar`] is neither `Send` nor `Sync` and must stay on its window's thread, the
//! main thread, so the windows live in a thread-local [`Bars`] that only the main thread
//! reaches. Windows delivers app bar notices inside a window procedure, possibly during a
//! call made while that registry is borrowed (`SHAppBarMessage` waits on Explorer and
//! dispatches the messages sent meanwhile), so a notice is posted back to the main thread
//! instead of being handled in place.

mod changes;
pub(crate) mod front_rect;
mod glass;
pub mod hold;
mod observe;
mod panel;
mod session;
mod window;

use std::cell::RefCell;

use berth_core::core::BarPlacement;
use berth_core::layout::{MonitorId, Rect};
use berth_core::settings::Surface;
use berth_shell::{AppBar, AppBarNotice, Edge, WindowHandle};
use tauri::{AppHandle, Manager};

use crate::dock::{PointerMessages, ReportStamp};
use crate::windows::{self, place};
use crate::{log, surface};
use changes::{bar_changes, BarChange};
pub use glass::glass_of;
pub(crate) use observe::{maximized_in_front, observe_foreground};
pub use panel::{closing, give_back_at_opening, glass_change, Choice, Closing};
pub use session::{close_all, reregister_all};
pub(crate) use window::owner;

thread_local! {
    /// The bar windows; main thread only (see the module docs).
    static BARS: RefCell<Bars> = RefCell::default();
}

/// The open bar windows, one per monitor.
#[derive(Default)]
pub struct Bars {
    windows: Vec<BarWindow>,
    /// Number of the last window opened; labels count up because monitor identifiers
    /// are not valid window labels.
    last: u32,
}

/// One monitor's bar.
struct BarWindow {
    label: String,
    handle: WindowHandle,
    appbar: AppBar,
    /// The placement applied last; its `rect` is the one last asked of the system.
    placement: BarPlacement,
    /// What the system granted for `placement.rect`: (x, y, width, height).
    granted: (i32, i32, i32, i32),
    /// The Surface setting the bar follows.
    surface: Surface,
    /// What the window wears behind the strip now, as Windows accepted it.
    glass: Option<surface::Dress>,
    /// Whether Windows refused this bar the accent since the surface last changed.
    accent_refused: bool,
    /// Where the glass state is reported to the bar's view.
    app: AppHandle,
    /// The order of its view's pointer messages ([`pointer_from`]).
    pointer: PointerMessages,
}

impl Bars {
    fn get_mut(&mut self, monitor: &MonitorId) -> Option<&mut BarWindow> {
        self.windows
            .iter_mut()
            .find(|bar| bar.placement.monitor == *monitor)
    }
}

impl BarWindow {
    /// Asks the system for `placement.rect` and puts the window on what it grants.
    fn reserve(&mut self) {
        let wanted = tuple(self.placement.rect);
        self.granted = self.appbar.set_rect(wanted);
        log::line(&format!(
            "bar: {} set_rect {wanted:?} granted {:?}",
            self.label, self.granted
        ));
        place(self.handle, self.granted);
    }
}

/// Opens, moves, hides and closes bar windows so that they match `layout`, dresses them
/// for `surface`, then hands the app bar handles to the guard marker. Main thread only;
/// called by `app::sync_and_publish_later`.
pub fn sync_bars(app: &AppHandle, layout: &[BarPlacement], surface: Surface) {
    let previous: Vec<BarPlacement> =
        BARS.with_borrow(|bars| bars.windows.iter().map(|b| b.placement.clone()).collect());
    for change in bar_changes(&previous, layout) {
        match change {
            BarChange::Create(placement) => create(app, placement, surface),
            BarChange::Close(monitor) => {
                crate::panel::fold(app, &monitor);
                crate::status_tip::fold(app, &monitor);
                close(app, &monitor);
            }
            BarChange::Reserve { monitor, rect } => BARS.with_borrow_mut(|bars| {
                if let Some(bar) = bars.get_mut(&monitor) {
                    bar.placement.rect = rect;
                    bar.reserve();
                }
            }),
            BarChange::Show(monitor) => BARS.with_borrow_mut(|bars| {
                if let Some(bar) = bars.get_mut(&monitor) {
                    berth_shell::show_at(bar.handle, bar.granted);
                }
            }),
            // A fullscreen window now has the foreground: the panel folds without
            // taking it back for the window it was opened over.
            BarChange::Hide(monitor) => {
                crate::panel::fold(app, &monitor);
                crate::status_tip::fold(app, &monitor);
                BARS.with_borrow_mut(|bars| {
                    if let Some(bar) = bars.get_mut(&monitor) {
                        berth_shell::hide(bar.handle);
                    }
                });
            }
        }
    }
    BARS.with_borrow_mut(|bars| {
        for placement in layout {
            if let Some(bar) = bars.get_mut(&placement.monitor) {
                bar.placement = placement.clone();
            }
        }
        for bar in &mut bars.windows {
            bar.follow(surface);
        }
    });
    crate::taskbar::bar_windows_now(session::handles());
}

/// Opens the bar of a new monitor, registers it, reserves its rectangle, dresses it for
/// `surface` and shows it if `placement` is visible.
fn create(app: &AppHandle, placement: BarPlacement, surface: Surface) {
    let number = BARS.with_borrow_mut(|bars| {
        bars.last += 1;
        bars.last
    });
    let label = format!("{}{number}", window::LABEL_PREFIX);
    let handle = match window::create(app, &label, &placement.monitor) {
        Ok(handle) => handle,
        Err(e) => {
            log::line(&format!("bar {label}: {e}"));
            return;
        }
    };
    let notices = app.clone();
    let monitor = placement.monitor.clone();
    let appbar = match AppBar::register(handle, Edge::Top, move |notice| {
        notice_later(&notices, monitor.clone(), notice)
    }) {
        Ok(appbar) => appbar,
        Err(e) => {
            log::line(&format!("bar {label}: {e}"));
            destroy(app, &label);
            return;
        }
    };
    let visible = placement.visible;
    let mut bar = BarWindow {
        label,
        handle,
        appbar,
        placement,
        granted: (0, 0, 0, 0),
        surface,
        glass: None,
        accent_refused: false,
        app: app.clone(),
        pointer: PointerMessages::default(),
    };
    // An opaque bar is left as Tauri made it, unless a theme is forced.
    if let Some(theme) = surface::forced_theme() {
        surface::wear(handle, None, Some(theme));
    }
    bar.dress();
    bar.reserve();
    if visible {
        berth_shell::show_at(handle, bar.granted);
    }
    BARS.with_borrow_mut(|bars| bars.windows.push(bar));
}

/// Dresses the bars' glass again in the forced theme, after the Theme setting changed.
/// Main thread only.
pub fn redress() {
    BARS.with_borrow_mut(|bars| {
        for bar in &mut bars.windows {
            bar.redress();
        }
    });
}

/// Closes the bar of `monitor`: the app bar goes first (`ABM_REMOVE`), then its window.
fn close(app: &AppHandle, monitor: &MonitorId) {
    let bar = BARS.with_borrow_mut(|bars| {
        let at = bars
            .windows
            .iter()
            .position(|bar| bar.placement.monitor == *monitor)?;
        Some(bars.windows.remove(at))
    });
    if let Some(bar) = bar {
        let label = bar.label.clone();
        drop(bar);
        destroy(app, &label);
    }
}

fn destroy(app: &AppHandle, label: &str) {
    if let Some(window) = app.get_webview_window(label) {
        let _ = window.destroy();
    }
}

/// The monitor of bar window `label`; `None` for any other window. Main thread only.
pub fn monitor_of(label: &str) -> Option<MonitorId> {
    BARS.with_borrow(|bars| {
        bars.windows
            .iter()
            .find(|bar| bar.label == label)
            .map(|bar| bar.placement.monitor.clone())
    })
}

/// The monitor of bar window `label`, when the pointer message it stamped `stamp` counts:
/// `None` for another window, or for a message that comes before the last taken from that
/// bar (async commands reach the main thread in no set order, see `dock/report.rs`). Main
/// thread only.
pub fn pointer_from(label: &str, stamp: ReportStamp) -> Option<MonitorId> {
    BARS.with_borrow_mut(|bars| {
        let bar = bars.windows.iter_mut().find(|bar| bar.label == label)?;
        bar.pointer
            .take(stamp)
            .then(|| bar.placement.monitor.clone())
    })
}

/// The label of the bar window of `monitor`, if it has one. Main thread only.
pub fn label_of(monitor: &MonitorId) -> Option<String> {
    BARS.with_borrow(|bars| {
        bars.windows
            .iter()
            .find(|bar| bar.placement.monitor == *monitor)
            .map(|bar| bar.label.clone())
    })
}

/// Whether `window` is one of the bar windows. Main thread only.
pub fn is_bar(window: WindowHandle) -> bool {
    BARS.with_borrow(|bars| bars.windows.iter().any(|bar| bar.handle == window))
}

/// A bar's strip, as the panel window hangs from it.
pub struct Strip {
    /// The bar window.
    pub handle: WindowHandle,
    /// The strip's rectangle, as the system granted it: (x, y, width, height) in
    /// physical pixels.
    pub rect: (i32, i32, i32, i32),
    /// Whether the bar is shown.
    pub visible: bool,
}

/// The strip of the bar of `monitor`, if it has one. Main thread only.
pub fn strip_of(monitor: &MonitorId) -> Option<Strip> {
    BARS.with_borrow(|bars| {
        bars.windows
            .iter()
            .find(|bar| bar.placement.monitor == *monitor)
            .map(|bar| Strip {
                handle: bar.handle,
                rect: bar.granted,
                visible: bar.placement.visible,
            })
    })
}

/// Posts the handling of an app bar notice for the bar of `monitor` to the main thread.
fn notice_later(app: &AppHandle, monitor: MonitorId, notice: AppBarNotice) {
    later(app, move |app| match notice {
        AppBarNotice::PosChanged => BARS.with_borrow_mut(|bars| {
            if let Some(bar) = bars.get_mut(&monitor) {
                bar.reserve();
            }
        }),
        AppBarNotice::FullscreenApp { .. } => observe_foreground(app),
    });
}

/// Runs `f` on the main thread.
pub fn later(app: &AppHandle, f: impl FnOnce(&AppHandle) + Send + 'static) {
    windows::later(app, "bar", f);
}

fn tuple(rect: Rect) -> (i32, i32, i32, i32) {
    (rect.x, rect.y, rect.w, rect.h)
}
