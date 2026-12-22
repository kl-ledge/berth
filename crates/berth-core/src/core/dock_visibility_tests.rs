//! The dock's visibility before a maximized or fullscreen window, its reveal and its
//! strip.

use super::tests::core_with;
use super::*;
use crate::bar::{Observation, WindowId};
use crate::dock::{DockApps, DockScreens};
use crate::layout::MonitorId;
use crate::settings::DockHide;

/// A core on the bench's two screens, the primary at 125 % with its work area reaching
/// the bottom (the dock no longer reserves its strip).
fn bench() -> Core {
    use crate::placement::fixtures::{portrait, primary};
    core_with(vec![primary(), portrait()])
}

fn id(m: &str) -> MonitorId {
    MonitorId(m.into())
}

/// The one dock the core asks the pointer to be watched for.
fn watched(m: &str, revealed: bool) -> Vec<DockReveal> {
    vec![DockReveal {
        monitor: id(m),
        revealed,
    }]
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
    assert!(c.dock_layouts()[0].visible);
    assert_eq!(c.dock_reveal(), []);
    maximized(&mut c, Some("primary"));
    assert!(!c.dock_layouts()[0].visible);
    assert_eq!(c.dock_reveal(), watched("primary", false));
    assert!(c.set_dock_revealed(&id("primary"), true));
    assert!(!c.set_dock_revealed(&id("primary"), true));
    assert!(c.dock_layouts()[0].visible);
    // Still revealed once the window is no longer maximized: watched until it ends.
    maximized(&mut c, None);
    assert_eq!(c.dock_reveal(), watched("primary", true));
    assert!(c.set_dock_revealed(&id("primary"), false));
    assert_eq!(c.dock_reveal(), []);
    maximized(&mut c, Some("primary"));
    assert!(!c.dock_layouts()[0].visible);
    maximized(&mut c, None);
    assert!(c.dock_layouts()[0].visible);
}

#[test]
fn a_window_maximized_on_another_screen_keeps_the_dock() {
    let mut c = bench();
    maximized(&mut c, Some("portrait"));
    assert!(c.dock_layouts()[0].visible);
    assert_eq!(c.dock_reveal(), []);
}

#[test]
fn dock_strip_follows_dock_pct_even_while_hidden() {
    use crate::dock::dock_reserve;
    use crate::layout::Rect;
    use crate::placement::fixtures::{primary, DOCK};
    let mut c = bench();
    assert_eq!(c.dock_strips(), [DOCK]);
    assert_eq!(c.dock_strips(), [dock_reserve(&primary(), 100)]);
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
    assert_eq!(c.dock_strips(), [wide]);
    maximized(&mut c, Some("primary"));
    assert!(!c.dock_layouts()[0].visible);
    assert_eq!(c.dock_strips(), [wide]);
}

#[test]
fn a_dock_hidden_for_fullscreen_is_not_watched_even_when_maximized() {
    let mut c = bench();
    c.observe_window(Observation {
        window: WindowId(7),
        covers: Some(MonitorId("primary".into())),
        maximized_on: Some(MonitorId("primary".into())),
    });
    assert!(!c.dock_layouts()[0].visible);
    assert_eq!(c.dock_reveal(), []);
    // The setting lets the fullscreen window keep the dock: the maximized rule applies.
    c.set_fullscreen_hides_bar(false);
    assert_eq!(c.dock_reveal(), watched("primary", false));
    c.set_fullscreen_hides_bar(true);
    maximized(&mut c, Some("primary"));
    assert_eq!(c.dock_reveal(), watched("primary", false));
}

/// A core on the bench's two screens with a dock on each.
fn bench_all() -> Core {
    let mut c = bench();
    c.set_dock_screens(DockScreens::All);
    c
}

#[test]
fn every_screen_gets_a_dock_when_asked_the_primary_first() {
    use crate::dock::dock_reserve;
    use crate::placement::fixtures::{portrait, primary};
    let mut c = bench();
    let monitors: Vec<_> = c.dock_layouts().into_iter().map(|p| p.monitor).collect();
    assert_eq!(monitors, [id("primary")]);
    c.set_dock_screens(DockScreens::All);
    let monitors: Vec<_> = c.dock_layouts().into_iter().map(|p| p.monitor).collect();
    assert_eq!(monitors, [id("primary"), id("portrait")]);
    assert_eq!(
        c.dock_strips(),
        [
            dock_reserve(&primary(), 100),
            dock_reserve(&portrait(), 100)
        ]
    );
    c.set_dock_screens(DockScreens::Primary);
    assert_eq!(c.dock_strips(), [dock_reserve(&primary(), 100)]);
}

#[test]
fn each_dock_steps_aside_only_on_its_own_screen() {
    let mut c = bench_all();
    maximized(&mut c, Some("portrait"));
    let visible: Vec<_> = c.dock_layouts().iter().map(|p| p.visible).collect();
    assert_eq!(visible, [true, false]);
    assert_eq!(c.dock_reveal(), watched("portrait", false));
    assert!(c.set_dock_revealed(&id("portrait"), true));
    assert!(c.dock_layouts().iter().all(|p| p.visible));
    // Ending another screen's reveal changes nothing.
    assert!(!c.set_dock_revealed(&id("primary"), false));
    assert_eq!(c.dock_reveal(), watched("portrait", true));
    c.observe_window(Observation {
        window: WindowId(8),
        covers: Some(id("portrait")),
        maximized_on: None,
    });
    let visible: Vec<_> = c.dock_layouts().iter().map(|p| p.visible).collect();
    assert_eq!(visible, [true, false]);
    assert_eq!(c.dock_reveal(), []);
}

#[test]
fn a_screen_without_a_dock_is_not_watched() {
    let mut c = bench();
    maximized(&mut c, Some("portrait"));
    assert_eq!(c.dock_reveal(), []);
    c.set_dock_screens(DockScreens::All);
    assert_eq!(c.dock_reveal(), watched("portrait", false));
}

#[test]
fn tiles_stop_above_the_dock_of_their_own_screen() {
    use crate::dock::dock_reserve;
    use crate::placement::fixtures::portrait;
    use crate::placement::free_zone;
    let c = bench_all();
    let strips = c.dock_strips();
    let zone = free_zone(&portrait(), &strips);
    assert_eq!(zone.y + zone.h, dock_reserve(&portrait(), 100).y);
    assert_eq!(free_zone(&portrait(), &strips[..1]), portrait().work);
}

#[test]
fn the_maximized_screen_is_watched_beside_a_reveal_held_elsewhere() {
    let mut c = bench_all();
    maximized(&mut c, Some("primary"));
    assert!(c.set_dock_revealed(&id("primary"), true));
    // An app opened from the primary dock comes up maximized on the portrait screen.
    maximized(&mut c, Some("portrait"));
    let mut both = watched("primary", true);
    both.extend(watched("portrait", false));
    assert_eq!(c.dock_reveal(), both);
    assert!(c.set_dock_revealed(&id("portrait"), true));
    assert!(c.dock_layouts().iter().all(|p| p.visible));
}

#[test]
fn a_reveal_on_a_screen_that_lost_its_dock_is_forgotten() {
    use crate::placement::fixtures::primary;
    let mut c = bench_all();
    maximized(&mut c, Some("portrait"));
    assert!(c.set_dock_revealed(&id("portrait"), true));
    c.set_dock_screens(DockScreens::Primary);
    maximized(&mut c, Some("primary"));
    assert_eq!(c.dock_reveal(), watched("primary", false));
    // The portrait screen unplugged while its dock is revealed.
    c.set_dock_screens(DockScreens::All);
    maximized(&mut c, Some("portrait"));
    assert!(c.set_dock_revealed(&id("portrait"), true));
    c.set_monitors(vec![primary()]);
    maximized(&mut c, None);
    assert_eq!(c.dock_reveal(), []);
}

#[test]
fn a_reveal_on_a_screen_gone_fullscreen_does_not_hide_the_maximized_screen() {
    let mut c = bench_all();
    maximized(&mut c, Some("portrait"));
    assert!(c.set_dock_revealed(&id("portrait"), true));
    c.observe_window(Observation {
        window: WindowId(9),
        covers: Some(id("portrait")),
        maximized_on: Some(id("primary")),
    });
    assert_eq!(c.dock_reveal(), watched("primary", false));
}

#[test]
fn the_apps_choice_survives_a_return_to_the_primary_screen() {
    let mut c = bench_all();
    c.set_dock_apps(DockApps::Screen);
    c.set_dock_screens(DockScreens::Primary);
    assert_eq!(c.settings().dock_apps, DockApps::Screen);
}

/// An app named `k` with one window, asking for attention or not, the UAC prompt or not.
fn app(k: &str, attention: bool, prompt: bool) -> crate::dock::RunningApp {
    crate::dock::RunningApp {
        key: crate::dock::AppKey(k.into()),
        name: k.into(),
        target: String::new(),
        icon_id: None,
        windows: vec![crate::dock::RunningWindow {
            monitor: None,
            attention,
        }],
        prompt,
    }
}

#[test]
fn attention_shows_a_dock_hidden_by_a_maximized_window() {
    let mut c = bench();
    maximized(&mut c, Some("primary"));
    assert!(!c.dock_layouts()[0].visible);
    c.set_running(vec![app("a", true, false)]);
    assert!(c.dock_layouts()[0].visible);
}

#[test]
fn attention_ending_hides_the_dock_again() {
    let mut c = bench();
    maximized(&mut c, Some("primary"));
    c.set_running(vec![app("a", true, false)]);
    assert!(c.dock_layouts()[0].visible);
    c.set_running(vec![app("a", false, false)]);
    assert!(!c.dock_layouts()[0].visible);
}

#[test]
fn attention_shows_a_dock_always_hidden() {
    let mut c = bench();
    c.set_dock_hide(DockHide::Always);
    assert!(!c.dock_layouts()[0].visible);
    c.set_running(vec![app("a", true, false)]);
    assert!(c.dock_layouts()[0].visible);
}

#[test]
fn fullscreen_shows_the_dock_only_for_the_prompt() {
    let fullscreen = |c: &mut Core| {
        c.observe_window(Observation {
            window: WindowId(7),
            covers: Some(id("primary")),
            maximized_on: None,
        });
    };
    let mut c = bench();
    fullscreen(&mut c);
    c.set_running(vec![app("a", true, false)]);
    assert!(!c.dock_layouts()[0].visible);
    c.set_running(vec![app("p", true, true)]);
    assert!(c.dock_layouts()[0].visible);

    let mut c = bench_all();
    fullscreen(&mut c);
    c.set_running(vec![app("a", true, false)]);
    let visible: Vec<_> = c.dock_layouts().iter().map(|p| p.visible).collect();
    assert_eq!(visible, [false, true]);
    c.set_running(vec![app("p", true, true)]);
    assert!(c.dock_layouts().iter().all(|p| p.visible));
}
