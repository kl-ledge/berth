//! Where the gallery window goes, and where a widget card of the gallery stands on the
//! screen.
//!
//! Pure geometry, tested without windows; `gallery` applies the results.

use berth_core::core::GalleryAnchor;
use serde::Deserialize;

use crate::menu::{margin, CardSize, Rect};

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
/// The window is the `card` plus its margin ([`margin`]: none for a window that wears
/// `glass`), at the anchor's scale. The card is centred on the anchor and its bottom edge
/// stands [`DOCK_GAP`] above the anchor's bottom (the dock's top). The window is then kept
/// inside the anchor's work area.
pub fn gallery_rect(anchor: &GalleryAnchor, card: CardSize, glass: bool) -> Rect {
    let (side, below) = margin(glass);
    let px = |logical: f64| (logical * anchor.dpi_scale).round() as i32;
    let (w, h) = (px(card.width + 2.0 * side), px(card.height + below));
    let card_bottom = anchor.bottom - px(DOCK_GAP);
    let x = anchor.center_x - px(card.width) / 2 - px(side);
    let y = card_bottom - px(card.height);
    let work = anchor.work;
    // `max` last: a gallery wider than the work area keeps its top-left corner inside it.
    let x = x.min(work.x + work.w - w).max(work.x);
    let y = y.min(work.y + work.h - h).max(work.y);
    (x, y, w, h)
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

    const CARD: CardSize = CardSize {
        width: 660.0,
        height: 350.0,
    };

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
    fn the_gallery_stands_16_px_above_the_dock_centred_on_it() {
        assert_eq!(
            gallery_rect(&anchor(960, 1.0), CARD, false),
            (622, 646, 676, 378)
        );
        assert_eq!(
            gallery_rect(&anchor(960, 1.0), CARD, true),
            (630, 646, 660, 350)
        );
    }

    #[test]
    fn at_125_percent_the_gap_scales() {
        assert_eq!(
            gallery_rect(&anchor(960, 1.25), CARD, true),
            (548, 554, 825, 438)
        );
    }

    #[test]
    fn a_gallery_near_the_left_edge_stays_on_the_screen() {
        assert_eq!(gallery_rect(&anchor(100, 1.0), CARD, true).0, 0);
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
