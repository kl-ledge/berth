//! Placement of the top bar on a monitor.

use crate::layout::{MonitorInfo, Rect};

/// Bar height in logical pixels at 100 %.
pub const BAR_HEIGHT: f64 = 32.0;
/// Logical pixels added under the bar while a panel is open.
pub const PANEL_HEIGHT: f64 = 560.0;

/// Bar height in physical pixels for a monitor scale and the user's bar scale
/// in percent.
pub fn bar_height(dpi_scale: f64, bar_pct: u16) -> i32 {
    (BAR_HEIGHT * dpi_scale * f64::from(bar_pct) / 100.0).round() as i32
}

/// The bar's rectangle: the top edge of the monitor's full bounds, full width.
///
/// It deliberately ignores the work area, which shrinks once the bar reserves
/// its space and would make the placement depend on its own result.
pub fn bar_rect(monitor: &MonitorInfo, bar_pct: u16) -> Rect {
    Rect {
        h: bar_height(monitor.dpi_scale, bar_pct),
        ..monitor.bounds
    }
}

/// The bar's rectangle extended downwards by the panel height.
pub fn open_rect(monitor: &MonitorInfo, bar_pct: u16) -> Rect {
    let bar = bar_rect(monitor, bar_pct);
    Rect {
        h: bar.h + (PANEL_HEIGHT * monitor.dpi_scale).round() as i32,
        ..bar
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::MonitorId;

    fn monitor(bounds: Rect, work: Rect, dpi_scale: f64, primary: bool) -> MonitorInfo {
        MonitorInfo {
            id: MonitorId("m".into()),
            bounds,
            work,
            dpi_scale,
            primary,
        }
    }

    fn r(x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect { x, y, w, h }
    }

    fn primary() -> MonitorInfo {
        monitor(r(0, 0, 3840, 2160), r(0, 40, 3840, 2120), 1.25, true)
    }

    fn portrait() -> MonitorInfo {
        monitor(r(-2160, 0, 2160, 3840), r(-2160, 0, 2160, 3792), 1.5, false)
    }

    #[test]
    fn primary_bar_is_40_px_at_125_percent() {
        assert_eq!(bar_rect(&primary(), 100), r(0, 0, 3840, 40));
    }

    #[test]
    fn portrait_bar_is_48_px_at_150_percent() {
        assert_eq!(bar_rect(&portrait(), 100), r(-2160, 0, 2160, 48));
    }

    #[test]
    fn bar_pct_scales_the_height() {
        assert_eq!(bar_height(1.25, 150), 60);
        assert_eq!(bar_height(1.5, 150), 72);
        assert_eq!(bar_height(1.25, 75), 30);
        assert_eq!(bar_height(1.5, 75), 36);
        assert_eq!(bar_height(1.25, 105), 42);
    }

    #[test]
    fn bar_rect_ignores_the_work_area() {
        let a = monitor(r(0, 0, 3840, 2160), r(0, 40, 3840, 2120), 1.25, true);
        let b = monitor(r(0, 0, 3840, 2160), r(0, 0, 3840, 2160), 1.25, true);
        assert_eq!(bar_rect(&a, 100), bar_rect(&b, 100));
    }

    #[test]
    fn open_rect_adds_the_panel_height() {
        assert_eq!(open_rect(&primary(), 100), r(0, 0, 3840, 740));
        assert_eq!(open_rect(&portrait(), 100), r(-2160, 0, 2160, 888));
    }
}
