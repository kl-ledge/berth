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
    for (scale, want) in [(1.0, 120), (1.25, 150), (1.5, 180)] {
        let b = bands(P, 15, Orientation::Portrait, scale);
        assert_eq!(b.half, want, "{scale}");
    }
    let b = bands(Z, 12, Orientation::Landscape, 1.25);
    assert_eq!((b.b0, b.b1, b.c), (1282, 2558, 1920));
    let b = bands(P, 15, Orientation::Portrait, 1.5);
    assert_eq!((b.b0, b.b1, b.c), (1314, 2573, 1944));
}

/// The owner's 22 points, margin 10 logical, cursor in physical pixels.
#[test]
fn owner_test_points() {
    use PlaceKey::*;
    for (on_p, x, y, want) in [
        (false, 100, 39, None),
        (false, 100, 2075, None),
        (false, 0, 40, Some(LeftHalf)),
        (false, 1919, 1000, Some(LeftHalf)),
        (false, 1920, 1000, Some(RightHalf)),
        (false, 3839, 2074, Some(RightHalf)),
        (false, 1920, 60, Some(RightHalf)),
        (false, 100, 2000, Some(LeftHalf)),
        (true, -1000, 47, None),
        (true, 0, 1000, None),
        (true, -2160, 48, Some(FirstThird)),
        (true, -1000, 1313, Some(FirstThird)),
        (true, -1000, 1314, Some(MiddleThird)),
        (true, -1000, 1763, Some(MiddleThird)),
        (true, -1000, 1764, Some(TopHalf)),
        (true, -1000, 1943, Some(TopHalf)),
        (true, -1000, 1944, Some(BottomHalf)),
        (true, -1000, 2123, Some(BottomHalf)),
        (true, -1000, 2124, Some(MiddleThird)),
        (true, -1000, 2572, Some(MiddleThird)),
        (true, -1000, 2573, Some(LastThird)),
        (true, -1, 3839, Some(LastThird)),
    ] {
        let got = if on_p {
            on_portrait(x, y)
        } else {
            on_primary(x, y)
        };
        assert_eq!(got, want, "portrait {on_p} ({x}, {y})");
    }
}

/// Every point of the zone gives a place, and lies in that place's frame grown by
/// the margin. On the smallest zone the halves band may cover the middle third:
/// first match wins, and the frame still holds the point.
#[test]
fn every_point_gives_a_place_whose_frame_holds_it() {
    use crate::placement::{margin_px, target_rect};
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
    for (zone, orientation, scale, step) in [
        (Z, Orientation::Landscape, 1.25, 9),
        (P, Orientation::Portrait, 1.5, 9),
        (wide, Orientation::Landscape, 1.0, 1),
        (tall, Orientation::Portrait, 1.0, 1),
    ] {
        for gap in [0, 10, 24] {
            let m = margin_px(gap, scale);
            for x in (zone.x..zone.x + zone.w).step_by(step) {
                for y in (zone.y..zone.y + zone.h).step_by(step) {
                    let key = drop_zone((x, y), zone, m, orientation, scale);
                    let key = key.unwrap_or_else(|| panic!("({x}, {y}) gave no place"));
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
