//! Where the size pill stands: centred on its tile's bottom edge and straddling it, half
//! outside (mockup `Main.dc.html:73`, `bottom: -14px`), clear of the resize handle.

use berth_core::layout::Rect;

use crate::menu::CardSize;

/// How far the pill hangs outside its tile's edge, in logical pixels.
pub const OVERHANG: f64 = 14.0;

/// The gap kept between the pill and the resize handle, in logical pixels.
const GRIP_GAP: f64 = 4.0;

/// The pill window's rectangle `(x, y, w, h)` in physical pixels, for a `card` measured
/// by the view (logical pixels) under tile rectangle `tile`, at screen scale `dpi`. The
/// pill is chrome like the menus: it follows the screen's scale, not the widget scale.
///
/// It stays inside `work`, the screen's work area, and left of `grip`, the tile's resize
/// handle when it has one. Without the width for both, it straddles the tile's top edge.
pub fn pill_rect(
    tile: Rect,
    card: CardSize,
    dpi: f64,
    grip: Option<Rect>,
    work: Rect,
) -> (i32, i32, i32, i32) {
    let card = card.clamped();
    let (w, h) = (px(card.width * dpi), px(card.height * dpi));
    let centred = tile.x + (tile.w - w) / 2;
    let overhang = px(OVERHANG * dpi);
    let inside = |x: i32, y: i32| Rect {
        x: x.min(work.x + work.w - w).max(work.x),
        y: y.min(work.y + work.h - h).max(work.y),
        w,
        h,
    };
    let bottom = tile.y + tile.h + overhang - h;
    let rect = match grip {
        None => inside(centred, bottom),
        Some(grip) => {
            let beside = inside(centred.min(grip.x - px(GRIP_GAP * dpi) - w), bottom);
            if beside.intersects(&grip) {
                inside(centred, tile.y - overhang)
            } else {
                beside
            }
        }
    };
    (rect.x, rect.y, rect.w, rect.h)
}

/// A length in physical pixels, rounded.
fn px(v: f64) -> i32 {
    v.round() as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grip::place::grip_rect;
    use berth_core::layout::{Cell, Grid, Size};

    const CARD: CardSize = CardSize {
        width: 132.0,
        height: 32.0,
    };

    const WORK: Rect = Rect {
        x: 0,
        y: 0,
        w: 1920,
        h: 1040,
    };

    #[test]
    fn the_pill_straddles_the_tile_s_bottom_edge() {
        let tile = Rect {
            x: 100,
            y: 100,
            w: 142,
            h: 150,
        };
        assert_eq!(pill_rect(tile, CARD, 1.0, None, WORK), (105, 232, 132, 32));
    }

    #[test]
    fn at_150_percent_the_overhang_scales() {
        let tile = Rect {
            x: 0,
            y: 0,
            w: 213,
            h: 225,
        };
        assert_eq!(pill_rect(tile, CARD, 1.5, None, WORK), (7, 198, 198, 48));
    }

    #[test]
    fn beside_the_handle_the_pill_ends_4_pixels_before_it() {
        let tile = Rect {
            x: 400,
            y: 100,
            w: 142,
            h: 150,
        };
        let grip = grip_rect(tile, 1.0);
        let (x, y, w, _) = pill_rect(tile, CARD, 1.0, Some(grip), WORK);
        assert_eq!((x + w, y), (grip.x - 4, 232));
        // Wide enough: centred as without a handle.
        let wide = Rect { w: 298, ..tile };
        let grip = grip_rect(wide, 1.0);
        assert_eq!(
            pill_rect(wide, CARD, 1.0, Some(grip), WORK),
            pill_rect(wide, CARD, 1.0, None, WORK)
        );
    }

    #[test]
    fn without_the_width_the_pill_straddles_the_top_edge() {
        let tile = Rect {
            x: 24,
            y: 100,
            w: 142,
            h: 150,
        };
        let six = CardSize {
            width: 258.0,
            height: 32.0,
        };
        let grip = grip_rect(tile, 1.0);
        assert_eq!(
            pill_rect(tile, six, 1.0, Some(grip), WORK),
            (0, 86, 258, 32)
        );
    }

    #[test]
    fn the_pill_never_touches_the_handle_nor_leaves_the_work_area() {
        for dpi in [1.0, 1.25, 1.5] {
            for pct in [75, 100, 150] {
                let grid = Grid::for_work_area(WORK, dpi, pct);
                for width in [132.0, 258.0] {
                    let card = CardSize {
                        width,
                        height: 32.0,
                    };
                    for size in [Size::SMALL, Size::WIDE] {
                        let last = grid.cols - size.cells().0;
                        for col in [0, grid.cols / 2, last] {
                            for row in [0, grid.rows - 1] {
                                let tile = grid.tile_rect(Cell { col, row }, size);
                                let grip = grip_rect(tile, dpi);
                                let (x, y, w, h) = pill_rect(tile, card, dpi, Some(grip), WORK);
                                let at = format!("{dpi} {pct} % {width} {size} {col} {row}");
                                assert!(!Rect { x, y, w, h }.intersects(&grip), "{at}");
                                assert!(x >= 0 && y >= 0, "{at}");
                                assert!(x + w <= WORK.w && y + h <= WORK.h, "{at}");
                            }
                        }
                    }
                }
            }
        }
    }
}
