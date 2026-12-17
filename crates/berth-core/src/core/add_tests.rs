use super::tests::{cell, core_with, mid, monitor};
use super::*;
use crate::layout::{MonitorInfo, Rect};

fn clock() -> WidgetKind {
    WidgetKind::from_static("clock")
}

/// A second screen to the right of the primary: `monitor()` puts every screen at x 0.
fn right_of(id: &str, w: i32, h: i32) -> MonitorInfo {
    let mut m = monitor(id, w, h, 1.0, false);
    m.bounds = Rect {
        x: 1920,
        y: 0,
        w,
        h,
    };
    m.work = m.bounds;
    m
}

fn two_screens() -> Core {
    core_with(vec![
        monitor("a", 1920, 1000, 1.0, true),
        right_of("b", 1920, 1000),
    ])
}

fn shown_at(c: &Core, id: InstanceId) -> (MonitorId, Cell) {
    let p = c
        .placed()
        .into_iter()
        .find(|p| p.instance.id == id)
        .unwrap();
    (p.shown_on, p.cell)
}

#[test]
fn add_on_fills_the_given_screen_row_by_row() {
    let mut c = two_screens();
    let first = c.add_on(clock(), Size::Small, &mid("b")).unwrap();
    let second = c.add_on(clock(), Size::Small, &mid("b")).unwrap();
    assert_eq!(shown_at(&c, first), (mid("b"), cell(0, 0)));
    assert_eq!(shown_at(&c, second), (mid("b"), cell(1, 0)));
    assert!(c.settings().instances.iter().all(|i| i.monitor == mid("b")));
}

#[test]
fn add_on_an_unknown_screen_uses_the_primary() {
    let mut c = two_screens();
    c.add_on(clock(), Size::Small, &mid("gone")).unwrap();
    assert_eq!(c.settings().instances[0].monitor, mid("a"));
}

#[test]
fn add_on_works_while_locked() {
    let mut c = two_screens();
    c.set_locked(true);
    assert!(c.add_on(clock(), Size::Small, &mid("a")).is_ok());
}

#[test]
fn duplicate_copies_kind_and_size_on_the_tile_s_screen() {
    let mut c = two_screens();
    let id = c
        .add_on(WidgetKind::from_static("weather"), Size::Wide, &mid("b"))
        .unwrap();
    let copy = c.duplicate(id).unwrap();
    let i = c
        .settings()
        .instances
        .iter()
        .find(|i| i.id == copy)
        .unwrap();
    assert_eq!(i.kind, WidgetKind::from_static("weather"));
    assert_eq!(i.size, Size::Wide);
    assert_eq!(shown_at(&c, copy), (mid("b"), cell(2, 0)));
}

#[test]
fn duplicate_refuses_an_unknown_tile_and_a_full_screen() {
    let mut c = core_with(vec![monitor("a", 400, 268, 1.0, true)]);
    assert_eq!(c.duplicate(InstanceId(99)), Err(Refusal::UnknownInstance));
    let id = c.add_on(clock(), Size::Small, &mid("a")).unwrap();
    c.add_on(clock(), Size::Small, &mid("a")).unwrap();
    assert_eq!(c.duplicate(id), Err(Refusal::NoRoom));
}

#[test]
fn duplicate_works_while_locked() {
    let mut c = two_screens();
    let id = c.add_on(clock(), Size::Small, &mid("a")).unwrap();
    c.set_locked(true);
    assert!(c.duplicate(id).is_ok());
}
