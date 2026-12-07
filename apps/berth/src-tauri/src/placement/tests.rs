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
