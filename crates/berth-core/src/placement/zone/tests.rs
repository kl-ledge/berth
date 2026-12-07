use super::super::fixtures::{portrait, primary, DOCK};
use super::*;

const Z: Rect = Rect {
    x: 0,
    y: 40,
    w: 3840,
    h: 2035,
};
const F: Rect = Rect {
    x: 500,
    y: 500,
    w: 800,
    h: 600,
};

#[test]
fn margin_matches_the_trial() {
    assert_eq!(
        (
            margin_px(10, 1.25),
            margin_px(10, 1.5),
            margin_px(0, 1.25),
            margin_px(24, 1.0)
        ),
        (12, 15, 0, 24)
    );
}

#[test]
fn free_zone_stops_above_the_dock_on_its_screen_only() {
    assert_eq!(free_zone(&primary(), Some(DOCK)), Z);
    assert_eq!(free_zone(&portrait(), Some(DOCK)), portrait().work);
    assert_eq!(free_zone(&primary(), None), primary().work);
}

#[test]
fn halves_fill_and_quarters_on_the_primary() {
    let r = |x, y, w, h| Rect { x, y, w, h };
    assert_eq!(
        target_rect(PlaceKey::LeftHalf, Z, 12, Orientation::Landscape, F),
        r(12, 52, 1902, 2011)
    );
    assert_eq!(
        target_rect(PlaceKey::RightHalf, Z, 12, Orientation::Landscape, F),
        r(1926, 52, 1902, 2011)
    );
    assert_eq!(
        target_rect(PlaceKey::Fill, Z, 12, Orientation::Landscape, F),
        r(12, 52, 3816, 2011)
    );
    assert_eq!(
        target_rect(PlaceKey::TopLeft, Z, 12, Orientation::Landscape, F),
        r(12, 52, 1902, 999)
    );
    assert_eq!(
        target_rect(PlaceKey::BottomRight, Z, 12, Orientation::Landscape, F),
        r(1926, 1063, 1902, 1000)
    );
    assert_eq!(
        target_rect(PlaceKey::Center, Z, 12, Orientation::Landscape, F),
        r(1520, 757, 800, 600)
    );
}

#[test]
fn margin_zero_halves_touch() {
    let l = target_rect(PlaceKey::LeftHalf, Z, 0, Orientation::Landscape, Z);
    let r = target_rect(PlaceKey::RightHalf, Z, 0, Orientation::Landscape, Z);
    assert_eq!((l.x + l.w, r.x, r.x + r.w), (1920, 1920, 3840));
}

#[test]
fn left_half_on_the_portrait_screen_at_150() {
    let z = portrait().work;
    assert_eq!(
        target_rect(
            PlaceKey::LeftHalf,
            z,
            margin_px(10, 1.5),
            Orientation::Portrait,
            z
        ),
        Rect {
            x: -2145,
            y: 63,
            w: 1057,
            h: 3762
        }
    );
}

#[test]
fn center_shrinks_a_window_larger_than_the_zone() {
    let z = Rect {
        x: 0,
        y: 0,
        w: 1000,
        h: 800,
    };
    assert_eq!(
        target_rect(
            PlaceKey::Center,
            z,
            10,
            Orientation::Landscape,
            Rect {
                x: 0,
                y: 0,
                w: 3000,
                h: 3000
            }
        ),
        Rect {
            x: 10,
            y: 10,
            w: 980,
            h: 780
        }
    );
}

#[test]
fn tiny_zone_never_gives_an_empty_rect() {
    let z = Rect {
        x: 0,
        y: 0,
        w: 40,
        h: 30,
    };
    for key in PlaceKey::ALL {
        for o in [Orientation::Landscape, Orientation::Portrait] {
            let r = target_rect(key, z, 30, o, z);
            assert!(r.w >= 1 && r.h >= 1, "{key:?} {o:?}");
        }
    }
}

#[test]
fn place_keys_serialize_in_camel_case() {
    assert_eq!(
        serde_json::to_string(&PlaceKey::TopLeft).unwrap(),
        "\"topLeft\""
    );
}

#[test]
fn new_place_keys_serialize_in_camel_case() {
    let names = [
        (PlaceKey::FirstThird, "\"firstThird\""),
        (PlaceKey::MiddleThird, "\"middleThird\""),
        (PlaceKey::LastThird, "\"lastThird\""),
        (PlaceKey::FirstTwoThirds, "\"firstTwoThirds\""),
        (PlaceKey::LastTwoThirds, "\"lastTwoThirds\""),
    ];
    for (key, name) in names {
        assert_eq!(serde_json::to_string(&key).unwrap(), name);
    }
}

#[test]
fn thirds_follow_the_orientation_given() {
    let p = portrait().work;
    assert_eq!(
        target_rect(PlaceKey::FirstThird, p, 15, Orientation::Portrait, p),
        Rect {
            x: -2145,
            y: 63,
            w: 2130,
            h: 1244
        }
    );
    assert_eq!(
        target_rect(PlaceKey::LastTwoThirds, Z, 12, Orientation::Landscape, F),
        Rect {
            x: 1288,
            y: 52,
            w: 2540,
            h: 2011
        }
    );
}

#[test]
fn halves_ignore_the_orientation() {
    let p = portrait().work;
    for key in [
        PlaceKey::LeftHalf,
        PlaceKey::RightHalf,
        PlaceKey::TopLeft,
        PlaceKey::Fill,
        PlaceKey::TopHalf,
        PlaceKey::BottomHalf,
    ] {
        assert_eq!(
            target_rect(key, p, 15, Orientation::Portrait, p),
            target_rect(key, p, 15, Orientation::Landscape, p),
            "{key:?}"
        );
    }
}

#[test]
fn top_and_bottom_halves_split_the_height() {
    let p = portrait().work;
    assert_eq!(
        target_rect(PlaceKey::TopHalf, p, 15, Orientation::Portrait, p),
        Rect {
            x: -2145,
            y: 63,
            w: 2130,
            h: 1873
        }
    );
    assert_eq!(
        target_rect(PlaceKey::BottomHalf, p, 15, Orientation::Portrait, p),
        Rect {
            x: -2145,
            y: 1951,
            w: 2130,
            h: 1874
        }
    );
    assert_eq!(
        target_rect(PlaceKey::TopHalf, Z, 12, Orientation::Landscape, F),
        Rect {
            x: 12,
            y: 52,
            w: 3816,
            h: 999
        }
    );
    assert_eq!(
        target_rect(PlaceKey::BottomHalf, Z, 12, Orientation::Landscape, F),
        Rect {
            x: 12,
            y: 1063,
            w: 3816,
            h: 1000
        }
    );
}

#[test]
fn the_two_halves_serialize_in_camel_case() {
    assert_eq!(
        serde_json::to_string(&PlaceKey::TopHalf).unwrap(),
        "\"topHalf\""
    );
    assert_eq!(
        serde_json::to_string(&PlaceKey::BottomHalf).unwrap(),
        "\"bottomHalf\""
    );
    assert_eq!(
        PlaceKey::ALL[12..],
        [
            PlaceKey::LastTwoThirds,
            PlaceKey::TopHalf,
            PlaceKey::BottomHalf
        ]
    );
}
