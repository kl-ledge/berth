//! The dock's preview panel: how wide its cards are, how tall it may be and where it goes.
//!
//! Logical values are at 100 % system scale, like `geometry`; the place is in physical
//! pixels. It does not know how the panel is drawn: the web view measures the card.

use serde::Serialize;

use crate::layout::{MonitorInfo, Rect};

use super::geometry::{icon_logical, physical};

/// How the panel lays its windows out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PreviewLayout {
    /// Thumbnails in a row, each `width` logical px wide.
    Cards {
        /// Card width, logical px.
        width: u32,
    },
    /// Titles in a column, when the cards would be too narrow.
    List,
}

/// The panel's card and its window (the card plus its shadow's margin: 8 px at the sides,
/// 12 below), physical px.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PreviewPlace {
    /// The card itself.
    pub panel: Rect,
    /// The card and its shadow's margin: the window to create.
    pub window: Rect,
}

/// Widest card, logical px.
const CARD_MAX: f64 = 220.0;
/// Narrowest card; under it the panel is a list.
const CARD_MIN: f64 = 140.0;
/// Logical gap between two cards.
const CARD_GAP: f64 = 2.0;
/// Logical padding of the row of cards, both sides together.
const CARD_ROW_PAD: f64 = 14.0;
/// Logical distance of the panel to the screen's sides and to the work area's top; also
/// the window's side margin, so a clamped window touches the edge without crossing it.
const SCREEN_MARGIN: f64 = 8.0;
/// Logical margin under the card for its shadow.
const SHADOW_BELOW: f64 = 12.0;

/// Logical distance from the screen's bottom to the card's bottom: it clears a magnified
/// icon (`1.625` icons) and the dock's float.
fn bottom_gap(dock_pct: u16) -> f64 {
    36.0 + 1.625 * icon_logical(dock_pct)
}

/// Cards as wide as the screen allows, at most 220 px; the list once they would be
/// under 140.
pub fn preview_layout(count: usize, monitor: &MonitorInfo) -> PreviewLayout {
    let count = count.max(1) as f64;
    let screen = f64::from(monitor.bounds.w) / monitor.dpi_scale;
    let room = screen - 2.0 * SCREEN_MARGIN - CARD_ROW_PAD - CARD_GAP * (count - 1.0);
    let width = (room / count).floor();
    if width < CARD_MIN {
        PreviewLayout::List
    } else {
        PreviewLayout::Cards {
            width: width.min(CARD_MAX) as u32,
        }
    }
}

/// The tallest card that fits between the work area's top (8 px kept) and the dock,
/// logical px.
pub fn preview_max_height(monitor: &MonitorInfo, dock_pct: u16) -> f64 {
    let scale = monitor.dpi_scale;
    let screen = f64::from(monitor.bounds.h) / scale;
    let top = f64::from(monitor.work.y - monitor.bounds.y) / scale + SCREEN_MARGIN;
    screen - bottom_gap(dock_pct) - top
}

/// The window's margin around the card, logical px: (each side, below). An opaque card
/// keeps room for its shadow; a glass card's window is the card alone, since Windows
/// blurs the whole window (like a tile, `layout::window_margin`).
pub fn preview_window_margin(glass: bool) -> (f64, f64) {
    if glass {
        (0.0, 0.0)
    } else {
        (SCREEN_MARGIN, SHADOW_BELOW)
    }
}

/// `center_x`: the icon's centre, physical px on the screen. `card`: logical width and
/// height. `glass`: the window wears glass, so it is the card alone
/// ([`preview_window_margin`]); the card still keeps 8 px from the screen's sides.
pub fn preview_place(
    center_x: i32,
    card: (f64, f64),
    monitor: &MonitorInfo,
    dock_pct: u16,
    glass: bool,
) -> PreviewPlace {
    let b = monitor.bounds;
    let (w, h) = (physical(card.0, monitor), physical(card.1, monitor));
    let side = physical(SCREEN_MARGIN, monitor);
    let (margin, shadow) = preview_window_margin(glass);
    let (margin, below) = (physical(margin, monitor), physical(shadow, monitor));
    // A card wider than the screen loses to its left edge, the `max` coming last.
    let x = (center_x - w / 2).min(b.x + b.w - side - w).max(b.x + side);
    let y = b.y + b.h - physical(bottom_gap(dock_pct), monitor) - h;
    PreviewPlace {
        panel: Rect { x, y, w, h },
        window: Rect {
            x: x - margin,
            y,
            w: w + 2 * margin,
            h: h + below,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::PreviewLayout::{Cards, List};
    use super::*;
    use crate::layout::MonitorId;

    fn r(x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect { x, y, w, h }
    }

    fn monitor(bounds: Rect, work: Rect, dpi_scale: f64) -> MonitorInfo {
        MonitorInfo {
            id: MonitorId("m".into()),
            bounds,
            work,
            dpi_scale,
            primary: true,
        }
    }

    fn wide() -> MonitorInfo {
        monitor(r(0, 0, 3840, 2160), r(0, 40, 3840, 2120), 1.25)
    }

    // The mockup's screen. Its work area starts at the top (brief: 304 = 400 − 88 − 8).
    fn narrow() -> MonitorInfo {
        monitor(r(0, 0, 860, 400), r(0, 0, 860, 400), 1.0)
    }

    #[test]
    fn cards_shrink_then_give_way_to_the_list() {
        assert_eq!(preview_layout(2, &narrow()), Cards { width: 220 });
        assert_eq!(preview_layout(5, &narrow()), Cards { width: 164 });
        assert_eq!(preview_layout(8, &narrow()), List);
        assert_eq!(preview_layout(21, &wide()), Cards { width: 142 });
        assert_eq!(preview_layout(22, &wide()), List);
    }

    #[test]
    fn the_panel_is_centred_on_the_icon_above_the_magnified_one() {
        let place = preview_place(1920, (456.0, 184.0), &wide(), 100, false);
        assert_eq!(place.panel, r(1635, 1820, 570, 230));
        assert_eq!(place.window, r(1625, 1820, 590, 245));
    }

    #[test]
    fn a_glass_window_is_the_card_alone() {
        assert_eq!(preview_window_margin(false), (8.0, 12.0));
        assert_eq!(preview_window_margin(true), (0.0, 0.0));
        let place = preview_place(1920, (456.0, 184.0), &wide(), 100, true);
        assert_eq!(place.panel, r(1635, 1820, 570, 230));
        assert_eq!(place.window, place.panel);
        // The card keeps its 8 px from the screen's side all the same.
        let left = preview_place(0, (456.0, 184.0), &wide(), 100, true);
        assert_eq!(left.window.x, 10);
    }

    #[test]
    fn it_stays_8_px_inside_the_screen() {
        let left = preview_place(0, (456.0, 184.0), &wide(), 100, false);
        assert_eq!(left.panel.x, 10);
        assert_eq!(left.window.x, 0);
        let right = preview_place(3840, (456.0, 184.0), &wide(), 100, false);
        assert_eq!(right.panel.x + right.panel.w, 3830);
        assert_eq!(right.window.x + right.window.w, 3840);
    }

    #[test]
    fn a_card_wider_than_the_screen_keeps_its_left_edge_on_screen() {
        let place = preview_place(430, (2000.0, 100.0), &narrow(), 100, false);
        assert_eq!(place.panel.x, 8);
    }

    #[test]
    fn a_screen_left_of_the_primary_keeps_its_own_coordinates() {
        let m = monitor(r(-2160, 0, 2160, 3840), r(-2160, 0, 2160, 3840), 1.5);
        let place = preview_place(-2150, (456.0, 184.0), &m, 100, false);
        assert_eq!(place.panel.x, -2160 + 12);
        let place = preview_place(-5, (456.0, 184.0), &m, 100, false);
        assert_eq!(place.panel.x + place.panel.w, -12);
        assert_eq!(place.panel.y + place.panel.h, 3840 - 132);
    }

    #[test]
    fn the_tallest_card_stays_under_the_top() {
        assert_eq!(preview_max_height(&wide(), 100), 1600.0);
        assert_eq!(preview_max_height(&narrow(), 100), 304.0);
    }

    #[test]
    fn a_layout_goes_to_typescript_tagged_by_kind() {
        let cards = serde_json::to_string(&Cards { width: 220 }).unwrap();
        assert_eq!(cards, r#"{"kind":"cards","width":220}"#);
        assert_eq!(serde_json::to_string(&List).unwrap(), r#"{"kind":"list"}"#);
    }
}
