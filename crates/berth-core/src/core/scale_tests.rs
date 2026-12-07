//! Tests of the widget scale and of tiles shown away from their own monitor (a monitor gone
//! or too small): they keep their stored cell and come back.

use super::tests::{cell, cell_of, core_with, mid, monitor};
use super::*;
use crate::layout::{Instance, WidgetKind};
#[test]
fn set_widget_pct_clamps_and_keeps_cells() {
    let mut c = core_with(vec![monitor("a", 1920, 1000, 1.0, true)]);
    let a = c
        .add(WidgetKind::from_static("clock"), Size::Small, None)
        .unwrap();
    c.set_widget_pct(10);
    assert_eq!(c.settings().widget_pct, 75);
    c.set_widget_pct(999);
    assert_eq!(c.settings().widget_pct, 150);
    assert_eq!(cell_of(&c, a), cell(0, 0));
}

#[test]
fn bigger_widgets_omit_tiles_without_room_but_keep_them_stored() {
    let mut c = core_with(vec![monitor("a", 600, 400, 1.0, true)]);
    for _ in 0..3 {
        c.add(WidgetKind::from_static("clock"), Size::Small, None)
            .unwrap();
    }
    let stored = c.settings().instances.clone();
    c.set_widget_pct(150);
    let shown: Vec<_> = c
        .placed()
        .iter()
        .map(|p| (p.instance.id.0, p.cell))
        .collect();
    assert_eq!(shown, vec![(1, cell(0, 0)), (2, cell(1, 0))]);
    let ids: Vec<_> = c.snapshot().tiles.iter().map(|t| t.id.0).collect();
    assert_eq!(ids, vec![1, 2]);
    assert_eq!(c.settings().instances, stored);
}

fn displaced_core() -> Core {
    let a = monitor("a", 1920, 1000, 1.0, true);
    let mut s = Settings::default();
    let mk = |id, size, col, row| Instance {
        id: InstanceId(id),
        kind: WidgetKind::from_static("clock"),
        size,
        monitor: mid("a"),
        cell: cell(col, row),
    };
    s.instances = vec![mk(1, Size::Wide, 10, 0), mk(2, Size::Small, 6, 0)];
    s.next_id = 3;
    let mut c = Core::new(s, vec![a], "0.1.0");
    c.set_widget_pct(150);
    c
}

fn shown_cell(c: &Core, id: u32) -> Cell {
    c.placed()
        .iter()
        .find(|p| p.instance.id.0 == id)
        .unwrap()
        .cell
}

#[test]
fn shrinking_a_displaced_tile_keeps_it_at_its_shown_cell() {
    let mut c = displaced_core();
    let (before1, before2) = (shown_cell(&c, 1), shown_cell(&c, 2));
    assert_ne!(before1, cell(10, 0));
    c.resize(InstanceId(1), Size::Small).unwrap();
    assert_eq!(c.placed().len(), 2);
    assert_eq!((shown_cell(&c, 1), shown_cell(&c, 2)), (before1, before2));
    assert_eq!(cell_of(&c, InstanceId(1)), before1);
}

#[test]
fn resizing_an_orphan_adopts_the_monitor_it_is_shown_on() {
    let a = monitor("a", 1920, 1000, 1.0, true);
    let mk = |id, size, monitor: &str, col, row| Instance {
        id: InstanceId(id),
        kind: WidgetKind::from_static("clock"),
        size,
        monitor: mid(monitor),
        cell: cell(col, row),
    };
    let s = Settings {
        instances: vec![
            mk(1, Size::Wide, "a", 1, 0),
            mk(2, Size::Small, "gone", 1, 0),
        ],
        next_id: 3,
        ..Settings::default()
    };
    let mut c = Core::new(s, vec![a.clone()], "0.1.0");
    c.resize(InstanceId(2), Size::Wide).unwrap();
    let shown = shown_cell(&c, 2);
    let i = &c.settings().instances[1];
    assert_eq!((i.monitor.clone(), i.cell), (mid("a"), shown));
    c.set_monitors(vec![a, monitor("gone", 1920, 1000, 1.0, false)]);
    let p = &c.placed()[1];
    assert_eq!((p.shown_on.clone(), p.cell), (mid("a"), shown));
}

#[test]
fn dropping_an_orphan_stores_the_target_monitor() {
    let a = monitor("a", 1920, 1000, 1.0, true);
    let s = Settings {
        instances: vec![Instance {
            id: InstanceId(1),
            kind: WidgetKind::from_static("clock"),
            size: Size::Small,
            monitor: mid("gone"),
            cell: cell(3, 0),
        }],
        next_id: 2,
        ..Settings::default()
    };
    let mut c = Core::new(s, vec![a], "0.1.0");
    c.drop_at(InstanceId(1), &mid("a"), (24 + 156, 12)).unwrap();
    let i = &c.settings().instances[0];
    assert_eq!((i.monitor.clone(), i.cell), (mid("a"), cell(1, 0)));
}

#[test]
fn tiles_return_to_their_monitor_when_it_comes_back() {
    let a = monitor("a", 1920, 1000, 1.0, true);
    let b = monitor("b", 1920, 1000, 1.0, false);
    let mut c = core_with(vec![a.clone(), b.clone()]);
    let id = c
        .add(WidgetKind::from_static("clock"), Size::Small, None)
        .unwrap();
    c.drop_at(id, &mid("b"), (24 + 156, 12)).unwrap();
    let stored = c.settings().instances.clone();
    c.set_monitors(vec![a.clone()]);
    assert_eq!(c.placed()[0].shown_on, mid("a"));
    assert_eq!(c.settings().instances, stored);
    c.set_monitors(vec![a, b]);
    assert_eq!(
        (c.placed()[0].shown_on.clone(), c.placed()[0].cell),
        (mid("b"), cell(1, 0))
    );
}
