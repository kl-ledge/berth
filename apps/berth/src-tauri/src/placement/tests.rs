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
