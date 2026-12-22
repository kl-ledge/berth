//! Each dock's own list with `dock_apps` on `Screen`: the pins and its screen's apps, and
//! what follows from it (active mark, attention, minimize targets).

use super::tests::{core_with, monitor};
use super::*;
use crate::dock::{DockApps, DockItemView, DockScope, DockScreens, RunningWindow};
use crate::settings::DockHide;

fn id(m: &str) -> MonitorId {
    MonitorId(m.into())
}

fn key(k: &str) -> AppKey {
    AppKey(k.into())
}

/// An app with one quiet window on each of `monitors`.
fn open(k: &str, monitors: &[&str]) -> RunningApp {
    RunningApp {
        key: key(k),
        name: k.into(),
        target: String::new(),
        icon_id: None,
        windows: monitors
            .iter()
            .map(|m| RunningWindow {
                monitor: Some(id(m)),
                attention: false,
            })
            .collect(),
        prompt: false,
    }
}

/// `app` with every window asking for attention.
fn asking(mut app: RunningApp) -> RunningApp {
    for window in &mut app.windows {
        window.attention = true;
    }
    app
}

/// The monitors `one`, `two` and `three` side by side, `primary` being the primary one.
fn screens(primary: &str) -> Vec<MonitorInfo> {
    ["one", "two", "three"]
        .into_iter()
        .zip([0, 1920, 3840])
        .map(|(m, x)| {
            let mut info = monitor(m, 1920, 1080, 1.0, m == primary);
            info.bounds.x = x;
            info.work.x = x;
            info
        })
        .collect()
}

/// The owner's example: a dock per screen with its own apps, `chrome` pinned and open on
/// `three`, `code` open on `one` (the primary), `term` on `two`.
fn example() -> Core {
    let mut c = core_with(screens("one"));
    c.settings.dock = vec![DockEntry::App {
        key: key("chrome"),
        name: "chrome".into(),
        target: String::new(),
    }];
    c.set_dock_screens(DockScreens::All);
    c.set_dock_apps(DockApps::Screen);
    c.set_running(vec![
        open("code", &["one"]),
        open("term", &["two"]),
        open("chrome", &["three"]),
    ]);
    c
}

/// The slots `monitor`'s dock draws: its own list, else the full one.
fn items(c: &Core, monitor: &str) -> Vec<DockItemView> {
    let dock = c.snapshot().dock;
    dock.screens
        .into_iter()
        .find(|s| s.monitor == id(monitor))
        .map_or(dock.items, |s| s.items)
}

/// The monitors whose dock has its own list, in order.
fn filtering(c: &Core) -> Vec<MonitorId> {
    let screens = c.snapshot().dock.screens;
    screens.into_iter().map(|s| s.monitor).collect()
}

/// Each app of `monitor`'s dock with what `flag` reads from its slot.
fn apps<T>(c: &Core, monitor: &str, flag: impl Fn(&DockItemView) -> T) -> Vec<(String, T)> {
    items(c, monitor)
        .iter()
        .filter_map(|i| match i {
            DockItemView::App { key, .. } => Some((key.0.clone(), flag(i))),
            DockItemView::Separator { .. } => None,
        })
        .collect()
}

/// Each app of `monitor`'s dock and whether it is marked open.
fn shown(c: &Core, monitor: &str) -> Vec<(String, bool)> {
    apps(c, monitor, |i| {
        matches!(i, DockItemView::App { running: true, .. })
    })
}

/// The apps of `monitor`'s dock marked active.
fn active(c: &Core, monitor: &str) -> Vec<String> {
    marked(apps(c, monitor, |i| {
        matches!(i, DockItemView::App { active: true, .. })
    }))
}

/// The apps of `monitor`'s dock carrying the attention badge.
fn badged(c: &Core, monitor: &str) -> Vec<String> {
    marked(apps(c, monitor, |i| {
        matches!(
            i,
            DockItemView::App {
                attention: true,
                ..
            }
        )
    }))
}

fn marked(apps: Vec<(String, bool)>) -> Vec<String> {
    apps.into_iter()
        .filter_map(|(k, on)| on.then_some(k))
        .collect()
}

fn on(k: &str) -> (String, bool) {
    (k.into(), true)
}

fn off(k: &str) -> (String, bool) {
    (k.into(), false)
}

fn visible(c: &Core) -> Vec<bool> {
    c.dock_layouts().iter().map(|p| p.visible).collect()
}

#[test]
fn each_dock_shows_the_pins_and_its_own_apps() {
    let c = example();
    assert_eq!(shown(&c, "one"), [on("chrome"), on("code"), on("term")]);
    assert_eq!(shown(&c, "two"), [off("chrome"), on("term")]);
    assert_eq!(shown(&c, "three"), [on("chrome")]);
    assert_eq!(filtering(&c), [id("two"), id("three")]);
}

#[test]
fn only_a_connected_secondary_dock_has_a_scope_of_its_own() {
    let c = example();
    let scope = |m: &str| c.dock_scope(Some(&id(m)));
    assert_eq!(scope("two"), DockScope::Screen(id("two")));
    assert_eq!(scope("one"), DockScope::All);
    assert_eq!(scope("gone"), DockScope::All);
    assert_eq!(c.dock_scope(None), DockScope::All);
}

#[test]
fn closing_from_a_gone_screen_closes_nothing() {
    let mut c = example();
    assert_eq!(c.dock_close_scope(Some(&id("gone"))), None);
    c.set_dock_apps(DockApps::All);
    assert_eq!(c.dock_close_scope(Some(&id("gone"))), None);
}

#[test]
fn closing_from_a_connected_screen_follows_its_dock() {
    let c = example();
    let scope = |m: &str| c.dock_close_scope(Some(&id(m)));
    assert_eq!(scope("two"), Some(DockScope::Screen(id("two"))));
    assert_eq!(scope("one"), Some(DockScope::All));
    assert_eq!(c.dock_close_scope(None), Some(DockScope::All));
}

#[test]
fn every_dock_is_the_same_by_default() {
    let mut c = example();
    c.set_dock_apps(DockApps::All);
    assert_eq!(c.snapshot().dock.screens, []);
    assert_eq!(c.dock_scope(Some(&id("two"))), DockScope::All);
    c.set_dock_apps(DockApps::Screen);
    c.set_dock_screens(DockScreens::Primary);
    assert_eq!(c.snapshot().dock.screens, []);
    assert_eq!(c.dock_scope(Some(&id("two"))), DockScope::All);
}

#[test]
fn an_app_on_two_screens_is_active_only_where_its_front_window_is() {
    let mut c = example();
    c.set_running(vec![open("term", &["two", "three"])]);
    c.set_active_key(Some(key("term")));
    c.set_active_monitor(Some(id("two")));
    assert_eq!(active(&c, "one"), ["term"]);
    assert_eq!(active(&c, "two"), ["term"]);
    assert_eq!(active(&c, "three"), [""; 0]);
    assert_eq!(shown(&c, "two"), [off("chrome"), on("term")]);
    assert_eq!(shown(&c, "three"), [off("chrome"), on("term")]);
}

#[test]
fn a_window_on_an_unknown_screen_shows_on_the_primary_only() {
    let mut c = example();
    let mut lost = open("lost", &["one"]);
    lost.windows[0].monitor = None;
    c.set_running(vec![lost]);
    c.set_active_key(Some(key("lost")));
    assert_eq!(shown(&c, "one"), [off("chrome"), on("lost")]);
    assert_eq!(active(&c, "one"), ["lost"]);
    assert_eq!(shown(&c, "two"), [off("chrome")]);
    assert_eq!(shown(&c, "three"), [off("chrome")]);
}

#[test]
fn the_new_primary_shows_everything() {
    let mut c = example();
    c.set_monitors(screens("two"));
    assert_eq!(filtering(&c), [id("one"), id("three")]);
    assert_eq!(shown(&c, "two"), [on("chrome"), on("code"), on("term")]);
    assert_eq!(shown(&c, "one"), [off("chrome"), on("code")]);
}

#[test]
fn a_pinned_app_open_elsewhere_keeps_its_icon() {
    let mut c = example();
    c.set_running(vec![RunningApp {
        icon_id: Some("run".into()),
        ..open("chrome", &["three"])
    }]);
    let icons = apps(&c, "two", |i| match i {
        DockItemView::App { icon_id, .. } => icon_id.clone(),
        DockItemView::Separator { .. } => None,
    });
    assert_eq!(icons, [("chrome".to_owned(), Some("run".to_owned()))]);
}

#[test]
fn attention_marks_and_brings_back_only_its_screen_and_the_primary() {
    let mut c = example();
    c.set_dock_hide(DockHide::Always);
    assert_eq!(visible(&c), [false, false, false]);
    let mut term = open("term", &["two", "three"]);
    term.windows[0].attention = true;
    c.set_running(vec![term]);
    assert_eq!(visible(&c), [true, true, false]);
    assert_eq!(badged(&c, "one"), ["term"]);
    assert_eq!(badged(&c, "two"), ["term"]);
    assert_eq!(shown(&c, "three"), [off("chrome"), on("term")]);
    assert_eq!(badged(&c, "three"), [""; 0]);
}

#[test]
fn the_prompt_shows_on_every_dock() {
    let mut c = example();
    c.set_dock_hide(DockHide::Always);
    c.set_running(vec![RunningApp {
        prompt: true,
        ..asking(open("uac", &["one"]))
    }]);
    for m in ["one", "two", "three"] {
        assert_eq!(shown(&c, m), [off("chrome"), on("uac")]);
        assert_eq!(badged(&c, m), ["uac"]);
    }
    assert_eq!(visible(&c), [true, true, true]);
}

#[test]
fn each_dock_target_has_its_own_icons() {
    let targets = example().dock_targets();
    let keys = |i: usize| -> Vec<_> { targets[i].icons.iter().map(|(k, _)| k.clone()).collect() };
    assert_eq!(keys(0), [key("chrome"), key("code"), key("term")]);
    assert_eq!(keys(2), [key("chrome")]);
}
