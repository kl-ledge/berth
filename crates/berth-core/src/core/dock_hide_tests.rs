//! The « Masquer le dock » modes: before a maximized window (today's), before the window
//! in front when it touches the dock's plate, or always, each brought back by the reveal.

use super::tests::core_with;
use super::*;
use crate::bar::{Observation, WindowId};
use crate::dock::{reveal_step, DockScreens};
use crate::layout::{MonitorId, MonitorInfo, Rect};
use crate::settings::DockHide;

/// A core on the bench's two screens, the primary at 125 %.
fn bench() -> Core {
    use crate::placement::fixtures::{portrait, primary};
    core_with(vec![primary(), portrait()])
}

fn id(m: &str) -> MonitorId {
    MonitorId(m.into())
}

fn watched(m: &str, revealed: bool) -> DockReveal {
    DockReveal {
        monitor: id(m),
        revealed,
    }
}

fn visible(c: &Core) -> Vec<bool> {
    c.dock_layouts().iter().map(|p| p.visible).collect()
}

/// The primary dock's plate as its view reports it at rest, at 125 %: the shell, centred,
/// above the bottom edge, far narrower than the strip (x 0..3840, y 2075..2160).
const PLATE: Rect = Rect {
    x: 1812,
    y: 2075,
    w: 216,
    h: 73,
};

fn window(x: i32, y: i32, w: i32, h: i32) -> Option<Rect> {
    Some(Rect { x, y, w, h })
}

#[test]
fn maximized_is_the_default_mode() {
    let c = bench();
    assert_eq!(c.settings().dock_hide, DockHide::Maximized);
    assert_eq!(c.snapshot().settings.dock_hide, DockHide::Maximized);
}

#[test]
fn always_hides_until_revealed() {
    let mut c = bench();
    c.set_dock_hide(DockHide::Always);
    assert_eq!(c.snapshot().settings.dock_hide, DockHide::Always);
    assert_eq!(visible(&c), [false]);
    assert_eq!(c.dock_reveal(), [watched("primary", false)]);
    assert!(c.set_dock_revealed(&id("primary"), true));
    assert_eq!(visible(&c), [true]);
    assert_eq!(c.dock_reveal(), [watched("primary", true)]);
    assert!(c.set_dock_revealed(&id("primary"), false));
    assert_eq!(visible(&c), [false]);
    // Back to today's mode: shown again, nothing watched.
    c.set_dock_hide(DockHide::Maximized);
    assert_eq!(visible(&c), [true]);
    assert_eq!(c.dock_reveal(), []);
}

#[test]
fn always_watches_every_dock_each_on_its_own() {
    let mut c = bench();
    c.set_dock_screens(DockScreens::All);
    c.set_dock_hide(DockHide::Always);
    assert_eq!(visible(&c), [false, false]);
    assert_eq!(
        c.dock_reveal(),
        [watched("primary", false), watched("portrait", false)]
    );
    assert!(c.set_dock_revealed(&id("portrait"), true));
    assert_eq!(visible(&c), [false, true]);
    assert!(c.set_dock_revealed(&id("primary"), true));
    assert_eq!(visible(&c), [true, true]);
    assert!(c.set_dock_revealed(&id("portrait"), false));
    assert_eq!(visible(&c), [true, false]);
}

#[test]
fn always_frees_the_strip_for_tiles_and_placement() {
    use crate::placement::fixtures::{primary, DOCK};
    use crate::placement::free_zone;
    let mut c = bench();
    let rows = c.grid(&primary()).rows;
    c.set_dock_hide(DockHide::Always);
    assert_eq!(c.dock_strips(), []);
    assert_eq!(free_zone(&primary(), &c.dock_strips()), primary().work);
    // The tile grid reaches the bottom too: more rows than above the strip.
    assert!(c.grid(&primary()).rows > rows);
    // Revealed, the dock floats over the tiles and windows: the strip stays free.
    assert!(c.set_dock_revealed(&id("primary"), true));
    assert_eq!(c.dock_strips(), []);
    c.set_dock_hide(DockHide::Touching);
    assert_eq!(c.dock_strips(), [DOCK]);
    c.set_dock_hide(DockHide::Maximized);
    assert_eq!(c.dock_strips(), [DOCK]);
}

#[test]
fn touching_hides_when_the_front_window_crosses_the_plate() {
    let mut c = bench();
    c.set_dock_hide(DockHide::Touching);
    c.set_dock_plate(&id("primary"), Some(PLATE));
    assert_eq!(visible(&c), [true]);
    // Its bottom edge one pixel into the plate.
    c.set_front_rect(window(1500, 1000, 800, 1076));
    assert_eq!(visible(&c), [false]);
    assert_eq!(c.dock_reveal(), [watched("primary", false)]);
    assert!(c.set_dock_revealed(&id("primary"), true));
    assert_eq!(visible(&c), [true]);
    // The same window, in today's mode, keeps the dock.
    assert!(c.set_dock_revealed(&id("primary"), false));
    c.set_dock_hide(DockHide::Maximized);
    assert_eq!(visible(&c), [true]);
    assert_eq!(c.dock_reveal(), []);
}

#[test]
fn touching_shows_when_it_moves_away() {
    let mut c = bench();
    c.set_dock_hide(DockHide::Touching);
    c.set_dock_plate(&id("primary"), Some(PLATE));
    c.set_front_rect(window(1500, 1500, 800, 600));
    assert_eq!(visible(&c), [false]);
    // Its bottom edge now on the plate's top edge: they touch no pixel.
    c.set_front_rect(window(1500, 1475, 800, 600));
    assert_eq!(visible(&c), [true]);
    assert_eq!(c.dock_reveal(), []);
    c.set_front_rect(window(1500, 1500, 800, 600));
    assert_eq!(visible(&c), [false]);
    // No window in front (the desktop, or a minimized one).
    c.set_front_rect(None);
    assert_eq!(visible(&c), [true]);
}

#[test]
fn touching_ignores_a_window_beside_the_plate() {
    let mut c = bench();
    c.set_dock_hide(DockHide::Touching);
    c.set_dock_plate(&id("primary"), Some(PLATE));
    // Down to the bottom of the screen, over the strip and the hover band, left of the plate.
    c.set_front_rect(window(0, 1000, 1800, 1160));
    assert_eq!(visible(&c), [true]);
    // Right of it.
    c.set_front_rect(window(2028, 1000, 1800, 1160));
    assert_eq!(visible(&c), [true]);
    // On another screen.
    c.set_front_rect(window(-2160, 0, 2160, 3840));
    assert_eq!(visible(&c), [true]);
    // Before any plate is reported, only a maximized window hides the dock.
    c.set_dock_plate(&id("primary"), None);
    c.set_front_rect(window(1500, 1500, 800, 600));
    assert_eq!(visible(&c), [true]);
}

#[test]
fn touching_still_hides_before_a_maximized_window() {
    let mut c = bench();
    c.set_dock_hide(DockHide::Touching);
    c.observe_window(Observation {
        window: WindowId(7),
        covers: None,
        maximized_on: Some(id("primary")),
    });
    assert_eq!(visible(&c), [false]);
    assert_eq!(c.dock_reveal(), [watched("primary", false)]);
}

#[test]
fn touching_hides_only_the_dock_whose_plate_is_touched() {
    let mut c = bench();
    c.set_dock_screens(DockScreens::All);
    c.set_dock_hide(DockHide::Touching);
    c.set_dock_plate(&id("primary"), Some(PLATE));
    c.set_dock_plate(
        &id("portrait"),
        Some(Rect {
            x: -1200,
            y: 3740,
            w: 240,
            h: 88,
        }),
    );
    c.set_front_rect(window(-1300, 3000, 500, 800));
    assert_eq!(visible(&c), [true, false]);
    assert_eq!(c.dock_reveal(), [watched("portrait", false)]);
}

#[test]
fn fullscreen_still_hides_without_reveal() {
    for mode in [DockHide::Maximized, DockHide::Touching, DockHide::Always] {
        let mut c = bench();
        c.set_dock_hide(mode);
        c.set_dock_plate(&id("primary"), Some(PLATE));
        c.set_front_rect(window(0, 0, 3840, 2160));
        c.observe_window(Observation {
            window: WindowId(7),
            covers: Some(id("primary")),
            maximized_on: None,
        });
        assert_eq!(visible(&c), [false], "{mode:?}");
        assert_eq!(c.dock_reveal(), [], "{mode:?}");
        c.set_dock_revealed(&id("primary"), true);
        assert_eq!(visible(&c), [false], "{mode:?}");
    }
}

/// A 1080p screen at 100 %, `id`, its top-left at (0, `y`).
fn screen_at(id: &str, y: i32, primary: bool) -> MonitorInfo {
    let bounds = Rect {
        x: 0,
        y,
        w: 1920,
        h: 1080,
    };
    MonitorInfo {
        id: MonitorId(id.into()),
        bounds,
        work: bounds,
        dpi_scale: 1.0,
        primary,
    }
}

#[test]
fn always_reveals_on_a_screen_with_a_screen_below() {
    let mut c = core_with(vec![
        screen_at("upper", 0, true),
        screen_at("lower", 1080, false),
    ]);
    c.set_dock_screens(DockScreens::All);
    c.set_dock_hide(DockHide::Always);
    assert_eq!(
        c.dock_reveal(),
        [watched("upper", false), watched("lower", false)]
    );
    let upper = c.dock_layouts()[0].clone();
    let step = |revealed, cursor| reveal_step(revealed, cursor, upper.reserve, upper.hover_rect);
    // The pointer does not stop at the upper screen's bottom edge: read past it, on the
    // lower screen, it still reveals the upper dock.
    assert!(!step(false, (960, 1000)));
    assert!(step(false, (960, 1078)));
    assert!(step(false, (960, 1100)));
    assert!(c.set_dock_revealed(&id("upper"), true));
    assert_eq!(visible(&c), [true, false]);
    // Back up above the dock: the reveal ends.
    assert!(!step(true, (960, upper.hover_rect.y - 1)));
    assert!(c.set_dock_revealed(&id("upper"), false));
    assert_eq!(visible(&c), [false, false]);
}
