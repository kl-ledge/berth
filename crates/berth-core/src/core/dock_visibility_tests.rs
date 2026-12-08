//! The dock's visibility before a maximized or fullscreen window, its reveal and its
//! strip.

use super::tests::core_with;
use super::*;
use crate::bar::{Observation, WindowId};
use crate::layout::MonitorId;

/// A core on the bench's two screens, the primary at 125 % with its work area reaching
/// the bottom (the dock no longer reserves its strip).
fn bench() -> Core {
    use crate::placement::fixtures::{portrait, primary};
    core_with(vec![primary(), portrait()])
}

/// What the shell reports when the window in front is maximized on `on`.
fn maximized(c: &mut Core, on: Option<&str>) {
    c.observe_window(Observation {
        window: WindowId(7),
        covers: None,
        maximized_on: on.map(|m| MonitorId(m.into())),
    });
}

#[test]
fn dock_hides_while_a_maximized_window_leads_its_screen() {
    let mut c = bench();
    assert!(c.dock_layout().visible);
    assert_eq!(c.dock_reveal(), None);
    maximized(&mut c, Some("primary"));
    assert!(!c.dock_layout().visible);
    assert_eq!(c.dock_reveal(), Some(false));
    assert!(c.set_dock_revealed(true));
    assert!(!c.set_dock_revealed(true));
    assert!(c.dock_layout().visible);
    // Still revealed once the window is no longer maximized: watched until it ends.
    maximized(&mut c, None);
    assert_eq!(c.dock_reveal(), Some(true));
    assert!(c.set_dock_revealed(false));
    assert_eq!(c.dock_reveal(), None);
    maximized(&mut c, Some("primary"));
    assert!(!c.dock_layout().visible);
    maximized(&mut c, None);
    assert!(c.dock_layout().visible);
}

#[test]
fn a_window_maximized_on_another_screen_keeps_the_dock() {
    let mut c = bench();
    maximized(&mut c, Some("portrait"));
    assert!(c.dock_layout().visible);
    assert_eq!(c.dock_reveal(), None);
}

#[test]
fn dock_strip_follows_dock_pct_even_while_hidden() {
    use crate::dock::dock_reserve;
    use crate::layout::Rect;
    use crate::placement::fixtures::{primary, DOCK};
    let mut c = bench();
    assert_eq!(c.dock_strip(), Some(DOCK));
    assert_eq!(c.dock_strip(), Some(dock_reserve(&primary(), 100)));
    c.set_dock_pct(150);
    let wide = dock_reserve(&primary(), 150);
    assert_eq!(
        wide,
        Rect {
            x: 0,
            y: 2055,
            w: 3840,
            h: 105
        }
    );
    assert_eq!(c.dock_strip(), Some(wide));
    maximized(&mut c, Some("primary"));
    assert!(!c.dock_layout().visible);
    assert_eq!(c.dock_strip(), Some(wide));
}

#[test]
fn a_dock_hidden_for_fullscreen_is_not_watched_even_when_maximized() {
    let mut c = bench();
    c.observe_window(Observation {
        window: WindowId(7),
        covers: Some(MonitorId("primary".into())),
        maximized_on: Some(MonitorId("primary".into())),
    });
    assert!(!c.dock_layout().visible);
    assert_eq!(c.dock_reveal(), None);
    // The setting lets the fullscreen window keep the dock: the maximized rule applies.
    c.set_fullscreen_hides_bar(false);
    assert_eq!(c.dock_reveal(), Some(false));
    c.set_fullscreen_hides_bar(true);
    maximized(&mut c, Some("primary"));
    assert_eq!(c.dock_reveal(), Some(false));
}
