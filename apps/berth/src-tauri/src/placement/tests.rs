use super::front::{should_observe, FrontState};
use super::*;

#[test]
fn win_up_maximizes_and_win_down_restores_then_minimizes() {
    use KeyAction::{Maximize, RestoreOrMinimize};
    assert_eq!(
        window_request(Maximize, false),
        Some(WindowAction::ToggleMaximize)
    );
    assert_eq!(window_request(Maximize, true), None);
    assert_eq!(
        window_request(RestoreOrMinimize, true),
        Some(WindowAction::ToggleMaximize)
    );
    assert_eq!(
        window_request(RestoreOrMinimize, false),
        Some(WindowAction::Minimize)
    );
    assert_eq!(
        window_request(KeyAction::Place(PlaceKey::Fill), false),
        None
    );
}

#[test]
fn only_the_ctrl_alt_chords_taken_go_to_the_core() {
    let bound = bindings(true);
    // Ctrl Alt ←, Ctrl Alt K, Win+← and Win+↓; an index past the end is ignored.
    let (places, wins) = split_taken(&bound, &[0, 7, 8, 11, 40]);
    assert_eq!(places, vec![PlaceKey::LeftHalf, PlaceKey::BottomRight]);
    assert_eq!(wins, vec![bound[8].0, bound[11].0]);
    assert!(wins.iter().all(|c| c.win));
}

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
    let planned = plan_move(PlaceKey::LeftHalf, &window_state(&restored), &kept, None, 0).unwrap();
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
