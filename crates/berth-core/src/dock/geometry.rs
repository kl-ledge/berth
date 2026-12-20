//! Dock geometry on a monitor: the reserved strip, the shell and the hover zone.
//!
//! Logical values are at 100 % system scale and become physical pixels by
//! `(logical × dpi_scale).round()`. It does not know how the window is drawn.

use crate::layout::{MonitorInfo, Rect};

use super::DockItemView;

/// Icon edge in logical pixels at a dock scale of 100 %.
pub const DOCK_ICON: f64 = 32.0;
/// Logical gap between the shell and the monitor's bottom edge.
pub const DOCK_FLOAT: f64 = 10.0;
/// Logical room under and around the shell for badges and shadow.
pub const SHELL_EXTRA: f64 = 26.0;
/// Logical padding on each side of the shell's content.
pub const SHELL_PAD_X: f64 = 16.0;
/// Logical room under the icons in the shell; mirrors `padding: 0 16px 13px` of
/// `.berth-dock-shell` (`dock.css`).
pub const SHELL_PAD_BOTTOM: f64 = 13.0;
/// Logical width of a separator.
pub const SEPARATOR_W: f64 = 9.0;

/// Icon edge in logical pixels for a dock scale in percent.
pub fn icon_logical(dock_pct: u16) -> f64 {
    DOCK_ICON * f64::from(dock_pct) / 100.0
}

/// Logical width of the shell: padding, icons, separators and the gaps between
/// slots.
pub fn shell_width(items: &[DockItemView], dock_pct: u16, gap: u16) -> f64 {
    let icon = icon_logical(dock_pct);
    let content: f64 = items
        .iter()
        .map(|i| match i {
            DockItemView::App { .. } => icon,
            DockItemView::Separator { .. } => SEPARATOR_W,
        })
        .sum();
    let gaps = f64::from(gap) * items.len().saturating_sub(1) as f64;
    2.0 * SHELL_PAD_X + content + gaps
}

pub(super) fn physical(logical: f64, monitor: &MonitorInfo) -> i32 {
    (logical * monitor.dpi_scale).round() as i32
}

/// The strip the dock reserves: the bottom of the monitor's full bounds, full
/// width.
///
/// It deliberately ignores the work area, which shrinks once the dock reserves
/// its space and would make the placement depend on its own result.
pub fn dock_reserve(monitor: &MonitorInfo, dock_pct: u16) -> Rect {
    let h = physical(DOCK_FLOAT + icon_logical(dock_pct) + SHELL_EXTRA, monitor);
    let b = monitor.bounds;
    Rect {
        y: b.y + b.h - h,
        h,
        ..b
    }
}

/// The dock window at rest: the whole strip.
///
/// The view centres the shell in the window. A window sized to the shell moved and grew
/// with every icon, and DWM showed one frame of the old picture at the new origin, half
/// the growth aside (issue #36, ADR 0013). Spanning the strip, the window does not move
/// when the dock changes; clicks off the shell pass through it (ADR 0007).
pub fn dock_rect(monitor: &MonitorInfo, dock_pct: u16) -> Rect {
    dock_reserve(monitor, dock_pct)
}

/// The zone that reveals the dock: the dock window raised by the height a
/// magnified icon reaches, with the same bottom edge.
pub fn hover_rect(monitor: &MonitorInfo, dock_pct: u16) -> Rect {
    let rect = dock_rect(monitor, dock_pct);
    let rise = physical((0.62 * icon_logical(dock_pct)).round() + 44.0, monitor);
    Rect {
        y: rect.y - rise,
        h: rect.h + rise,
        ..rect
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dock::AppKey;
    use crate::layout::MonitorId;

    fn monitor(bounds: Rect, work: Rect, dpi_scale: f64) -> MonitorInfo {
        MonitorInfo {
            id: MonitorId("m".into()),
            bounds,
            work,
            dpi_scale,
            primary: true,
        }
    }

    fn r(x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect { x, y, w, h }
    }

    fn primary() -> MonitorInfo {
        monitor(r(0, 0, 3840, 2160), r(0, 40, 3840, 2120), 1.25)
    }

    fn app() -> DockItemView {
        DockItemView::App {
            key: AppKey("a".into()),
            name: "A".into(),
            icon_id: None,
            pinned: true,
            running: false,
            active: false,
            separator_after: false,
            files: false,
            attention: false,
            prompt: false,
        }
    }

    fn sep() -> DockItemView {
        DockItemView::Separator {
            removable: true,
            after: None,
        }
    }

    #[test]
    fn reserve_is_85_px_at_125_percent() {
        assert_eq!(dock_reserve(&primary(), 100), r(0, 2075, 3840, 85));
    }

    #[test]
    fn reserve_on_portrait_primary_at_150() {
        let m = monitor(r(-2160, 0, 2160, 3840), r(-2160, 0, 2160, 3840), 1.5);
        assert_eq!(dock_reserve(&m, 100), r(-2160, 3738, 2160, 102));
    }

    #[test]
    fn dock_pct_scales_the_reserve() {
        assert_eq!(dock_reserve(&primary(), 150).h, 105);
        assert_eq!(dock_reserve(&primary(), 75).h, 75);
    }

    #[test]
    fn dock_reserve_ignores_the_work_area() {
        let shrunk = monitor(r(0, 0, 3840, 2160), r(0, 40, 3840, 2035), 1.25);
        assert_eq!(dock_reserve(&shrunk, 100), dock_reserve(&primary(), 100));
    }

    #[test]
    fn shell_width_counts_icons_separators_and_gaps() {
        let items = [app(), app(), sep(), app()];
        assert_eq!(shell_width(&items, 100, 12), 173.0);
        assert_eq!(shell_width(&[], 100, 12), 32.0);
    }

    #[test]
    fn dock_rect_spans_the_strip() {
        assert_eq!(dock_rect(&primary(), 100), dock_reserve(&primary(), 100));
        assert_eq!(dock_rect(&primary(), 150), r(0, 2055, 3840, 105));
    }

    #[test]
    fn hover_rect_rises_and_keeps_the_bottom() {
        let d = dock_rect(&primary(), 100);
        let h = hover_rect(&primary(), 100);
        assert_eq!((h.x, h.w), (d.x, d.w));
        assert_eq!(h.y, d.y - 80);
        assert_eq!(h.y + h.h, d.y + d.h);
    }
}
