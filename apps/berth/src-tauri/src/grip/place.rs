//! Where the resize handle and its label stand. Like the pill, they follow the screen's
//! scale, not the widget scale.

use berth_core::layout::Rect;

/// Side of the handle, in logical pixels.
const SIDE: f64 = 30.0;

/// How far the handle passes the tile's right and bottom edges, in logical pixels.
const BEYOND: f64 = 13.0;

/// The label's width and height, in logical pixels.
const LABEL: (f64, f64) = (180.0, 30.0);

/// The handle on the bottom right corner of `tile` (its card, physical pixels), at screen
/// scale `dpi`. On a tile at the edge of the screen it may pass that edge by a few pixels:
/// most of it stays in reach.
pub fn grip_rect(tile: Rect, dpi: f64) -> Rect {
    let (side, beyond) = (px(SIDE * dpi), px(BEYOND * dpi));
    Rect {
        x: tile.x + tile.w + beyond - side,
        y: tile.y + tile.h + beyond - side,
        w: side,
        h: side,
    }
}

/// The label in the middle of `target`, the card the tile would have.
pub fn label_rect(target: Rect, dpi: f64) -> Rect {
    let (w, h) = (px(LABEL.0 * dpi), px(LABEL.1 * dpi));
    Rect {
        x: target.x + (target.w - w) / 2,
        y: target.y + (target.h - h) / 2,
        w,
        h,
    }
}

/// A length in physical pixels, rounded.
fn px(v: f64) -> i32 {
    v.round() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    const TILE: Rect = Rect {
        x: 100,
        y: 100,
        w: 142,
        h: 150,
    };

    fn r(x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect { x, y, w, h }
    }

    #[test]
    fn the_handle_passes_the_corner_by_13_pixels() {
        assert_eq!(grip_rect(TILE, 1.0), r(225, 233, 30, 30));
        assert_eq!(grip_rect(TILE, 2.0), r(208, 216, 60, 60));
    }

    #[test]
    fn the_label_is_centred_on_the_target() {
        assert_eq!(label_rect(r(100, 100, 298, 314), 1.0), r(159, 242, 180, 30));
        // Wider than a small tile: it passes both sides alike.
        assert_eq!(label_rect(TILE, 1.0), r(81, 160, 180, 30));
        assert_eq!(label_rect(r(0, 0, 600, 600), 1.5), r(165, 277, 270, 45));
    }
}
