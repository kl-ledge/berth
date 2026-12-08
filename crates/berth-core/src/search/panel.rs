//! Geometry of the search panel window.
//!
//! Pure arithmetic on physical pixels; it creates no window and reads no
//! monitor.

use crate::layout::Rect;

/// Transparent margin around an opaque card, in logical px, so its shadow is not cut.
pub const PANEL_MARGIN: f64 = 24.0;

/// Width of the card in logical px.
pub const CARD_WIDTH: f64 = 640.0;

/// Share of the work area height above the top of the card.
const TOP_SHARE: f64 = 0.22;

/// Margin between the card and its window edge on every side, in logical px.
///
/// An opaque card keeps [`PANEL_MARGIN`] for its CSS shadow. Under glass the window is
/// the card alone: Windows blurs the whole window rectangle, so a margin would show as a
/// blurred frame around the card, and DWM draws the shadow itself (ADR 0004), as for a
/// glass tile (`layout::window_margin`). `glass` is whether the acrylic is on.
pub fn panel_margin(glass: bool) -> f64 {
    if glass {
        0.0
    } else {
        PANEL_MARGIN
    }
}

/// Physical rectangle of the panel window on a monitor.
///
/// The card is centred horizontally with its top at 22 % of the work height;
/// the window extends [`panel_margin`] further out on every side. A window that
/// would cross the bottom of `work` moves up, and one taller than `work` is
/// clamped to it.
pub fn panel_rect(work: Rect, scale: f64, card_height: f64, glass: bool) -> Rect {
    let margin = panel_margin(glass);
    let w = ((CARD_WIDTH + 2.0 * margin) * scale).round() as i32;
    let mut h = ((card_height + 2.0 * margin) * scale).round() as i32;
    let margin = (margin * scale).round() as i32;
    let x = work.x + (work.w - w) / 2;
    let mut y = work.y + (TOP_SHARE * f64::from(work.h)).round() as i32 - margin;
    if h >= work.h {
        h = work.h;
        y = work.y;
    } else if y + h > work.y + work.h {
        y = work.y + work.h - h;
    }
    Rect { x, y, w, h }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_rect_on_the_125_primary() {
        let work = Rect {
            x: 0,
            y: 0,
            w: 3840,
            h: 2100,
        };
        let r = panel_rect(work, 1.25, 300.0, false);
        assert_eq!(r.w, 860);
        assert_eq!(r.x, (3840 - 860) / 2);
        assert_eq!(r.y, 462 - 30);
        assert_eq!(r.h, 435);
    }

    #[test]
    fn panel_rect_on_the_portrait_150() {
        let work = Rect {
            x: -2160,
            y: 0,
            w: 2160,
            h: 3768,
        };
        let r = panel_rect(work, 1.5, 56.0, false);
        assert_eq!(r.x, -2160 + (2160 - 1032) / 2);
    }

    #[test]
    fn panel_rect_stays_inside_a_short_work_area() {
        let work = Rect {
            x: 0,
            y: 0,
            w: 1000,
            h: 600,
        };
        let r = panel_rect(work, 1.0, 900.0, false);
        assert_eq!((r.y, r.h), (0, 600));
        let r = panel_rect(work, 1.0, 500.0, false);
        assert_eq!(r.y + r.h, 600);
    }

    #[test]
    fn a_glass_window_is_the_card_alone() {
        assert_eq!(panel_margin(false), 24.0);
        assert_eq!(panel_margin(true), 0.0);
        let work = Rect {
            x: 0,
            y: 0,
            w: 3840,
            h: 2100,
        };
        let r = panel_rect(work, 1.25, 300.0, true);
        assert_eq!((r.w, r.h), (800, 375));
        assert_eq!(r.x, (3840 - 800) / 2);
        // The card's top stays at 22 % of the work height, as with the margin.
        assert_eq!(r.y, 462);
        let opaque = panel_rect(work, 1.25, 300.0, false);
        assert_eq!(opaque.y + 30, r.y);
        assert_eq!(opaque.x + 30, r.x);
    }

    #[test]
    fn a_glass_window_stays_inside_a_short_work_area() {
        let work = Rect {
            x: 0,
            y: 0,
            w: 1000,
            h: 600,
        };
        let r = panel_rect(work, 1.0, 900.0, true);
        assert_eq!((r.y, r.h), (0, 600));
        let r = panel_rect(work, 1.0, 500.0, true);
        assert_eq!(r.y + r.h, 600);
    }
}
