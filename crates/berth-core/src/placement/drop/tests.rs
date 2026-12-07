use super::*;
use crate::placement::fixtures::{portrait, primary, DOCK};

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

fn on_primary(x: i32, y: i32) -> Option<PlaceKey> {
    drop_zone((x, y), Z, 12, Orientation::Landscape, 1.25)
}

fn on_portrait(x: i32, y: i32) -> Option<PlaceKey> {
    drop_zone((x, y), P, 15, Orientation::Portrait, 1.5)
}

#[test]
fn bands_in_physical_pixels() {
    for (scale, want) in [
        (1.0, (120, 48, 32, 24)),
        (1.25, (150, 60, 40, 30)),
        (1.5, (180, 72, 48, 36)),
    ] {
        let b = bands(Z, 12, Orientation::Landscape, scale);
        assert_eq!((b.corner, b.top, b.half, b.two_thirds), want, "{scale}");
    }
    let b = bands(Z, 12, Orientation::Landscape, 1.25);
    assert_eq!((b.b0, b.b1, b.c), (1282, 2558, 1920));
    let b = bands(P, 15, Orientation::Portrait, 1.5);
    assert_eq!((b.b0, b.b1, b.c), (1314, 2573, 1944));
}

#[test]
fn primary_test_points() {
    use PlaceKey::*;
    for (x, y, want) in [
        (100, 39, None),
        (100, 2075, None),
        (0, 40, Some(TopLeft)),
        (149, 189, Some(TopLeft)),
        (150, 189, Some(FirstThird)),
        (149, 190, Some(FirstThird)),
        (3689, 40, Some(Fill)),
        (3690, 40, Some(TopRight)),
        (0, 1924, Some(FirstThird)),
        (0, 1925, Some(BottomLeft)),
        (3839, 2074, Some(BottomRight)),
        (1000, 99, Some(Fill)),
        (1000, 100, Some(FirstThird)),
        (1920, 60, Some(Fill)),
        (1282, 60, Some(Fill)),
        (1251, 1000, Some(FirstThird)),
        (1252, 1000, Some(FirstTwoThirds)),
        (1311, 1000, Some(FirstTwoThirds)),
        (1312, 1000, Some(MiddleThird)),
        (1879, 1000, Some(MiddleThird)),
        (1880, 1000, Some(LeftHalf)),
        (1919, 1000, Some(LeftHalf)),
        (1920, 1000, Some(RightHalf)),
        (1959, 1000, Some(RightHalf)),
        (1960, 1000, Some(MiddleThird)),
        (1920, 2000, Some(RightHalf)),
        (2527, 1000, Some(MiddleThird)),
        (2528, 1000, Some(LastTwoThirds)),
        (2587, 1000, Some(LastTwoThirds)),
        (2588, 1000, Some(LastThird)),
        (100, 1000, Some(FirstThird)),
    ] {
        assert_eq!(on_primary(x, y), want, "({x}, {y})");
    }
}

#[test]
fn portrait_test_points() {
    use PlaceKey::*;
    for (x, y, want) in [
        (-1000, 47, None),
        (0, 1000, None),
        (-2160, 48, Some(TopLeft)),
        (-1981, 227, Some(TopLeft)),
        (-1980, 227, Some(FirstThird)),
        (-1981, 228, Some(FirstThird)),
        (-181, 48, Some(Fill)),
        (-180, 48, Some(TopRight)),
        (-2160, 3659, Some(LastThird)),
        (-2160, 3660, Some(BottomLeft)),
        (-1, 3839, Some(BottomRight)),
        (-1000, 119, Some(Fill)),
        (-1000, 120, Some(FirstThird)),
        (-1000, 1277, Some(FirstThird)),
        (-1000, 1278, Some(FirstTwoThirds)),
        (-1000, 1349, Some(FirstTwoThirds)),
        (-1000, 1350, Some(MiddleThird)),
        (-1000, 1895, Some(MiddleThird)),
        (-1000, 1896, Some(TopHalf)),
        (-1000, 1943, Some(TopHalf)),
        (-1000, 1944, Some(BottomHalf)),
        (-1000, 1991, Some(BottomHalf)),
        (-1000, 1992, Some(MiddleThird)),
        (-1000, 2536, Some(MiddleThird)),
        (-1000, 2537, Some(LastTwoThirds)),
        (-1000, 2608, Some(LastTwoThirds)),
        (-1000, 2609, Some(LastThird)),
        (-2100, 1000, Some(FirstThird)),
        (-1, 1900, Some(TopHalf)),
    ] {
        assert_eq!(on_portrait(x, y), want, "({x}, {y})");
    }
}

#[test]
fn landscape_never_gives_a_top_or_bottom_half() {
    for x in (0..3840).step_by(7) {
        for y in (40..2075).step_by(7) {
            let key = on_primary(x, y).unwrap();
            assert!(
                !matches!(key, PlaceKey::TopHalf | PlaceKey::BottomHalf | PlaceKey::Center),
                "({x}, {y}) gave {key:?}"
            );
        }
    }
}

#[test]
fn every_point_lies_in_the_frame_it_gives() {
    use crate::placement::{margin_px, target_rect};
    for (zone, orientation, scale) in [
        (Z, Orientation::Landscape, 1.25),
        (P, Orientation::Portrait, 1.5),
    ] {
        for gap in [0, 10, 24] {
            let m = margin_px(gap, scale);
            for x in (zone.x..zone.x + zone.w).step_by(9) {
                for y in (zone.y..zone.y + zone.h).step_by(9) {
                    let key = drop_zone((x, y), zone, m, orientation, scale).unwrap();
                    let f = target_rect(key, zone, m, orientation, zone);
                    let inside = x >= f.x - m
                        && x < f.x + f.w + m
                        && y >= f.y - m
                        && y < f.y + f.h + m;
                    assert!(inside, "({x}, {y}) gave {key:?}, frame {f:?}, margin {m}");
                }
            }
        }
    }
}

/// Each run of equal keys once, in order.
fn runs(keys: impl Iterator<Item = Option<PlaceKey>>) -> Vec<PlaceKey> {
    let mut out: Vec<PlaceKey> = Vec::new();
    for key in keys.flatten() {
        if out.last() != Some(&key) {
            out.push(key);
        }
    }
    out
}

#[test]
fn bands_keep_their_order_on_the_smallest_zone() {
    use PlaceKey::*;
    let along_x = [
        FirstThird,
        FirstTwoThirds,
        MiddleThird,
        LeftHalf,
        RightHalf,
        MiddleThird,
        LastTwoThirds,
        LastThird,
    ];
    let along_y = [
        Fill,
        FirstThird,
        FirstTwoThirds,
        MiddleThird,
        TopHalf,
        BottomHalf,
        MiddleThird,
        LastTwoThirds,
        LastThird,
    ];
    let wide = Rect {
        x: 0,
        y: 0,
        w: 640,
        h: 480,
    };
    let tall = Rect {
        x: 0,
        y: 0,
        w: 480,
        h: 640,
    };
    let land = Orientation::Landscape;
    let port = Orientation::Portrait;
    for gap in 0..=24 {
        let at = |zone: Rect, o, scale: f64, (x, y): (i32, i32), along_x: bool| {
            let m = crate::placement::margin_px(gap, scale);
            let (from, to) = if along_x {
                (zone.x, zone.x + zone.w)
            } else {
                (zone.y, zone.y + zone.h)
            };
            runs((from..to).map(|u| {
                let cursor = if along_x { (u, y) } else { (x, u) };
                drop_zone(cursor, zone, m, o, scale)
            }))
        };
        assert_eq!(at(wide, land, 1.0, (0, 240), true), along_x, "wide {gap}");
        assert_eq!(at(tall, port, 1.0, (240, 0), false), along_y, "tall {gap}");
        assert_eq!(at(Z, land, 1.25, (0, 1000), true), along_x, "Z {gap}");
        assert_eq!(at(P, port, 1.5, (-1000, 0), false), along_y, "P {gap}");
    }
}

fn ms() -> Vec<MonitorInfo> {
    vec![primary(), portrait()]
}

/// The zone under `c` at a gap of 10, as (screen, place, shared edge).
fn at(c: (i32, i32)) -> Option<(usize, PlaceKey, bool)> {
    let z = drop_zone_at(c, &ms(), Some(DOCK), 10)?;
    Some((z.monitor, z.key, z.shared_edge))
}

#[test]
fn drop_zone_at_reads_the_pointer_screen() {
    assert_eq!(at((1920, 1000)), Some((0, PlaceKey::RightHalf, false)));
    assert_eq!(at((-1000, 1944)), Some((1, PlaceKey::BottomHalf, false)));
    assert_eq!(at((-1, 1900)), Some((1, PlaceKey::TopHalf, false))); // shared edge, no dwell
    assert_eq!(at((100, 2100)), None); // dock strip
    assert_eq!(at((5000, 100)), None); // no screen
    assert_eq!(screen_at((-1, 0), &ms()), Some(1));
    assert_eq!(screen_at((0, 0), &ms()), Some(0));
}
