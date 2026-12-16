//! Where the panel window goes: under the strip of its bar, at the button that opened it,
//! and where its card grows from ([`origin_anchor`]).
//!
//! Pure geometry, tested without windows; `panel` applies the result.

use berth_shell::Monitor;

use crate::menu::{margin, CardSize, Rect};

/// The gap between the strip and the card, in logical pixels, as in the mockups.
const PANEL_GAP: f64 = 6.0;

/// Where the panel window goes, as (x, y, width, height) in physical pixels.
///
/// `anchor` is the left edge of the card and the top of the bar's strip, `bar_height` the
/// strip's height, both physical. The card's top goes [`PANEL_GAP`] under the strip, its left
/// edge on the anchor; the window is the `card` plus the menus' shadow margin
/// ([`margin`]: 8 px on each side and 28 px below, none under glass) at `monitor`'s
/// scale, then kept inside `monitor`'s work area, `max` last so that a card larger than
/// it keeps its top-left corner inside.
pub fn panel_rect(
    anchor: (i32, i32),
    card: CardSize,
    glass: bool,
    monitor: &Monitor,
    bar_height: i32,
) -> Rect {
    let margin = margin(glass);
    let px = |logical: f64| (logical * monitor.dpi_scale).round() as i32;
    let (w, h) = (px(card.width + 2.0 * margin.0), px(card.height + margin.1));
    let (x, y) = (
        anchor.0 - px(margin.0),
        anchor.1 + bar_height + px(PANEL_GAP),
    );
    let (wx, wy, ww, wh) = monitor.work;
    let x = x.min(wx + ww - w).max(wx);
    let y = y.min(wy + wh - h).max(wy);
    (x, y, w, h)
}

/// Where the panel's card grows from, in physical pixels on the screen: at the pointer's
/// x when the pointer is on the bar's `strip` (x, y, width, height), the click that opened
/// it, else at the card's left edge `card_x` (an opening from the keyboard); always on the
/// strip's bottom edge.
pub fn origin_anchor(
    pointer: Option<(i32, i32)>,
    strip: (i32, i32, i32, i32),
    card_x: i32,
) -> (i32, i32) {
    let (x, y, w, h) = strip;
    let on_strip = pointer.filter(|&(px, py)| (x..x + w).contains(&px) && (y..y + h).contains(&py));
    (on_strip.map_or(card_x, |(px, _)| px), y + h)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A card of 300 × 200 logical pixels.
    const CARD: CardSize = CardSize {
        width: 300.0,
        height: 200.0,
    };

    /// The bench's primary screen at 125 %: the bar's strip 0..40, the dock reserving
    /// 85 px below.
    fn primary() -> Monitor {
        Monitor {
            id: "primary".into(),
            device: r"\\.\DISPLAY1".into(),
            bounds: (0, 0, 3840, 2160),
            work: (0, 40, 3840, 2035),
            dpi_scale: 1.25,
            primary: true,
        }
    }

    /// The bench's portrait screen, left of the primary, at 150 %: the strip 0..48.
    fn portrait() -> Monitor {
        Monitor {
            id: "portrait".into(),
            device: r"\\.\DISPLAY2".into(),
            bounds: (-2160, 0, 2160, 3840),
            work: (-2160, 48, 2160, 3744),
            dpi_scale: 1.5,
            primary: false,
        }
    }

    #[test]
    fn the_card_hangs_6_px_under_the_strip_at_the_button_at_125_percent() {
        // 316 × 228 at 125 % = 395 × 285; the card starts 8 × 1.25 = 10 px into the window,
        // 6 × 1.25 = 7.5, rounded to 8 px, under the strip.
        assert_eq!(
            panel_rect((500, 0), CARD, false, &primary(), 40),
            (490, 48, 395, 285)
        );
        // Under glass the window is the card alone.
        assert_eq!(
            panel_rect((500, 0), CARD, true, &primary(), 40),
            (500, 48, 375, 250)
        );
    }

    #[test]
    fn a_panel_at_the_right_edge_is_pushed_left() {
        assert_eq!(
            panel_rect((3700, 0), CARD, false, &primary(), 40),
            (3840 - 395, 48, 395, 285)
        );
        assert_eq!(
            panel_rect((3700, 0), CARD, true, &primary(), 40),
            (3840 - 375, 48, 375, 250)
        );
    }

    #[test]
    fn a_portrait_secondary_monitor_at_150_percent_keeps_it_inside_its_work_area() {
        // 316 × 228 at 150 % = 474 × 342, 6 × 1.5 = 9 px under the 48 px strip.
        assert_eq!(
            panel_rect((-1000, 0), CARD, false, &portrait(), 48),
            (-1012, 57, 474, 342)
        );
        // Its right edge is x = 0.
        assert_eq!(
            panel_rect((-100, 0), CARD, false, &portrait(), 48),
            (-474, 57, 474, 342)
        );
        // Its left edge is x = -2160: the shadow margin does not cross it.
        assert_eq!(
            panel_rect((-2160, 0), CARD, false, &portrait(), 48),
            (-2160, 57, 474, 342)
        );
        // A card taller than the work area keeps its top under the strip.
        let tall = CardSize {
            width: 300.0,
            height: 3000.0,
        };
        assert_eq!(
            panel_rect((-1000, 0), tall, false, &portrait(), 48),
            (-1012, 48, 474, 4542)
        );
    }

    /// The primary's strip, 0..40 high across its width.
    const STRIP: (i32, i32, i32, i32) = (0, 0, 3840, 40);

    #[test]
    fn a_click_anchors_the_panel_at_the_pointer() {
        assert_eq!(origin_anchor(Some((520, 20)), STRIP, 500), (520, 40));
        // On the portrait screen's strip, left of the primary.
        assert_eq!(
            origin_anchor(Some((-990, 10)), (-2160, 0, 2160, 48), -1000),
            (-990, 48)
        );
    }

    #[test]
    fn a_keyboard_opening_anchors_it_at_the_card() {
        assert_eq!(origin_anchor(None, STRIP, 500), (500, 40));
        // The pointer away from the strip: below it, or on another screen.
        assert_eq!(origin_anchor(Some((520, 400)), STRIP, 500), (500, 40));
        assert_eq!(origin_anchor(Some((-990, 10)), STRIP, 500), (500, 40));
    }
}
