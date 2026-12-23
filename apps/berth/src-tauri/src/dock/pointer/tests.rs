use super::*;

#[test]
fn the_cursor_is_on_the_shell_only_inside_its_rectangle() {
    // The shell the view reports, mapped at 125 %: x 35 → 1812, 173.2 × 58 → 216 × 73,
    // top on the window's bottom edge (2075). The hover window starts 80 px higher.
    let shell = Rect {
        x: 1812,
        y: 2075,
        w: 216,
        h: 73,
    };
    assert!(cursor_on_shell((1812, 2075), Some(shell)));
    assert!(cursor_on_shell((2027, 2147), Some(shell)));
    assert!(!cursor_on_shell((1811, 2075), Some(shell)));
    assert!(!cursor_on_shell((2028, 2075), Some(shell)));
    assert!(!cursor_on_shell((1812, 2148), Some(shell)));
    // Above the pill, still inside the hover window: clicks pass through.
    assert!(!cursor_on_shell((1900, 2074), Some(shell)));
    assert!(!cursor_on_shell((1900, 2000), Some(shell)));
    assert!(!cursor_on_shell((1900, 2075), None));
}

#[test]
fn the_window_lets_clicks_through_only_off_a_reported_shell() {
    let shell = Rect {
        x: 1812,
        y: 2075,
        w: 216,
        h: 73,
    };
    assert!(!click_through((1900, 2100), Some(shell)));
    assert!(click_through((1900, 2000), Some(shell)));
    // No report yet: the dock stays clickable, so a missing report never kills it.
    assert!(!click_through((1900, 2000), None));
    assert!(!click_through((1900, 2100), None));
}

#[test]
fn the_icons_a_view_draws_at_another_scale_than_its_window_take_the_clicks() {
    use crate::dock::glass::{shell_on_screen, ShellRect};
    // Owner's screen 2 after a wake (2026-12-23): the dock window is on a 125 % screen,
    // its view still draws at 100 %. The shell is drawn on x -2122..-1717, y 2084..2150.
    let window = Rect {
        x: -3840,
        y: 1979,
        w: 3840,
        h: 181,
    };
    let shell = ShellRect {
        x: 1717.5,
        y: 105.0,
        width: 405.0,
        height: 66.0,
        view_height: 181.0,
        ratio: 1.0,
    };
    let taken = shell_on_screen(Some(shell), 1.25, window);
    // On the first icon and on the last one, as drawn: the dock takes the click. Mapped at
    // the window's 125 %, the click zone started at x -1693 and both passed through.
    assert!(!click_through((-2100, 2117), taken));
    assert!(!click_through((-1730, 2117), taken));
    // Right of the drawn shell, where the empty panel stood: the desktop gets the click.
    assert!(click_through((-1500, 2117), taken));
}

#[test]
fn the_watch_checks_only_a_shown_dock_under_a_moved_cursor() {
    assert!(worth_a_check(true, None, (10, 10)));
    assert!(worth_a_check(true, Some((10, 10)), (11, 10)));
    assert!(!worth_a_check(true, Some((10, 10)), (10, 10)));
    // Hidden for a fullscreen app, or closed: nothing is posted, however the cursor moves.
    assert!(!worth_a_check(false, Some((10, 10)), (500, 10)));
    assert!(!worth_a_check(false, None, (10, 10)));
}

#[test]
fn the_reveal_is_watched_only_while_asked_and_changes_once() {
    let screen = Rect {
        x: 0,
        y: 2075,
        w: 3840,
        h: 85,
    };
    let hover = Rect {
        x: 1768,
        y: 1995,
        w: 304,
        h: 165,
    };
    let mut watch = vec![];
    assert_eq!(reveal_change(&mut watch, (1900, 2159)), []);
    watch = vec![Reveal {
        monitor: MonitorId("a".into()),
        revealed: false,
        screen,
        hover,
        held: false,
    }];
    assert_eq!(reveal_change(&mut watch, (1900, 2100)), []);
    let a = || MonitorId("a".into());
    assert_eq!(reveal_change(&mut watch, (1900, 2159)), [(a(), true)]);
    // Already posted: the same reading does not post again.
    assert_eq!(reveal_change(&mut watch, (1900, 2159)), []);
    assert_eq!(reveal_change(&mut watch, (1900, 2000)), []);
    assert_eq!(reveal_change(&mut watch, (1900, 1994)), [(a(), false)]);
}

/// The bench's screens side by side, each with a dock hidden (« Toujours »).
fn two_docks() -> Vec<Reveal> {
    let dock = |m: &str, x: i32| Reveal {
        monitor: MonitorId(m.into()),
        revealed: false,
        screen: Rect {
            x,
            y: 2075,
            w: 3840,
            h: 85,
        },
        hover: Rect {
            x,
            y: 1995,
            w: 3840,
            h: 165,
        },
        held: false,
    };
    vec![dock("a", 0), dock("b", 3840)]
}

#[test]
fn each_dock_is_revealed_on_its_own_screen() {
    let mut watch = two_docks();
    let m = |m: &str| MonitorId(m.into());
    assert_eq!(reveal_change(&mut watch, (5000, 2159)), [(m("b"), true)]);
    // On the other screen's edge: that dock comes, the first stays until the pointer rises.
    assert_eq!(reveal_change(&mut watch, (1000, 2159)), [(m("a"), true)]);
    assert_eq!(
        reveal_change(&mut watch, (1000, 1000)),
        [(m("a"), false), (m("b"), false)]
    );
}

#[test]
fn an_open_dock_menu_holds_every_reveal() {
    let mut watch = two_docks();
    for dock in &mut watch {
        dock.revealed = true;
        dock.held = true;
    }
    // On the menu, above the dock: nothing ends.
    assert_eq!(reveal_change(&mut watch, (1900, 1700)), []);
    let mut watch = two_docks();
    watch[1].held = true;
    // A held dock still comes when its edge is touched.
    assert_eq!(
        reveal_change(&mut watch, (5000, 2159)),
        [(MonitorId("b".into()), true)]
    );
}

#[test]
fn an_open_panel_holds_the_reveal() {
    let hover = Rect {
        x: 1768,
        y: 1995,
        w: 304,
        h: 165,
    };
    let panel = Rect {
        x: 1635,
        y: 1820,
        w: 570,
        h: 230,
    };
    let watched = |panel| {
        vec![Reveal {
            monitor: MonitorId("a".into()),
            revealed: true,
            screen: Rect {
                x: 0,
                y: 2075,
                w: 3840,
                h: 85,
            },
            hover: held_hover(hover, panel),
            held: false,
        }]
    };
    let ended = vec![(MonitorId("a".into()), false)];
    assert_eq!(reveal_change(&mut watched(Some(panel)), (1900, 1900)), []);
    assert_eq!(
        reveal_change(&mut watched(Some(panel)), (1900, 1819)),
        ended
    );
    assert_eq!(reveal_change(&mut watched(None), (1900, 1900)), ended);
}
