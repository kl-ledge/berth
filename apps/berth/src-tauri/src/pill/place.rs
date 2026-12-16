//! Where the size pill stands: centred on its tile's bottom edge and straddling it, half
//! outside (mockup `Main.dc.html:73`, `bottom: -14px`).

use berth_core::layout::Rect;

use crate::menu::CardSize;

/// How far the pill hangs below its tile's bottom edge, in logical pixels.
pub const OVERHANG: f64 = 14.0;

/// The pill window's rectangle `(x, y, w, h)` in physical pixels, for a `card` measured
/// by the view (logical pixels) under tile rectangle `tile`, at screen scale `dpi`. The
/// pill is chrome like the menus: it follows the screen's scale, not the widget scale.
pub fn pill_rect(tile: Rect, card: CardSize, dpi: f64) -> (i32, i32, i32, i32) {
    let card = card.clamped();
    let w = px(card.width * dpi);
    let h = px(card.height * dpi);
    let x = tile.x + (tile.w - w) / 2;
    let y = tile.y + tile.h + px(OVERHANG * dpi) - h;
    (x, y, w, h)
}

/// A length in physical pixels, rounded.
fn px(v: f64) -> i32 {
    v.round() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    const CARD: CardSize = CardSize {
        width: 132.0,
        height: 32.0,
    };

    #[test]
    fn the_pill_straddles_the_tile_s_bottom_edge() {
        let tile = Rect {
            x: 100,
            y: 100,
            w: 142,
            h: 150,
        };
        assert_eq!(pill_rect(tile, CARD, 1.0), (105, 232, 132, 32));
    }

    #[test]
    fn at_150_percent_the_overhang_scales() {
        let tile = Rect {
            x: 0,
            y: 0,
            w: 213,
            h: 225,
        };
        assert_eq!(pill_rect(tile, CARD, 1.5), (7, 198, 198, 48));
    }
}
