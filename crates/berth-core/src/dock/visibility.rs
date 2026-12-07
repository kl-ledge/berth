//! When the pointer brings back a dock hidden before a maximized window.
//!
//! A maximized window reaches the bottom of its screen and the dock steps aside for it;
//! without a way back, the dock would stay out of reach while such a window leads. This
//! module decides the reveal from the pointer alone. It does not read the pointer or
//! show the dock.

use crate::layout::Rect;

/// Physical pixels at the bottom of the screen that reveal the dock.
const EDGE: i32 = 2;

/// The next reveal state after reading the pointer at `cursor`.
///
/// The dock is revealed once the pointer touches the bottom `EDGE` pixels of `screen`,
/// horizontally inside it, and stays revealed until the pointer rises above `hover`, the
/// dock's hover rectangle. Anything else keeps `revealed`.
pub fn reveal_step(revealed: bool, cursor: (i32, i32), screen: Rect, hover: Rect) -> bool {
    let (x, y) = cursor;
    let in_screen = x >= screen.x && x < screen.x + screen.w;
    if in_screen && y >= screen.y + screen.h - EDGE {
        true
    } else if y < hover.y {
        false
    } else {
        revealed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reveal_starts_at_the_bottom_edge_and_ends_above_the_hover_rect() {
        let screen = Rect {
            x: 0,
            y: 0,
            w: 3840,
            h: 2160,
        };
        let hover = Rect {
            x: 1500,
            y: 1950,
            w: 840,
            h: 210,
        };
        assert!(!reveal_step(false, (2000, 2150), screen, hover));
        assert!(reveal_step(false, (2000, 2158), screen, hover));
        assert!(reveal_step(true, (2000, 1960), screen, hover));
        assert!(!reveal_step(true, (2000, 1949), screen, hover));
        assert!(!reveal_step(false, (-100, 2159), screen, hover));
    }
}
