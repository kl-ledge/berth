//! The docks' glass, one plate per dock window. A dock window is wider and taller than its shell (room for the
//! magnified icons and their names), and DWM frosts a whole window rectangle (ADR 0004),
//! so the dock window never wears the acrylic. Under a glass surface an empty plate
//! ([`berth_shell::Plate`]) wears it instead, with DWM's round corners, on the shell's
//! rectangle as the view reports it, just under the dock window in the z-order (ADR 0007).
//! The view reports that rectangle under every surface, as the cursor watch needs it too;
//! only [`DockWindow::fit`] cares whether a plate is there.
//! The plate hides and shows with the dock, and goes at the switch to opaque and at the
//! exit. Each change DWM accepts is reported to the view ([`DOCK_GLASS_EVENT`]), whose
//! shell is see-through only while the acrylic is really behind it.
//!
//! The plate wears user32's accent blur, DWM's acrylic when Windows refuses it
//! ([`super::accent`]; `BERTH_DOCK_ACCENT` overrides it on the bench).
//!
//! [`plate_wanted`] and [`shell_to_physical`] decide; the rest only applies.

use berth_core::layout::Rect;
use berth_core::settings::Surface;
use berth_shell::Plate;
use serde::Deserialize;
use tauri::{AppHandle, Emitter, Manager};

use super::report::{ReportStamp, ReportedShell};
use super::{accent, tuple, DockWindow, DOCKS};
use crate::app::{self, Shared};
use crate::{log, surface};

/// Sent to a dock window each time its plate's acrylic goes on or off; the payload is a
/// boolean.
pub const DOCK_GLASS_EVENT: &str = "dock-glass";

/// The shell's rectangle in the dock view, in logical pixels from the view's top-left,
/// with the view's height (`viewHeight`), as the view reports it.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShellRect {
    /// Left edge.
    pub x: f64,
    /// Top edge.
    pub y: f64,
    /// Width.
    pub width: f64,
    /// Height.
    pub height: f64,
    /// Height of the whole view when the shell was measured.
    pub view_height: f64,
    /// The view's `devicePixelRatio` when the shell was measured: physical pixels per
    /// logical pixel as the view draws them.
    pub ratio: f64,
}

impl ShellRect {
    /// Whether every value is finite and no length is negative.
    pub fn is_valid(&self) -> bool {
        let values = [self.x, self.y, self.width, self.height, self.view_height];
        values.iter().all(|v| v.is_finite()) && self.width >= 0.0 && self.height >= 0.0
    }
}

/// Physical pixels per logical pixel of the dock's view: the ratio the view reported with
/// its shell, else, before a first report or for a ratio that is no scale, the window's
/// `window_scale`.
///
/// The two usually agree. After a wake that moved the dock window between screens of
/// different scales, WebView2 kept drawing the view at 100 % in a window on a 125 %
/// screen (owner's bench, 2026-12-23): mapped at the window's scale, the plate stood
/// beside the shell, 1.25 times its size, and part of the icons let clicks through.
/// The view's own ratio is what its rectangle was measured in.
pub fn view_scale(shell: Option<ShellRect>, window_scale: f64) -> f64 {
    shell
        .map(|shell| shell.ratio)
        .filter(|ratio| ratio.is_finite() && *ratio > 0.0)
        .unwrap_or(window_scale)
}

/// The shell the view reported (`None` before a first report) on the screen, in physical
/// pixels, for the dock window standing on `window` at `window_scale`: mapped at the
/// scale the view draws at ([`view_scale`]).
pub fn shell_on_screen(shell: Option<ShellRect>, window_scale: f64, window: Rect) -> Option<Rect> {
    shell.map(|shell| shell_to_physical(shell, view_scale(Some(shell), window_scale), window))
}

/// What a report of the dock view, `shell`, asks of its scale, given the window's
/// `window_scale` and the pair already asked about (`asked`): whether to make the view read
/// its monitor's scale again, and the pair to remember. After a wake, a dock view drew at
/// 100 % on a 125 % screen until Berth restarted (2026-12-23). A mismatch is asked about
/// once: under Windows' text scaling the two differ for good, and asking at every report
/// would change nothing. A report at the window's scale forgets the pair, so that the next
/// wake asks again; an invalid ratio changes nothing.
pub fn rescale_step(
    shell: ShellRect,
    window_scale: f64,
    asked: Option<(f64, f64)>,
) -> (bool, Option<(f64, f64)>) {
    if !(shell.ratio.is_finite() && shell.ratio > 0.0) {
        return (false, asked);
    }
    if (shell.ratio - window_scale).abs() <= 0.01 {
        return (false, None);
    }
    let pair = (shell.ratio, window_scale);
    (asked != Some(pair), Some(pair))
}

/// Makes the view of the dock window `label` read its monitor's scale again
/// ([`berth_shell::redetect_scale`]), with a line in the log. Not under the docks' borrow.
fn read_scale_again(app: &AppHandle, label: &str, ratio: f64, window_scale: f64) {
    let Some(window) = app.get_webview_window(label) else {
        return;
    };
    log::line(&format!(
        "dock {label}: view at {ratio}, window at {window_scale}, scale read again"
    ));
    let label = label.to_owned();
    let asked = window.with_webview(move |view| {
        if let Err(e) = berth_shell::redetect_scale(&view.controller()) {
            log::line(&format!("dock {label}: scale not read again: {e}"));
        }
    });
    if let Err(e) = asked {
        log::line(&format!("dock: {e}"));
    }
}

/// Whether the dock has a plate under `surface`: `None` when it has none (opaque),
/// `Some(shown)` when it has one, shown with the dock (`dock_visible`).
pub fn plate_wanted(surface: Surface, dock_visible: bool) -> Option<bool> {
    surface.is_glass().then_some(dock_visible)
}

/// The shell's rectangle on the screen, in physical pixels: its logical rectangle × the
/// monitor `scale`, from the top-left of the dock `window`'s view.
///
/// The view's top is taken from the window's bottom edge and the view's height at the
/// measure. The window stays on its hover rectangle, so that edge does not move; a
/// report measured against another height still lands on the shell. Each edge is
/// rounded on its own, so that two shells that touch keep touching.
pub fn shell_to_physical(shell: ShellRect, scale: f64, window: Rect) -> Rect {
    let top = window.y + window.h - (shell.view_height * scale).round() as i32;
    let edge = |origin: i32, logical: f64| origin + (logical * scale).round() as i32;
    let (left, right) = (
        edge(window.x, shell.x),
        edge(window.x, shell.x + shell.width),
    );
    let (upper, lower) = (edge(top, shell.y), edge(top, shell.y + shell.height));
    Rect {
        x: left,
        y: upper,
        w: right - left,
        h: lower - upper,
    }
}

/// The plate and what it stands for, held by the dock window.
#[derive(Debug, Default)]
pub(super) struct DockGlass {
    /// The Surface setting the dock follows.
    surface: Surface,
    /// The plate, once DWM accepted its acrylic.
    plate: Option<Plate>,
    /// The shell as the view measured it last, under any surface.
    shell: ReportedShell,
    /// The view's ratio and the window's scale that last made the view read its scale
    /// again, until a report at the window's scale ([`rescale_step`]).
    rescaled_for: Option<(f64, f64)>,
    /// Where the plate stands now; `None` while hidden.
    at: Option<Rect>,
}

impl DockWindow {
    /// Sets the surface the dock follows, then dresses it.
    pub(super) fn follow(&mut self, app: &AppHandle, surface: Surface) {
        self.glass.surface = surface;
        self.dress(app);
    }

    /// Opens or closes the plate as the surface asks, then fits it. A plate counts, and
    /// is reported, only once DWM accepted its acrylic: a refusal is tried again at the
    /// next sync, and the view never shows a see-through shell over no acrylic.
    pub(super) fn dress(&mut self, app: &AppHandle) {
        let wanted = plate_wanted(self.glass.surface, self.placement.visible).is_some();
        if wanted != self.glass.plate.is_some() {
            self.glass.plate = if wanted {
                open(self.handle, theme(app, &self.label))
            } else {
                None
            };
            self.glass.at = None;
            if wanted == self.glass.plate.is_some() {
                report(app, &self.label, wanted);
            }
        }
        self.fit(app);
    }

    /// The shell on the screen, in physical pixels, from the rectangle the view reported:
    /// what the plate covers and what takes the clicks ([`shell_on_screen`]).
    pub(super) fn shell_screen(&self, app: &AppHandle) -> Option<Rect> {
        shell_on_screen(self.glass.shell.get(), self.window_scale(app), self.at())
    }

    /// Moves the dock window where its slide stands, the plate with it in one batch so
    /// that the glass stays on the shell ([`Plate::move_with`]).
    pub(super) fn slide_glass(&mut self, app: &AppHandle) {
        let at = self.at();
        let shell = self.glass.shell.get();
        match (&self.glass.plate, shell) {
            (Some(plate), Some(shell)) => {
                let rect = shell_to_physical(shell, self.scale(app), at);
                plate.move_with(tuple(rect), self.handle, tuple(at));
                self.glass.at = Some(rect);
            }
            _ => berth_shell::place(self.handle, tuple(at)),
        }
    }

    /// Puts the plate on the shell just under the dock window, or hides it once the dock
    /// is out of the screen (`Slide::is_hidden`).
    pub(super) fn fit(&mut self, app: &AppHandle) {
        let Some(plate) = &self.glass.plate else {
            return;
        };
        let at = self
            .glass
            .shell
            .get()
            .filter(|_| !self.slide.is_hidden())
            .map(|shell| shell_to_physical(shell, self.scale(app), self.at()));
        if at == self.glass.at {
            return;
        }
        match at {
            Some(rect) => plate.place_below(tuple(rect), self.handle),
            None => berth_shell::hide(plate.handle()),
        }
        self.glass.at = at;
    }
}

/// Records the shell's rectangle the view of the dock window `label` reports under every
/// surface, stamped `stamp`, fits that dock's plate to it when there is one, tells the
/// core where the shell stands at rest (`report_plates`), and checks the cursor against
/// it ([`super::pointer`]). A report that comes before the one held is dropped
/// (`report::ReportedShell`). Main thread only.
pub fn set_shell(app: &AppHandle, label: &str, shell: ShellRect, stamp: ReportStamp) {
    let mut rescale = None;
    let recorded = DOCKS.with_borrow_mut(|docks| {
        let dock = docks.by_label(label)?;
        let recorded = dock.glass.shell.record(shell, stamp);
        if recorded {
            dock.fit(app);
            let window_scale = dock.window_scale(app);
            let (ask, asked) = rescale_step(shell, window_scale, dock.glass.rescaled_for);
            dock.glass.rescaled_for = asked;
            if ask {
                rescale = Some(window_scale);
            }
        }
        Some(recorded)
    });
    if recorded == Some(true) {
        report_plates(app);
    }
    if let Some(window_scale) = rescale {
        read_scale_again(app, label, shell.ratio, window_scale);
    }
    super::pointer::apply(app);
}

/// Tells the core each dock's plate: its shell as last reported, on the screen at rest
/// (on its hover rectangle, whatever its slide), or `None` before a first report.
/// « Fenêtre qui le touche » hides a dock when the window in front crosses it. Syncs and
/// publishes when that shows or hides a dock; refreshes the minimize table in any case.
/// Main thread only; not under the docks' borrow.
pub(super) fn report_plates(app: &AppHandle) {
    let plates: Vec<_> = DOCKS.with_borrow(|docks| {
        docks
            .windows
            .iter()
            .map(|dock| {
                let rest = dock.glass.shell.get().map(|shell| {
                    shell_to_physical(shell, dock.scale(app), dock.placement.hover_rect)
                });
                (dock.placement.monitor.clone(), rest)
            })
            .collect()
    });
    let shared = app.state::<Shared>();
    let changed = {
        let mut core = shared.lock();
        let before = core.dock_layouts();
        for (monitor, plate) in &plates {
            core.set_dock_plate(monitor, *plate);
        }
        core.dock_layouts() != before
    };
    // Core lock released. A plate move alone moves the icons, so this runs whether or not
    // the layouts changed.
    super::min_rect::refresh(app);
    if changed {
        app::sync_and_publish_later(app);
    }
}

/// Whether the acrylic stands behind the shell of the dock window `label` now. Main
/// thread only.
pub fn glass_on(label: &str) -> bool {
    DOCKS.with_borrow(|docks| {
        docks
            .windows
            .iter()
            .any(|dock| dock.label == label && dock.glass.plate.is_some())
    })
}

/// Dresses the plates again in the theme now in force, after the system theme or the Theme setting changed:
/// a plate is a native window and DWM draws its acrylic dark or light from its own
/// frame attribute. Main thread only.
pub fn retheme(app: &AppHandle) {
    DOCKS.with_borrow(|docks| {
        for dock in &docks.windows {
            if let Some(plate) = &dock.glass.plate {
                accent::dress(plate.handle(), theme(app, &dock.label));
            }
        }
    });
}

/// Opens a plate beside the dock window and puts the acrylic on it, in `theme`; `None`
/// when either fails.
fn open(dock: berth_shell::WindowHandle, theme: Option<&str>) -> Option<Plate> {
    let plate = Plate::open(dock)
        .map_err(|e| log::line(&format!("dock plate: {e}")))
        .ok()?;
    let dress = accent::dress(plate.handle(), theme)?;
    log::line(&format!(
        "dock plate: \"{}\" open, {dress} accepted (hwnd {:#x})",
        berth_shell::PLATE_TITLE,
        plate.handle().0
    ));
    Some(plate)
}

fn report(app: &AppHandle, label: &str, on: bool) {
    if let Err(e) = app.emit_to(label, DOCK_GLASS_EVENT, on) {
        log::line(&format!("dock {label}: {e}"));
    }
}

/// The theme of the dock window `label`, which follows the system's, or the bench's.
fn theme(app: &AppHandle, label: &str) -> Option<&'static str> {
    surface::theme(app.get_webview_window(label))
}

impl DockWindow {
    /// Physical pixels per logical pixel of the dock's view, as the view draws them
    /// ([`view_scale`]). Each monitor has its own, so each dock its own.
    pub(super) fn scale(&self, app: &AppHandle) -> f64 {
        view_scale(self.glass.shell.get(), self.window_scale(app))
    }

    /// The scale of the dock window's monitor, as the window library reads it.
    fn window_scale(&self, app: &AppHandle) -> f64 {
        app.get_webview_window(&self.label)
            .and_then(|window| window.scale_factor().ok())
            .unwrap_or(1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plate_follows_the_surface() {
        assert_eq!(plate_wanted(Surface::Opaque, true), None);
        assert_eq!(plate_wanted(Surface::Translucent, true), Some(true));
    }

    #[test]
    fn plate_hides_and_shows_with_the_dock() {
        assert_eq!(plate_wanted(Surface::Translucent, false), Some(false));
        assert_eq!(plate_wanted(Surface::Opaque, false), None);
    }

    fn shell(y: f64, view_height: f64) -> ShellRect {
        ShellRect {
            x: 35.0,
            y,
            width: 173.2,
            height: 58.0,
            view_height,
            ratio: 1.25,
        }
    }

    #[test]
    fn shell_rect_maps_to_physical_px() {
        // The bench's primary screen at 125 %: the window at rest is 68 logical px high.
        let rest = Rect {
            x: 1768,
            y: 2075,
            w: 304,
            h: 85,
        };
        let at_rest = shell_to_physical(shell(0.0, 68.0), 1.25, rest);
        assert_eq!(
            at_rest,
            Rect {
                x: 1768 + 44,
                y: 2075,
                w: 216,
                h: 73,
            }
        );
        // Raised by 80 px, the window shows the same shell 64 logical px lower in its view.
        let raised = Rect {
            y: 1995,
            h: 165,
            ..rest
        };
        assert_eq!(shell_to_physical(shell(64.0, 132.0), 1.25, raised), at_rest);
        // A report measured at rest and applied once raised lands on the same place.
        assert_eq!(shell_to_physical(shell(0.0, 68.0), 1.25, raised), at_rest);
    }

    #[test]
    fn a_view_drawn_at_another_scale_than_its_window_keeps_the_plate_on_the_shell() {
        // Owner's screen 2 after a wake (2026-12-23): the window is on a 125 % screen
        // (3840 px wide, bottom at 2160), but its view still draws at 100 %, so the
        // shell, 405 px wide, is centred in a 3840 px wide view.
        let window = Rect {
            x: -3840,
            y: 1979,
            w: 3840,
            h: 181,
        };
        let shell = ShellRect {
            x: 1717.5,
            y: 105.0,
            width: 405.0,
            height: 66.0,
            view_height: 181.0,
            ratio: 1.0,
        };
        // The window's scale put the plate at (-1693, 2065, 506, 83): beside the shell,
        // the empty panel of the report.
        let at = shell_to_physical(shell, view_scale(Some(shell), 1.25), window);
        assert_eq!(
            at,
            Rect {
                x: -2122,
                y: 2084,
                w: 405,
                h: 66,
            }
        );
        // Before any report, the window's scale is all there is.
        assert_eq!(view_scale(None, 1.25), 1.25);
        // A ratio that is no scale does not count.
        let broken = ShellRect {
            ratio: 0.0,
            ..shell
        };
        assert_eq!(view_scale(Some(broken), 1.25), 1.25);
    }

    #[test]
    fn a_view_drawn_at_another_scale_than_its_window_reads_its_scale_again_once_per_wake() {
        // Screen 2 after the wake of 2026-12-23: the view at 100 %, its window at 125 %.
        let stale = ShellRect {
            ratio: 1.0,
            ..shell(105.0, 181.0)
        };
        let healthy = shell(105.0, 181.0);
        assert_eq!(rescale_step(stale, 1.25, None), (true, Some((1.0, 1.25))));
        // Asked already for that pair: not at every report.
        assert_eq!(
            rescale_step(stale, 1.25, Some((1.0, 1.25))),
            (false, Some((1.0, 1.25)))
        );
        // A new mismatch is asked about.
        assert_eq!(
            rescale_step(stale, 1.5, Some((1.0, 1.25))),
            (true, Some((1.0, 1.5)))
        );
        // Back at its window's scale, the view is left alone and the pair forgotten,
        // so that the next wake asks again.
        assert_eq!(
            rescale_step(healthy, 1.25, Some((1.0, 1.25))),
            (false, None)
        );
        assert_eq!(rescale_step(stale, 1.25, None), (true, Some((1.0, 1.25))));
        let rounded = ShellRect {
            ratio: 1.2500001,
            ..healthy
        };
        assert_eq!(rescale_step(rounded, 1.25, None), (false, None));
        // An invalid ratio asks nothing and forgets nothing.
        let broken = ShellRect {
            ratio: 0.0,
            ..healthy
        };
        assert_eq!(
            rescale_step(broken, 1.25, Some((1.0, 1.25))),
            (false, Some((1.0, 1.25)))
        );
    }

    #[test]
    fn only_finite_shells_with_lengths_are_valid() {
        assert!(shell(0.0, 68.0).is_valid());
        assert!(!ShellRect {
            width: -1.0,
            ..shell(0.0, 68.0)
        }
        .is_valid());
        assert!(!shell(f64::NAN, 68.0).is_valid());
    }
}
