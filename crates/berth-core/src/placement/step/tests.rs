use super::super::fixtures::{portrait, primary, DOCK};
use super::*;
use crate::layout::MonitorId;

const GAP: u16 = 10;

fn window(frame: Rect, maximized: bool) -> WindowState {
    WindowState {
        window: frame,
        frame,
        resizable: true,
        maximized,
    }
}

fn free(x: i32, y: i32, w: i32, h: i32) -> Rect {
    Rect { x, y, w, h }
}

/// The frame `key` gives on `monitor`, as a resizable window would get it.
fn placed(key: PlaceKey, monitor: &MonitorInfo) -> Rect {
    place_frame(
        key,
        monitor,
        Some(DOCK),
        GAP,
        free(100, 100, 800, 600),
        true,
    )
}

/// A screen above the primary, same width.
fn above() -> MonitorInfo {
    MonitorInfo {
        id: MonitorId("above".into()),
        bounds: free(0, -2160, 3840, 2160),
        work: free(0, -2120, 3840, 2120),
        dpi_scale: 1.25,
        primary: false,
    }
}

/// A screen right of the primary.
fn right() -> MonitorInfo {
    MonitorInfo {
        id: MonitorId("right".into()),
        bounds: free(3840, 0, 1920, 1080),
        work: free(3840, 40, 1920, 1040),
        dpi_scale: 1.0,
        primary: false,
    }
}

#[test]
fn a_window_not_yet_in_its_place_stays_on_its_screen() {
    let monitors = [portrait(), primary()];
    let state = window(free(500, 400, 1200, 900), false);
    for direction in [
        Direction::Left,
        Direction::Right,
        Direction::Up,
        Direction::Down,
    ] {
        assert_eq!(
            step(direction, &state, &monitors, Some(DOCK), GAP),
            Some(Step {
                monitor: 1,
                key: direction.place(),
            }),
            "{direction:?}"
        );
    }
}

#[test]
fn win_left_from_the_left_half_goes_to_the_right_half_of_the_screen_on_the_left() {
    let monitors = [portrait(), primary()];
    let state = window(placed(PlaceKey::LeftHalf, &monitors[1]), false);
    assert_eq!(
        step(Direction::Left, &state, &monitors, Some(DOCK), GAP),
        Some(Step {
            monitor: 0,
            key: PlaceKey::RightHalf,
        })
    );
}

#[test]
fn win_right_from_the_right_half_goes_to_the_left_half_of_the_screen_on_the_right() {
    let monitors = [portrait(), primary()];
    let state = window(placed(PlaceKey::RightHalf, &monitors[0]), false);
    assert_eq!(
        step(Direction::Right, &state, &monitors, Some(DOCK), GAP),
        Some(Step {
            monitor: 1,
            key: PlaceKey::LeftHalf,
        })
    );
}

#[test]
fn without_a_screen_that_way_the_window_keeps_its_place() {
    let monitors = [portrait(), primary()];
    let state = window(placed(PlaceKey::RightHalf, &monitors[1]), false);
    assert_eq!(
        step(Direction::Right, &state, &monitors, Some(DOCK), GAP),
        Some(Step {
            monitor: 1,
            key: PlaceKey::RightHalf,
        })
    );
    let state = window(placed(PlaceKey::Fill, &monitors[1]), false);
    assert_eq!(
        step(Direction::Up, &state, &monitors, Some(DOCK), GAP),
        Some(Step {
            monitor: 1,
            key: PlaceKey::Fill,
        })
    );
}

#[test]
fn the_other_half_does_not_count_as_in_place() {
    let monitors = [portrait(), primary()];
    let state = window(placed(PlaceKey::RightHalf, &monitors[1]), false);
    assert_eq!(
        step(Direction::Left, &state, &monitors, Some(DOCK), GAP),
        Some(Step {
            monitor: 1,
            key: PlaceKey::LeftHalf,
        })
    );
}

#[test]
fn a_quarter_does_not_count_as_a_half() {
    let monitors = [portrait(), primary()];
    let state = window(placed(PlaceKey::TopLeft, &monitors[1]), false);
    assert_eq!(
        step(Direction::Left, &state, &monitors, Some(DOCK), GAP).map(|s| s.monitor),
        Some(1)
    );
}

#[test]
fn a_few_pixels_off_still_count_as_in_place() {
    let monitors = [portrait(), primary()];
    let half = placed(PlaceKey::LeftHalf, &monitors[1]);
    let rounded = Rect {
        w: half.w - 9,
        h: half.h - 17,
        ..half
    };
    assert_eq!(
        step(
            Direction::Left,
            &window(rounded, false),
            &monitors,
            Some(DOCK),
            GAP
        )
        .map(|s| s.monitor),
        Some(0)
    );
}

#[test]
fn win_up_on_a_filled_or_maximized_window_fills_the_screen_above() {
    let monitors = [primary(), above()];
    let filled = window(placed(PlaceKey::Fill, &monitors[0]), false);
    let maximized = window(free(-9, 31, 3858, 2138), true);
    for state in [filled, maximized] {
        assert_eq!(
            step(Direction::Up, &state, &monitors, Some(DOCK), GAP),
            Some(Step {
                monitor: 1,
                key: PlaceKey::Fill,
            })
        );
    }
}

#[test]
fn a_maximized_window_is_not_in_a_half_or_the_centre() {
    let monitors = [portrait(), primary(), above()];
    let maximized = window(free(-9, 31, 3858, 2138), true);
    for direction in [Direction::Left, Direction::Right, Direction::Down] {
        assert_eq!(
            step(direction, &maximized, &monitors, Some(DOCK), GAP).map(|s| s.monitor),
            Some(1),
            "{direction:?}"
        );
    }
}

#[test]
fn win_down_from_the_centre_centres_on_the_screen_below() {
    let monitors = [primary(), above()];
    let centred = window(
        place_frame(
            PlaceKey::Center,
            &monitors[1],
            None,
            GAP,
            free(0, -1500, 1600, 900),
            true,
        ),
        false,
    );
    assert_eq!(
        step(Direction::Down, &centred, &monitors, Some(DOCK), GAP),
        Some(Step {
            monitor: 0,
            key: PlaceKey::Center,
        })
    );
}

#[test]
fn the_screen_sharing_the_most_of_the_edge_wins() {
    // A screen above-right shares nothing with the primary's right edge.
    let diagonal = MonitorInfo {
        id: MonitorId("diagonal".into()),
        bounds: free(3840, -1080, 1920, 1080),
        ..right()
    };
    let monitors = [primary(), diagonal, right()];
    let state = window(placed(PlaceKey::RightHalf, &monitors[0]), false);
    assert_eq!(
        step(Direction::Right, &state, &monitors, Some(DOCK), GAP).map(|s| s.monitor),
        Some(2)
    );
}

#[test]
fn a_window_on_no_screen_is_placed_on_the_primary() {
    let monitors = [portrait(), primary()];
    let state = window(free(9000, 9000, 800, 600), false);
    assert_eq!(
        step(Direction::Left, &state, &monitors, Some(DOCK), GAP),
        Some(Step {
            monitor: 1,
            key: PlaceKey::LeftHalf,
        })
    );
}

#[test]
fn no_screen_no_step() {
    let state = window(free(0, 0, 800, 600), false);
    assert_eq!(step(Direction::Left, &state, &[], None, GAP), None);
}
