//! The free zone cut into cells, for drawing the drop zones shown under Ctrl.
//!
//! The cuts are the band edges `drop` compares the pointer with, along the split axis
//! only, so each cell spans the zone across it and gives one place everywhere. It
//! neither draws nor picks a place for the pointer: that is `drop`'s.

use super::drop::{bands, drop_zone};
use super::thirds::Orientation;
use super::zone::PlaceKey;
use crate::layout::Rect;

/// One piece of the free zone where [`drop_zone`] gives the same place everywhere.
///
/// A side is `true` when it borders another place or the zone's edge: a side to
/// stroke. Adjacent cells never share a key; each is a maximal run of one place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DropCell {
    /// The cell, in physical pixels.
    pub rect: Rect,
    /// The place a drop anywhere in the cell gives.
    pub key: PlaceKey,
    /// Whether the top side borders another place or the zone's edge.
    pub top: bool,
    /// Whether the right side borders another place or the zone's edge.
    pub right: bool,
    /// Whether the bottom side borders another place or the zone's edge.
    pub bottom: bool,
    /// Whether the left side borders another place or the zone's edge.
    pub left: bool,
}

/// The cells of `zone`, in order along the split axis, at `dpi_scale` with `margin`
/// between placed windows.
///
/// A landscape zone is cut at its middle; a portrait one at `b0`, at both edges of the
/// halves band and at its middle, and at `b1`. The cuts are kept only strictly inside
/// the zone, and neighbours with the same place are merged: on a small portrait zone
/// the halves band passes `b0` and `b1`, and the middle third has no cell. An empty
/// zone has no cell.
pub fn drop_cells(
    zone: Rect,
    margin: i32,
    orientation: Orientation,
    dpi_scale: f64,
) -> Vec<DropCell> {
    let (start, len) = match orientation {
        Orientation::Landscape => (zone.x, zone.w),
        Orientation::Portrait => (zone.y, zone.h),
    };
    let end = start + len;
    let b = bands(zone, margin, orientation, dpi_scale);
    let mut cuts = match orientation {
        Orientation::Landscape => vec![b.c],
        Orientation::Portrait => vec![b.b0, b.c - b.half, b.c, b.c + b.half, b.b1],
    };
    cuts.retain(|&u| u > start && u < end);
    cuts.sort_unstable();
    cuts.dedup();
    let mut edges = vec![start];
    edges.extend(cuts);
    edges.push(end);
    let mut runs: Vec<(i32, i32, PlaceKey)> = Vec::new();
    for pair in edges.windows(2) {
        let (from, to) = (pair[0], pair[1]);
        let corner = match orientation {
            Orientation::Landscape => (from, zone.y),
            Orientation::Portrait => (zone.x, from),
        };
        let Some(key) = drop_zone(corner, zone, margin, orientation, dpi_scale) else {
            continue;
        };
        match runs.last_mut() {
            Some(run) if run.2 == key => run.1 = to,
            _ => runs.push((from, to, key)),
        }
    }
    let count = runs.len();
    runs.iter()
        .enumerate()
        .map(|(i, &(from, to, key))| {
            let before = i == 0 || runs[i - 1].2 != key;
            let after = i + 1 == count || runs[i + 1].2 != key;
            cell(zone, orientation, (from, to), key, (before, after))
        })
        .collect()
}

/// The cell from `from` to `to` along the split axis, spanning `zone` across it.
/// `before` and `after` stroke the sides along the axis; the sides across it are the
/// zone's edge.
fn cell(
    zone: Rect,
    orientation: Orientation,
    (from, to): (i32, i32),
    key: PlaceKey,
    (before, after): (bool, bool),
) -> DropCell {
    match orientation {
        Orientation::Landscape => DropCell {
            rect: Rect {
                x: from,
                w: to - from,
                ..zone
            },
            key,
            top: true,
            right: after,
            bottom: true,
            left: before,
        },
        Orientation::Portrait => DropCell {
            rect: Rect {
                y: from,
                h: to - from,
                ..zone
            },
            key,
            top: before,
            right: true,
            bottom: after,
            left: true,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const Z: Rect = Rect {
        x: 0,
        y: 40,
        w: 3840,
        h: 2035,
    };
    const P: Rect = Rect {
        x: -2160,
        y: 48,
        w: 2160,
        h: 3792,
    };
    const SMALL: Rect = Rect {
        x: 0,
        y: 0,
        w: 480,
        h: 640,
    };

    fn screens() -> [(Rect, i32, Orientation, f64); 2] {
        [
            (Z, 12, Orientation::Landscape, 1.25),
            (P, 15, Orientation::Portrait, 1.5),
        ]
    }

    fn contains(r: Rect, (x, y): (i32, i32)) -> bool {
        x >= r.x && x < r.x + r.w && y >= r.y && y < r.y + r.h
    }

    fn overlap(a: Rect, b: Rect) -> bool {
        a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
    }

    fn assert_tiles(zone: Rect, cells: &[DropCell]) {
        let mut area = 0i64;
        for (i, c) in cells.iter().enumerate() {
            let r = c.rect;
            assert!(r.w > 0 && r.h > 0, "{r:?}");
            assert!(contains(zone, (r.x, r.y)), "{r:?}");
            assert!(contains(zone, (r.x + r.w - 1, r.y + r.h - 1)), "{r:?}");
            for other in &cells[i + 1..] {
                assert!(!overlap(r, other.rect), "{r:?} and {:?}", other.rect);
            }
            area += i64::from(r.w) * i64::from(r.h);
        }
        assert_eq!(area, i64::from(zone.w) * i64::from(zone.h));
    }

    #[test]
    fn cells_tile_the_zone() {
        for (zone, margin, orientation, scale) in screens() {
            assert_tiles(zone, &drop_cells(zone, margin, orientation, scale));
        }
    }

    #[test]
    fn each_cell_is_one_place() {
        for (zone, margin, orientation, scale) in screens() {
            for c in drop_cells(zone, margin, orientation, scale) {
                let Rect { x, y, w, h } = c.rect;
                let (right, bottom) = (x + w - 1, y + h - 1);
                for corner in [(x, y), (right, y), (x, bottom), (right, bottom)] {
                    let got = drop_zone(corner, zone, margin, orientation, scale);
                    assert_eq!(got, Some(c.key), "{corner:?}");
                }
            }
        }
    }

    #[test]
    fn cells_follow_the_bands() {
        use PlaceKey::*;
        let land = drop_cells(Z, 12, Orientation::Landscape, 1.25);
        let got: Vec<(Rect, PlaceKey)> = land.iter().map(|c| (c.rect, c.key)).collect();
        let want = vec![
            (
                Rect {
                    x: 0,
                    y: 40,
                    w: 1920,
                    h: 2035,
                },
                LeftHalf,
            ),
            (
                Rect {
                    x: 1920,
                    y: 40,
                    w: 1920,
                    h: 2035,
                },
                RightHalf,
            ),
        ];
        assert_eq!(got, want);
        let port = drop_cells(P, 15, Orientation::Portrait, 1.5);
        let cuts: Vec<(i32, PlaceKey)> = port.iter().map(|c| (c.rect.y, c.key)).collect();
        assert_eq!(
            cuts,
            vec![
                (48, FirstThird),
                (1314, MiddleThird),
                (1764, TopHalf),
                (1944, BottomHalf),
                (2124, MiddleThird),
                (2573, LastThird),
            ]
        );
    }

    #[test]
    fn strokes_mark_where_the_place_changes() {
        let cells = drop_cells(Z, 12, Orientation::Landscape, 1.25);
        let at = |x, y| *cells.iter().find(|c| contains(c.rect, (x, y))).unwrap();
        let left = at(0, 40);
        assert_eq!(
            (left.key, left.top, left.right, left.bottom, left.left),
            (PlaceKey::LeftHalf, true, true, true, true)
        );
        let cells = drop_cells(P, 15, Orientation::Portrait, 1.5);
        let at = |x, y| *cells.iter().find(|c| contains(c.rect, (x, y))).unwrap();
        // The top half against the bottom half.
        assert!(at(-1000, 1943).bottom);
        // The middle third between the first third and the top half.
        assert!(at(-1000, 1500).top && at(-1000, 1500).bottom);
        assert!(at(-1000, 1500).left && at(-1000, 1500).right);
    }

    /// Ruling 29: the halves band covers `b0` and `b1`, and the merged cells give each
    /// place once.
    #[test]
    fn small_portrait_zone_has_no_middle_third_cell() {
        use PlaceKey::*;
        for margin in [0, 10, 24] {
            let cells = drop_cells(SMALL, margin, Orientation::Portrait, 1.0);
            let keys: Vec<PlaceKey> = cells.iter().map(|c| c.key).collect();
            assert_eq!(keys, vec![FirstThird, TopHalf, BottomHalf, LastThird]);
            assert_tiles(SMALL, &cells);
            let bounds: Vec<(i32, i32)> = cells.iter().map(|c| (c.rect.y, c.rect.h)).collect();
            assert_eq!(bounds, vec![(0, 200), (200, 120), (320, 120), (440, 200)]);
        }
    }

    #[test]
    fn an_empty_zone_has_no_cell() {
        let empty = Rect { h: 0, ..SMALL };
        assert!(drop_cells(empty, 0, Orientation::Portrait, 1.0).is_empty());
    }
}
