//! Where the menu window goes: from the cursor, the card's size and the monitors.
//!
//! Pure geometry, tested without windows; `menu` applies the result.

use berth_shell::Monitor;

use super::target::CardSize;

/// A window rectangle (x, y, width, height) in physical pixels.
pub type Rect = (i32, i32, i32, i32);

/// Logical margin of the window around the card, where its shadow
/// (`0 20px 40px -12px`) falls: 8 px on each side, 28 px below, none above.
const MARGIN: (f64, f64) = (8.0, 28.0);

/// Logical gap between a dock menu's card and the top of the dock's plate.
const DOCK_GAP: f64 = 8.0;

/// The window's margin (each side, below) for a window that wears glass or not: a glass
/// card's window is the card alone, since Windows blurs the whole window (like a tile,
/// `layout::window_margin`).
pub(crate) fn margin(glass: bool) -> (f64, f64) {
    if glass {
        (0.0, 0.0)
    } else {
        MARGIN
    }
}

/// Where the menu window goes, as (x, y, width, height) in physical pixels.
///
/// The window is the `card` plus its margin ([`margin`]: none for a window that wears
/// `glass`), at the scale of the monitor under the cursor (the primary one, else the
/// first, when the cursor is on none). Below the cursor (a tile), the card's top-left
/// corner goes to the cursor. Above it (the dock), the card is centred on the cursor and
/// its bottom edge goes [`DOCK_GAP`] above `dock_top`, the top of the dock's plate under
/// the cursor, or above the cursor when that is higher: Windows' work area runs over the
/// dock, which is no app bar (ADR 0011), so it cannot keep the menu off the dock. With
/// no `dock_top`, the card ends where origin/main put it, its shadow's margin above the
/// cursor. Either way the window is then kept inside that monitor's work area. `None`
/// without any monitor.
pub fn menu_rect(
    cursor: (i32, i32),
    card: CardSize,
    above: bool,
    glass: bool,
    dock_top: Option<i32>,
    monitors: &[Monitor],
) -> Option<Rect> {
    let margin = margin(glass);
    let contains = |m: &&Monitor| {
        let (x, y, w, h) = m.bounds;
        (x..x + w).contains(&cursor.0) && (y..y + h).contains(&cursor.1)
    };
    let monitor = monitors
        .iter()
        .find(contains)
        .or_else(|| monitors.iter().find(|m| m.primary))
        .or_else(|| monitors.first())?;
    let px = |logical: f64| (logical * monitor.dpi_scale).round() as i32;
    let (w, h) = (px(card.width + 2.0 * margin.0), px(card.height + margin.1));
    let (x, y) = if above {
        let bottom = match dock_top {
            Some(top) => cursor.1.min(top) - px(DOCK_GAP),
            None => cursor.1 - px(MARGIN.1),
        };
        (
            cursor.0 - px(margin.0 + card.width / 2.0),
            bottom - px(card.height),
        )
    } else {
        (cursor.0 - px(margin.0), cursor.1)
    };
    let (wx, wy, ww, wh) = monitor.work;
    // `max` last: a menu larger than the work area keeps its top-left corner inside it.
    let x = x.min(wx + ww - w).max(wx);
    let y = y.min(wy + wh - h).max(wy);
    Some((x, y, w, h))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tile menu's card: 232 × 212, so a 248 × 240 window.
    const TILE: CardSize = CardSize {
        width: 232.0,
        height: 212.0,
    };

    /// A dock menu's card: 220 wide.
    const DOCK: CardSize = CardSize {
        width: 220.0,
        height: 160.0,
    };

    /// The bench's primary screen: 3840 × 2160 at 125 %, the dock reserving 85 px below.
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

    /// The bench's portrait screen, left of the primary: 2160 × 3840 at 150 %.
    fn portrait() -> Monitor {
        Monitor {
            id: "portrait".into(),
            device: r"\\.\DISPLAY2".into(),
            bounds: (-2160, 0, 2160, 3840),
            work: (-2160, 0, 2160, 3792),
            dpi_scale: 1.5,
            primary: false,
        }
    }

    fn bench() -> Vec<Monitor> {
        vec![portrait(), primary()]
    }

    #[test]
    fn a_glass_window_is_the_card_alone() {
        assert_eq!(margin(false), (8.0, 28.0));
        assert_eq!(margin(true), (0.0, 0.0));
        // The tile menu below the cursor: its corner on the cursor, the window the card.
        assert_eq!(
            menu_rect((1000, 800), TILE, false, true, None, &bench()),
            Some((1000, 800, 290, 265))
        );
        // The dock menu above it: centred on the cursor, its card where an opaque one's
        // is, 28 logical px (35 at 125 %) above the cursor.
        assert_eq!(
            menu_rect((1920, 1000), DOCK, true, true, None, &bench()),
            Some((1920 - 138, 1000 - 35 - 200, 275, 200))
        );
    }

    /// The bench's primary screen as Windows gave it on 2026-12-16: the dock is no app bar
    /// (ADR 0011), so the work area runs down to the screen's bottom, over the dock.
    fn primary_full() -> Monitor {
        Monitor {
            work: (0, 40, 3840, 2120),
            ..primary()
        }
    }

    /// The bottom edge of the card in a menu window `rect` of `card` at `scale`.
    fn card_bottom(rect: Rect, card: CardSize, scale: f64) -> i32 {
        rect.1 + (card.height * scale).round() as i32
    }

    #[test]
    fn a_dock_menu_card_ends_above_the_dock_plate_with_or_without_glass() {
        // The bench: the plate's top at y = 2092, the right-click on an icon at y = 2118.
        let plate_top = 2092;
        for glass in [false, true] {
            for cursor_y in [2118, 2150, 2093] {
                let rect = menu_rect(
                    (1800, cursor_y),
                    DOCK,
                    true,
                    glass,
                    Some(plate_top),
                    &[primary_full()],
                )
                .expect("rect");
                // 8 logical px (10 at 125 %) between the card and the plate.
                assert_eq!(
                    card_bottom(rect, DOCK, 1.25),
                    plate_top - 10,
                    "glass={glass} cursor_y={cursor_y}"
                );
            }
        }
    }

    #[test]
    fn a_dock_menu_opened_above_the_plate_ends_above_the_cursor() {
        for glass in [false, true] {
            let rect = menu_rect(
                (1800, 2000),
                DOCK,
                true,
                glass,
                Some(2092),
                &[primary_full()],
            )
            .unwrap();
            assert_eq!(card_bottom(rect, DOCK, 1.25), 1990, "glass={glass}");
        }
    }

    #[test]
    fn without_a_dock_the_card_keeps_todays_shadow_gap_above_the_cursor() {
        // origin/main's window ended at the cursor, its card 28 logical px above it.
        for glass in [false, true] {
            let rect = menu_rect((1800, 2118), DOCK, true, glass, None, &[primary_full()]).unwrap();
            assert_eq!(card_bottom(rect, DOCK, 1.25), 2118 - 35, "glass={glass}");
        }
    }

    #[test]
    fn card_corner_goes_to_the_cursor_at_the_monitor_scale() {
        // 248 × 240 at 125 % = 310 × 300; the card starts 8 × 1.25 = 10 px into the window.
        assert_eq!(
            menu_rect((1000, 800), TILE, false, false, None, &bench()),
            Some((990, 800, 310, 300))
        );
    }

    #[test]
    fn kept_inside_the_right_edge() {
        assert_eq!(
            menu_rect((3830, 800), TILE, false, false, None, &bench()),
            Some((3530, 800, 310, 300))
        );
    }

    #[test]
    fn kept_above_the_bottom_of_the_work_area() {
        // The work area ends at 40 + 2035 = 2075.
        assert_eq!(
            menu_rect((1000, 2050), TILE, false, false, None, &bench()),
            Some((990, 1775, 310, 300))
        );
    }

    #[test]
    fn negative_x_monitor_uses_its_own_scale_and_edges() {
        // 248 × 240 at 150 % = 372 × 360; right edge at x = 0, work area bottom at 3792.
        assert_eq!(
            menu_rect((-100, 3700), TILE, false, false, None, &bench()),
            Some((-372, 3432, 372, 360))
        );
    }

    #[test]
    fn kept_inside_the_left_edge_of_the_negative_x_monitor() {
        // The card would start at -2160, its window 12 px further left.
        assert_eq!(
            menu_rect((-2160, 500), TILE, false, false, None, &bench()),
            Some((-2160, 500, 372, 360))
        );
    }

    #[test]
    fn cursor_on_no_monitor_falls_back_to_the_primary() {
        assert_eq!(
            menu_rect((-5000, -5000), TILE, false, false, None, &bench()),
            Some((0, 40, 310, 300))
        );
    }

    #[test]
    fn no_monitor_no_rect() {
        assert_eq!(menu_rect((0, 0), TILE, false, false, None, &[]), None);
    }

    #[test]
    fn a_dock_menu_is_centred_on_the_cursor_right_above_the_dock() {
        // 236 × 188 at 125 % = 295 × 235. The cursor is on an icon in the dock's strip
        // (2075..2160): the window ends where the work area does, at 2075.
        assert_eq!(
            menu_rect((1920, 2120), DOCK, true, false, None, &bench()),
            Some((1920 - 148, 2075 - 235, 295, 235))
        );
    }

    #[test]
    fn a_dock_menu_at_the_screen_edge_stays_inside_it() {
        assert_eq!(
            menu_rect((3835, 2120), DOCK, true, false, None, &bench()),
            Some((3840 - 295, 1840, 295, 235))
        );
    }

    #[test]
    fn a_dock_menu_above_the_work_area_bottom_ends_at_the_cursor() {
        assert_eq!(
            menu_rect((1920, 1000), DOCK, true, false, None, &bench()),
            Some((1772, 765, 295, 235))
        );
    }
}
