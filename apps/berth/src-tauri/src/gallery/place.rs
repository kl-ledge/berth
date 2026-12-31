//! Where the gallery window goes, and where a widget card of the gallery stands on the
//! screen.
//!
//! Pure geometry, tested without windows; `gallery` applies the results.

use berth_core::core::GalleryAnchor;
use serde::Deserialize;

use crate::menu::{margin, Rect};

/// The gallery card's size, in logical pixels, on a screen with room for it.
pub const CARD: (f64, f64) = (800.0, 556.0);

/// Logical gap between the gallery's card and the dock it rises from: the mockup's
/// gallery ends at 812 and the dock starts at 828 (`Main.dc.html:148,190`).
pub const DOCK_GAP: f64 = 16.0;

/// A rectangle of the view, in logical pixels from the window's top-left.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct CardRect {
    /// Left edge.
    pub x: f64,
    /// Top edge.
    pub y: f64,
    /// Width.
    pub width: f64,
    /// Height.
    pub height: f64,
}

/// Where the gallery window goes, as (x, y, width, height) in physical pixels.
///
/// The window is the card ([`CARD`]) plus its margin ([`margin`]: none for a window that
/// wears `glass`), at the anchor's scale. The card is centred on the anchor and its bottom
/// edge stands [`DOCK_GAP`] above the anchor's bottom (the dock's top). Where the work area
/// is too small, the card shrinks so that its window stays inside and it never covers the dock.
pub fn gallery_rect(anchor: &GalleryAnchor, glass: bool) -> Rect {
    let (side, below) = margin(glass);
    let px = |logical: f64| (logical * anchor.dpi_scale).round() as i32;
    let work = anchor.work;
    let w = px(CARD.0 + 2.0 * side).min(work.w);
    let x = (anchor.center_x - w / 2)
        .min(work.x + work.w - w)
        .max(work.x);
    // Without a dock, the shadow under the card needs more room than the gap.
    let card_bottom = (anchor.bottom - px(DOCK_GAP)).min(work.y + work.h - px(below));
    let card_h = px(CARD.1).min(card_bottom - work.y).max(1);
    (x, card_bottom - card_h, w, card_h + px(below))
}

/// The centre of `card`, a rectangle of a window whose top-left is at `window_origin`
/// (physical pixels), on a screen at scale `dpi`, in physical pixels.
pub fn card_center(window_origin: (i32, i32), card: CardRect, dpi: f64) -> (i32, i32) {
    let px = |logical: f64| (logical * dpi).round() as i32;
    (
        window_origin.0 + px(card.x + card.width / 2.0),
        window_origin.1 + px(card.y + card.height / 2.0),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    use berth_core::layout::{MonitorId, Rect as CoreRect};

    fn anchor(center_x: i32, dpi_scale: f64) -> GalleryAnchor {
        GalleryAnchor {
            monitor: MonitorId("m".into()),
            center_x,
            bottom: 1012,
            work: CoreRect {
                x: 0,
                y: 0,
                w: 1920,
                h: 1080,
            },
            dpi_scale,
        }
    }

    #[test]
    fn the_card_is_800_by_556_16_px_above_the_dock_centred_on_it() {
        // Opaque, the window adds 8 px on each side and 28 below the card, for its shadow.
        assert_eq!(gallery_rect(&anchor(960, 1.0), false), (552, 440, 816, 584));
        assert_eq!(gallery_rect(&anchor(960, 1.0), true), (560, 440, 800, 556));
    }

    #[test]
    fn at_125_percent_the_card_and_the_gap_scale() {
        assert_eq!(
            gallery_rect(&anchor(960, 1.25), true),
            (460, 297, 1000, 695)
        );
        assert_eq!(
            gallery_rect(&anchor(960, 1.25), false),
            (450, 297, 1020, 730)
        );
    }

    #[test]
    fn with_400_px_above_the_dock_the_card_takes_what_the_gap_leaves() {
        for dpi in [1.0, 1.25] {
            let px = |logical: f64| (logical * dpi) as i32;
            let mut low = anchor(960, dpi);
            low.work.y = low.bottom - px(400.0);
            low.work.h = 1080 - low.work.y;
            for (glass, below) in [(true, 0.0), (false, 28.0)] {
                let (_, y, _, h) = gallery_rect(&low, glass);
                assert_eq!((y, h), (low.work.y, px(384.0) + px(below)));
            }
        }
    }

    #[test]
    fn on_a_narrow_screen_the_window_takes_the_width_of_the_work_area() {
        let mut narrow = anchor(1000, 1.5);
        narrow.work.x = 400;
        narrow.work.w = 1080;
        // Opaque, the card is this width minus its margin of 8 px on each side.
        for glass in [true, false] {
            let (x, _, w, _) = gallery_rect(&narrow, glass);
            assert_eq!((x, w), (400, 1080));
        }
        // Wide enough for the card, not for its margins.
        let mut tight = anchor(960, 1.0);
        tight.work.w = 808;
        assert_eq!(gallery_rect(&tight, true).2, 800);
        assert_eq!(gallery_rect(&tight, false).2, 808);
    }

    #[test]
    fn without_a_dock_the_shadow_stays_in_the_work_area() {
        let mut bare = anchor(960, 1.0);
        bare.bottom = 1080;
        assert_eq!(gallery_rect(&bare, false), (552, 496, 816, 584));
        assert_eq!(gallery_rect(&bare, true), (560, 508, 800, 556));
    }

    #[test]
    fn the_card_never_covers_the_dock() {
        for (top, dpi) in [(0, 1.0), (900, 1.0), (990, 1.5), (1011, 2.0)] {
            let mut a = anchor(960, dpi);
            a.work.y = top;
            a.work.h = 1080 - top;
            for (glass, below) in [(true, 0.0), (false, 28.0)] {
                let (_, y, _, h) = gallery_rect(&a, glass);
                assert!(y + h - (below * dpi) as i32 <= a.bottom, "{top} at {dpi}");
            }
        }
    }

    #[test]
    fn a_gallery_near_the_left_edge_stays_on_the_screen() {
        assert_eq!(gallery_rect(&anchor(100, 1.0), true).0, 0);
    }

    #[test]
    fn the_card_centre_is_in_screen_pixels() {
        let card = CardRect {
            x: 18.0,
            y: 50.0,
            width: 147.0,
            height: 136.0,
        };
        assert_eq!(card_center((1000, 500), card, 1.25), (1114, 648));
    }
}
