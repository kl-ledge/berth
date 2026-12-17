use super::front::{should_observe, FrontState};
use super::*;
use berth_core::motion::MotionLevel;

#[test]
fn the_window_geometry_becomes_the_core_s_window_state() {
    let geometry = WindowGeometry {
        window: (-7, 33, 3854, 2134),
        frame: (0, 40, 3840, 2120),
        resizable: true,
        maximized: false,
    };
    assert_eq!(
        window_state(&geometry),
        WindowState {
            window: Rect {
                x: -7,
                y: 33,
                w: 3854,
                h: 2134
            },
            frame: Rect {
                x: 0,
                y: 40,
                w: 3840,
                h: 2120
            },
            resizable: true,
            maximized: false,
        }
    );
}

#[test]
fn a_window_coming_to_the_front_already_maximized_is_observed_when_restored() {
    // Bench sequence: A maximized then restored, A minimized, B already maximized comes
    // to the front (the foreground path hides the dock), B restored with Win+↓.
    const A: isize = 0xA;
    const B: isize = 0xB;
    assert!(should_observe(Some((A, false)), A, true));
    assert!(should_observe(Some((A, true)), A, false));
    assert!(should_observe(Some((A, false)), B, false));
}

#[test]
fn a_window_that_stays_restored_is_observed_once_at_most() {
    assert!(should_observe(None, 0xA, false));
    assert!(!should_observe(Some((0xA, false)), 0xA, false));
    assert!(!should_observe(Some((0xA, true)), 0xA, true));
}

#[test]
fn the_same_window_maximized_then_restored_is_observed_both_times() {
    assert!(should_observe(Some((0xA, false)), 0xA, true));
    assert!(should_observe(Some((0xA, true)), 0xA, false));
}

const MAXIMIZED: WindowGeometry = WindowGeometry {
    window: (-9, 31, 3858, 2138),
    frame: (0, 40, 3840, 2120),
    resizable: true,
    maximized: true,
};

const RESTORED: WindowGeometry = WindowGeometry {
    window: (292, 40, 1916, 1408),
    frame: (300, 40, 1900, 1400),
    resizable: true,
    maximized: false,
};

#[test]
fn a_restored_window_is_planned_as_it_is_without_restoring() {
    let planned = planning_geometry(RESTORED, true, || panic!("restored"), || None);
    assert_eq!(planned, Some(RESTORED));
}

#[test]
fn a_maximized_window_is_restored_then_planned_with_its_restored_geometry() {
    let planned = planning_geometry(MAXIMIZED, true, || true, || Some(RESTORED));
    assert_eq!(planned, Some(RESTORED));
}

#[test]
fn a_window_still_maximized_after_the_wait_is_planned_as_maximized() {
    let planned = planning_geometry(MAXIMIZED, true, || false, || Some(RESTORED));
    assert_eq!(planned, Some(MAXIMIZED));
}

#[test]
fn a_window_gone_during_the_restore_is_not_placed() {
    assert_eq!(planning_geometry(MAXIMIZED, true, || true, || None), None);
}

#[test]
fn without_waiting_a_maximized_window_is_planned_as_maximized() {
    let planned = planning_geometry(MAXIMIZED, false, || panic!("restored"), || None);
    assert_eq!(planned, Some(MAXIMIZED));
}

#[test]
fn a_window_whose_state_changed_in_the_background_is_observed_when_restored() {
    // B restored in front, Alt+Tab to C, B maximizes itself in the background, B back in
    // front (the foreground path hides the dock), Win+↓ on B.
    const B: isize = 0xB;
    const C: isize = 0xC;
    let mut front = FrontState::default();
    front.moved(B, false);
    front.front_changed(C, false);
    front.front_changed(B, true);
    assert!(front.moved(B, false));
}

#[test]
fn a_window_in_front_seeded_restored_posts_nothing_when_dragged() {
    let mut front = FrontState::default();
    front.front_changed(0xA, false);
    assert!(!front.moved(0xA, false));
    assert!(front.moved(0xA, true));
}

fn screen(id: &str, x: i32, primary: bool) -> MonitorInfo {
    MonitorInfo {
        id: MonitorId(id.into()),
        bounds: Rect {
            x,
            y: 0,
            w: 1920,
            h: 1080,
        },
        work: Rect {
            x,
            y: 40,
            w: 1920,
            h: 1040,
        },
        dpi_scale: 1.0,
        primary,
    }
}

#[test]
fn a_maximized_window_is_placed_on_the_screen_it_was_maximized_on() {
    let monitors = vec![screen("left", 0, true), screen("right", 1920, false)];
    // Maximized on the right screen; its restored rectangle lies mostly on the left one.
    let before = WindowGeometry {
        window: (1911, 31, 1938, 1058),
        frame: (1920, 40, 1920, 1040),
        resizable: true,
        maximized: true,
    };
    let kept = target_screens(monitors.clone(), None, &before);
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].id, MonitorId("right".into()));
    let restored = WindowGeometry {
        window: (900, 100, 1400, 800),
        frame: (908, 100, 1384, 792),
        resizable: true,
        maximized: false,
    };
    let planned = plan_move(PlaceKey::LeftHalf, &window_state(&restored), &kept, &[], 0).unwrap();
    assert!(planned.outer.x >= 1920 - 8);
}

#[test]
fn a_named_screen_wins_and_a_restored_window_keeps_every_screen() {
    let monitors = vec![screen("left", 0, true), screen("right", 1920, false)];
    let named = target_screens(
        monitors.clone(),
        Some(&MonitorId("left".into())),
        &MAXIMIZED,
    );
    assert_eq!(named.len(), 1);
    assert_eq!(named[0].id, MonitorId("left".into()));
    assert_eq!(target_screens(monitors, None, &RESTORED).len(), 2);
}

/// A window gliding to the right half of the left screen, a third of the way there.
fn mid_glide_to_the_right_half() -> (Vec<MonitorInfo>, WindowGeometry, Rect) {
    let monitors = vec![screen("left", 0, true), screen("right", 1920, false)];
    let mid = WindowGeometry {
        window: (392, 100, 1216, 808),
        frame: (400, 100, 1200, 800),
        resizable: true,
        maximized: false,
    };
    let state = window_state(&mid);
    let place = berth_core::placement::place_frame(
        PlaceKey::RightHalf,
        &monitors[0],
        &[],
        0,
        state.frame,
        true,
    );
    let to = berth_core::placement::outer_for(place, state.window, state.frame);
    (monitors, mid, to)
}

#[test]
fn a_win_arrow_mid_glide_decides_as_if_the_window_stood_on_its_place() {
    let (monitors, mid, to) = mid_glide_to_the_right_half();
    // Read live, the half-way frame is not in the right half: the press would place it there
    // again instead of moving on.
    let live = step(Direction::Right, &window_state(&mid), &monitors, &[], 0).unwrap();
    assert_eq!((live.monitor, live.key), (0, PlaceKey::RightHalf));
    // Planned from the glide's place, it moves on to the left half of the right screen.
    let there = aimed(mid, Some(to));
    let planned = step(Direction::Right, &window_state(&there), &monitors, &[], 0).unwrap();
    assert_eq!((planned.monitor, planned.key), (1, PlaceKey::LeftHalf));
}

#[test]
fn an_aimed_window_keeps_its_invisible_borders() {
    let (_, mid, to) = mid_glide_to_the_right_half();
    let there = aimed(mid, Some(to));
    assert_eq!(there.window, (to.x, to.y, to.w, to.h));
    assert_eq!(
        there.frame,
        (to.x + 8, to.y, to.w - 16, to.h - 8),
        "the frame sits inside the window by the borders it had mid-glide"
    );
    assert_eq!(there.resizable, mid.resizable);
    assert_eq!(aimed(mid, None), mid);
}

#[test]
fn a_gliding_window_sent_to_its_own_place_again_is_left_to_its_glide() {
    let to = Rect {
        x: 952,
        y: 40,
        w: 976,
        h: 1048,
    };
    let other = Rect { x: 0, ..to };
    assert_eq!(how(MotionLevel::Full, false, to, to, true), Go::Stay);
    assert_eq!(how(MotionLevel::Full, false, to, other, true), Go::Glide);
    assert_eq!(how(MotionLevel::Reduced, false, to, other, true), Go::Jump);
    // A window that does not glide is moved as before, even onto its own rectangle.
    assert_eq!(how(MotionLevel::Full, false, to, to, false), Go::Jump);
    assert_eq!(how(MotionLevel::Full, true, to, other, false), Go::Jump);
}
