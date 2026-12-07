//! The screen edges that act as drop zones for a window dragged by its title
//! bar, and the place each part of an edge gives.
//!
//! Pure and stateless: it answers for one pointer position. Telling a drag
//! from a resize and waiting on a shared edge are `drag`'s job; this module
//! never reads the mouse or moves a window.

use super::thirds::Orientation;
use super::zone::{free_zone, PlaceKey};
use crate::layout::{MonitorInfo, Rect};

/// Width of the active band along a screen edge, in physical pixels.
///
/// 8 logical pixels scaled by `dpi_scale`, rounded.
pub fn edge_px(dpi_scale: f64) -> i32 {
    (8.0 * dpi_scale).round() as i32
}

/// A drop zone under the pointer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DragZone {
    /// Index of the screen in the slice given to [`zone_at`] or
    /// [`drop_zone_at`](super::drop_zone_at).
    pub monitor: usize,
    /// Place the window would take.
    pub key: PlaceKey,
    /// Another screen touches this edge at the pointer, so the zone waits for
    /// [`SHARED_EDGE_DWELL_MS`](super::SHARED_EDGE_DWELL_MS) before acting.
    /// Always false for a drop zone under Ctrl.
    pub shared_edge: bool,
}

pub(super) fn contains(r: Rect, (x, y): (i32, i32)) -> bool {
    x >= r.x && x < r.x + r.w && y >= r.y && y < r.y + r.h
}

/// Place given by the left or right band at height `y` of the free zone.
fn side_key(left: bool, y: i32, free: Rect, orientation: Orientation) -> PlaceKey {
    let corner = match orientation {
        Orientation::Landscape => free.h / 4,
        Orientation::Portrait => free.h / 8,
    };
    let pick = |l: PlaceKey, r: PlaceKey| if left { l } else { r };
    if y < free.y + corner {
        pick(PlaceKey::TopLeft, PlaceKey::TopRight)
    } else if y >= free.y + free.h - corner {
        pick(PlaceKey::BottomLeft, PlaceKey::BottomRight)
    } else if orientation == Orientation::Landscape {
        pick(PlaceKey::LeftHalf, PlaceKey::RightHalf)
    } else if y < free.y + free.h / 3 {
        PlaceKey::FirstThird
    } else if y < free.y + 2 * (free.h / 3) {
        PlaceKey::MiddleThird
    } else {
        PlaceKey::LastThird
    }
}

/// The zone under `cursor`, ignoring any dwell.
///
/// Heights are taken on the free zone (the part above `dock`). On a landscape
/// screen, the left and right edges give a quarter when the pointer is in the
/// top or bottom quarter of the free zone, and a half between. On a portrait
/// screen, they give a quarter in the top or bottom eighth, and between them
/// the third under the pointer: `FirstThird` above one third of the height,
/// `MiddleThird` above two thirds, `LastThird` below. The top edge, away from
/// the side edges, gives `Fill`; the bottom edge gives nothing. `None` when the
/// pointer is not in a zone or on any screen.
pub fn zone_at(
    cursor: (i32, i32),
    monitors: &[MonitorInfo],
    dock: Option<Rect>,
) -> Option<DragZone> {
    let (monitor, m) = monitors
        .iter()
        .enumerate()
        .find(|(_, m)| contains(m.bounds, cursor))?;
    let (b, t) = (m.bounds, edge_px(m.dpi_scale));
    let (x, y) = cursor;
    let touches = |other: &MonitorInfo, on_line: bool| on_line && other.id != m.id;
    let shares_column = |o: &MonitorInfo| x >= o.bounds.x && x < o.bounds.x + o.bounds.w;
    let shares_row = |o: &MonitorInfo| y >= o.bounds.y && y < o.bounds.y + o.bounds.h;

    let (key, shared_edge) = if x < b.x + t || x >= b.x + b.w - t {
        let left = x < b.x + t;
        let side = side_key(left, y, free_zone(m, dock), Orientation::of(b));
        let shared = monitors.iter().any(|o| {
            let abuts = if left {
                o.bounds.x + o.bounds.w == b.x
            } else {
                o.bounds.x == b.x + b.w
            };
            touches(o, abuts && shares_row(o))
        });
        (side, shared)
    } else if y < b.y + t {
        let shared = monitors
            .iter()
            .any(|o| touches(o, o.bounds.y + o.bounds.h == b.y && shares_column(o)));
        (PlaceKey::Fill, shared)
    } else {
        return None;
    };
    Some(DragZone {
        monitor,
        key,
        shared_edge,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::placement::fixtures::{portrait, primary, DOCK};

    fn ms() -> Vec<MonitorInfo> {
        vec![primary(), portrait()]
    }

    #[test]
    fn edge_width_follows_the_scale() {
        assert_eq!((edge_px(1.0), edge_px(1.25), edge_px(1.5)), (8, 10, 12));
    }

    #[test]
    fn portrait_left_edge_is_outer() {
        let z = zone_at((-2158, 1500), &ms(), Some(DOCK)).unwrap();
        assert_eq!(
            (z.monitor, z.key, z.shared_edge),
            (1, PlaceKey::MiddleThird, false)
        );
    }

    #[test]
    fn quarters_are_taken_on_the_free_zone_not_the_screen() {
        let m = ms();
        let free = free_zone(&m[0], Some(DOCK));
        let q = free.h / 4;
        let at = |y| zone_at((3836, y), &m, Some(DOCK)).map(|z| z.key);
        assert_eq!(at(free.y + q - 1), Some(PlaceKey::TopRight));
        assert_eq!(at(free.y + q), Some(PlaceKey::RightHalf));
        assert_eq!(at(free.y + free.h - q - 1), Some(PlaceKey::RightHalf));
        assert_eq!(at(free.y + free.h - q), Some(PlaceKey::BottomRight));
    }

    #[test]
    fn shared_edges_are_those_another_screen_touches_at_the_pointer() {
        let m = ms();
        assert!(zone_at((3, 1000), &m, None).unwrap().shared_edge);
        assert!(zone_at((-3, 1000), &m, None).unwrap().shared_edge);
        assert!(!zone_at((3836, 1000), &m, None).unwrap().shared_edge);
    }

    #[test]
    fn a_pointer_outside_every_screen_has_no_zone() {
        assert_eq!(zone_at((10_000, 10), &ms(), None), None);
    }

    #[test]
    fn portrait_side_band_gives_corners_then_thirds() {
        let m = ms();
        let at = |y| zone_at((-2158, y), &m, Some(DOCK)).map(|z| z.key);
        assert_eq!(at(521), Some(PlaceKey::TopLeft));
        assert_eq!(at(522), Some(PlaceKey::FirstThird));
        assert_eq!(at(1311), Some(PlaceKey::FirstThird));
        assert_eq!(at(1312), Some(PlaceKey::MiddleThird));
        assert_eq!(at(2575), Some(PlaceKey::MiddleThird));
        assert_eq!(at(2576), Some(PlaceKey::LastThird));
        assert_eq!(at(3365), Some(PlaceKey::LastThird));
        assert_eq!(at(3366), Some(PlaceKey::BottomLeft));
    }

    #[test]
    fn portrait_right_edge_is_shared_with_the_primary() {
        let z = zone_at((-3, 1900), &ms(), Some(DOCK)).unwrap();
        assert_eq!(
            (z.monitor, z.key, z.shared_edge),
            (1, PlaceKey::MiddleThird, true)
        );
        assert_eq!(
            zone_at((-3, 300), &ms(), Some(DOCK)).map(|z| z.key),
            Some(PlaceKey::TopRight)
        );
    }

    #[test]
    fn portrait_top_edge_fills_and_bottom_edge_gives_nothing() {
        assert_eq!(
            zone_at((-1000, 2), &ms(), Some(DOCK)).map(|z| z.key),
            Some(PlaceKey::Fill)
        );
        assert_eq!(zone_at((-1000, 3835), &ms(), Some(DOCK)), None);
    }

    #[test]
    fn landscape_never_offers_a_third() {
        let m = ms();
        let free = free_zone(&m[0], Some(DOCK));
        for y in (free.y..free.y + free.h).step_by(7) {
            let key = zone_at((3836, y), &m, Some(DOCK)).map(|z| z.key);
            assert!(
                matches!(
                    key,
                    Some(PlaceKey::TopRight | PlaceKey::RightHalf | PlaceKey::BottomRight)
                ),
                "y = {y}: {key:?}"
            );
        }
    }
}
