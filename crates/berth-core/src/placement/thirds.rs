//! Thirds of a free zone, along the screen's long side: side by side on a
//! landscape screen, stacked on a portrait one.
//!
//! It computes visible frames only. It does not pick a screen, read the mouse
//! or convert to the outer rectangle Windows wants (see `frame`).

use crate::layout::Rect;

/// How a screen is laid out, which decides the axis its thirds follow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Orientation {
    /// Wider than tall, or square: thirds sit side by side.
    Landscape,
    /// Taller than wide: thirds stack from top to bottom.
    Portrait,
}

impl Orientation {
    /// Orientation of a screen from its bounds; a square screen is landscape.
    pub fn of(bounds: Rect) -> Orientation {
        if bounds.h > bounds.w {
            Orientation::Portrait
        } else {
            Orientation::Landscape
        }
    }
}

/// Visible frame covering `count` thirds (1 or 2) from third `first` (0, 1 or
/// 2) along the split axis, with `margin` between pieces and to the zone edge.
///
/// The axis holds `len - 4 * margin` pixels for three pieces. The remainder of
/// the division by three goes one pixel at a time to the last pieces, so the
/// pieces tile the zone exactly and differ by at most 1 px. Lengths never drop
/// below 1 px, even on a zone smaller than its margins.
///
/// # Panics
///
/// When `count` is not 1 or 2, or the pieces run past the third third
/// (`first + count > 3`).
pub(crate) fn span(
    zone: Rect,
    margin: i32,
    orientation: Orientation,
    first: usize,
    count: usize,
) -> Rect {
    let (start, len, cross_start, cross_len) = match orientation {
        Orientation::Landscape => (zone.x, zone.w, zone.y, zone.h),
        Orientation::Portrait => (zone.y, zone.h, zone.x, zone.w),
    };
    assert!(
        (1..=2).contains(&count) && first + count <= 3,
        "no such thirds: {count} from {first}"
    );
    let inner = (len - 4 * margin).max(3);
    let (base, rem) = (inner / 3, inner % 3);
    let lens = [
        base,
        base + i32::from(rem >= 2),
        base + i32::from(rem >= 1),
    ];
    let s0 = start + margin;
    let s1 = s0 + lens[0] + margin;
    let starts = [s0, s1, s1 + lens[1] + margin];
    let last = first + count - 1;
    let (axis_start, axis_len) = (starts[first], starts[last] + lens[last] - starts[first]);
    let (across_start, across_len) = (cross_start + margin, (cross_len - 2 * margin).max(1));
    match orientation {
        Orientation::Landscape => Rect {
            x: axis_start,
            y: across_start,
            w: axis_len,
            h: across_len,
        },
        Orientation::Portrait => Rect {
            x: across_start,
            y: axis_start,
            w: across_len,
            h: axis_len,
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

    fn r(x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect { x, y, w, h }
    }

    fn all(z: Rect, m: i32, o: Orientation) -> [Rect; 5] {
        [
            span(z, m, o, 0, 1),
            span(z, m, o, 1, 1),
            span(z, m, o, 2, 1),
            span(z, m, o, 0, 2),
            span(z, m, o, 1, 2),
        ]
    }

    #[test]
    fn orientation_comes_from_the_bounds() {
        assert_eq!(Orientation::of(r(0, 0, 3840, 2160)), Orientation::Landscape);
        assert_eq!(
            Orientation::of(r(-2160, 0, 2160, 3840)),
            Orientation::Portrait
        );
        assert_eq!(Orientation::of(r(0, 0, 1000, 1000)), Orientation::Landscape);
    }

    #[test]
    fn thirds_side_by_side_on_the_primary_at_125() {
        assert_eq!(
            all(Z, 12, Orientation::Landscape),
            [
                r(12, 52, 1264, 2011),
                r(1288, 52, 1264, 2011),
                r(2564, 52, 1264, 2011),
                r(12, 52, 2540, 2011),
                r(1288, 52, 2540, 2011)
            ]
        );
    }

    #[test]
    fn thirds_stacked_on_the_portrait_screen_at_150() {
        assert_eq!(
            all(P, 15, Orientation::Portrait),
            [
                r(-2145, 63, 2130, 1244),
                r(-2145, 1322, 2130, 1244),
                r(-2145, 2581, 2130, 1244),
                r(-2145, 63, 2130, 2503),
                r(-2145, 1322, 2130, 2503)
            ]
        );
    }

    #[test]
    fn remainder_goes_to_the_last_thirds() {
        assert_eq!(
            all(Z, 7, Orientation::Landscape),
            [
                r(7, 47, 1270, 2021),
                r(1284, 47, 1271, 2021),
                r(2562, 47, 1271, 2021),
                r(7, 47, 2548, 2021),
                r(1284, 47, 2549, 2021)
            ]
        );
        assert_eq!(
            span(Z, 5, Orientation::Landscape, 1, 1),
            r(1283, 45, 1273, 2025)
        );
        assert_eq!(
            span(Z, 5, Orientation::Landscape, 2, 1),
            r(2561, 45, 1274, 2025)
        );
    }

    /// Start and length along the split axis, plus the same across it.
    fn axes(f: Rect, o: Orientation) -> (i32, i32, i32, i32) {
        match o {
            Orientation::Landscape => (f.x, f.w, f.y, f.h),
            Orientation::Portrait => (f.y, f.h, f.x, f.w),
        }
    }

    #[test]
    fn pieces_tile_the_zone_exactly() {
        for len in 3000..=3012 {
            for m in [0, 2, 5, 7, 10, 12, 15, 30] {
                for o in [Orientation::Landscape, Orientation::Portrait] {
                    let zone = match o {
                        Orientation::Landscape => r(0, 0, len, 1500),
                        Orientation::Portrait => r(0, 0, 1500, len),
                    };
                    let t = all(zone, m, o).map(|f| axes(f, o));
                    let end = |i: usize| t[i].0 + t[i].1;
                    assert_eq!(t[0].0, m);
                    assert_eq!(end(0) + m, t[1].0);
                    assert_eq!(end(1) + m, t[2].0);
                    assert_eq!(end(2), len - m);
                    assert!((0..=1).contains(&(t[1].1 - t[0].1)));
                    assert!((0..=1).contains(&(t[2].1 - t[1].1)));
                    assert_eq!((t[3].0, end(3)), (t[0].0, end(1)));
                    assert_eq!((t[4].0, end(4)), (t[1].0, end(2)));
                    for piece in t {
                        assert_eq!((piece.2, piece.3), (m, 1500 - 2 * m));
                    }
                }
            }
        }
    }

    #[test]
    fn margin_zero_thirds_touch() {
        let t = all(Z, 0, Orientation::Landscape);
        assert_eq!(
            (t[0].x, t[0].w, t[1].x, t[2].x, t[2].x + t[2].w),
            (0, 1280, 1280, 2560, 3840)
        );
    }

    #[test]
    fn tiny_zone_never_gives_an_empty_piece() {
        for o in [Orientation::Landscape, Orientation::Portrait] {
            for f in all(r(0, 0, 40, 30), 30, o) {
                assert!(f.w >= 1 && f.h >= 1, "{f:?}");
            }
        }
    }

    #[test]
    #[should_panic(expected = "no such thirds")]
    fn an_empty_span_panics() {
        span(Z, 0, Orientation::Landscape, 1, 0);
    }
}
