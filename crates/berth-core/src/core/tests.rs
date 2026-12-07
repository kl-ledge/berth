use super::*;
use crate::layout::{Instance, Rect, WidgetKind};

pub(super) fn mid(s: &str) -> MonitorId {
    MonitorId(s.into())
}

pub(super) fn monitor(id: &str, w: i32, h: i32, scale: f64, primary: bool) -> MonitorInfo {
    MonitorInfo {
        id: mid(id),
        bounds: Rect { x: 0, y: 0, w, h },
        work: Rect { x: 0, y: 0, w, h },
        dpi_scale: scale,
        primary,
    }
}

/// 2 columns x 1 row at 100 %: pitch 156x164.
fn tiny() -> MonitorInfo {
    monitor("a", 400, 200, 1.0, true)
}

pub(super) fn core_with(monitors: Vec<MonitorInfo>) -> Core {
    Core::new(Settings::default(), monitors, "0.1.0")
}

fn cell(col: u16, row: u16) -> Cell {
    Cell { col, row }
}

fn cell_of(core: &Core, id: InstanceId) -> Cell {
    core.settings()
        .instances
        .iter()
        .find(|i| i.id == id)
        .unwrap()
        .cell
}

#[test]
fn add_places_at_first_free_cell_on_primary() {
    let mut c = core_with(vec![
        monitor("b", 1920, 1000, 1.0, false),
        monitor("a", 1920, 1000, 1.0, true),
    ]);
    let id = c.add(WidgetKind::Clock, Size::Small, None).unwrap();
    let i = &c.settings().instances[0];
    assert_eq!(
        (i.id, i.monitor.clone(), i.cell),
        (id, mid("a"), cell(0, 0))
    );
}

#[test]
fn add_same_kind_twice_gives_two_ids() {
    let mut c = core_with(vec![monitor("a", 1920, 1000, 1.0, true)]);
    let a = c.add(WidgetKind::Clock, Size::Small, None).unwrap();
    let b = c.add(WidgetKind::Clock, Size::Small, None).unwrap();
    assert_ne!(a, b);
    assert_eq!(cell_of(&c, b), cell(1, 0));
}

#[test]
fn add_is_refused_when_grid_full() {
    let mut c = core_with(vec![tiny()]);
    c.add(WidgetKind::Clock, Size::Small, None).unwrap();
    c.add(WidgetKind::Clock, Size::Small, None).unwrap();
    assert_eq!(
        c.add(WidgetKind::Clock, Size::Small, None),
        Err(Refusal::NoRoom)
    );
    assert_eq!(c.settings().instances.len(), 2);
    assert_eq!(c.settings().next_id, 3);
}

#[test]
fn drop_at_snaps_and_avoids_occupied_cells() {
    let mut c = core_with(vec![monitor("a", 1920, 1000, 1.0, true)]);
    let a = c.add(WidgetKind::Clock, Size::Small, None).unwrap();
    let b = c.add(WidgetKind::Clock, Size::Small, None).unwrap();
    // Cell (0,0) is a's; dropping b on it lands on the nearest free cell.
    let got = c.drop_at(b, &mid("a"), (24, 12)).unwrap();
    assert_eq!(got, cell(1, 0));
    assert_eq!(cell_of(&c, a), cell(0, 0));
    // Dropping a tile onto its own cell is allowed.
    assert_eq!(c.drop_at(a, &mid("a"), (24, 12)), Ok(cell(0, 0)));
}

#[test]
fn drop_at_can_change_monitor() {
    let mut c = core_with(vec![
        monitor("a", 1920, 1000, 1.0, true),
        monitor("b", 1920, 1000, 1.0, false),
    ]);
    let a = c.add(WidgetKind::Clock, Size::Small, None).unwrap();
    c.drop_at(a, &mid("b"), (24 + 156, 12)).unwrap();
    let i = &c.settings().instances[0];
    assert_eq!((i.monitor.clone(), i.cell), (mid("b"), cell(1, 0)));
}

#[test]
fn drop_at_unknown_monitor_means_primary() {
    let mut c = core_with(vec![monitor("a", 1920, 1000, 1.0, true)]);
    let a = c.add(WidgetKind::Clock, Size::Small, None).unwrap();
    c.drop_at(a, &mid("nope"), (24 + 156, 12)).unwrap();
    assert_eq!(c.settings().instances[0].monitor, mid("a"));
}

#[test]
fn drop_at_pins_nearest_rounding_on_trial_grid() {
    let mut c = core_with(vec![monitor("a", 3840, 2025, 1.25, true)]);
    let a = c.add(WidgetKind::Clock, Size::Small, None).unwrap();
    // Origin (30, 55), pitch 195: the midpoint between cols 0 and 1 is x=127.5,
    // between cols 1 and 2 it is 322.5.
    assert_eq!(c.drop_at(a, &mid("a"), (322, 55)).unwrap(), cell(1, 0));
    assert_eq!(c.drop_at(a, &mid("a"), (323, 55)).unwrap(), cell(2, 0));
}

#[test]
fn drop_window_at_adds_the_target_monitors_shadow_margin() {
    let mut c = core_with(vec![
        monitor("a", 3840, 2025, 1.25, true),
        monitor("p", 2160, 3840, 1.5, false),
    ]);
    let a = c.add(WidgetKind::Clock, Size::Small, None).unwrap();
    // At 1.25 the margin is (13, 8): window x 309 puts the tile at 322, x 310 at 323.
    assert_eq!(
        c.drop_window_at(a, &mid("a"), (309, 7)).unwrap(),
        cell(1, 0)
    );
    assert_eq!(
        c.drop_window_at(a, &mid("a"), (310, 7)).unwrap(),
        cell(2, 0)
    );
    // At 1.5 the margin is (15, 9); origin (36, 18), pitch (234, 246).
    let got = c.drop_window_at(a, &mid("p"), (36 + 2 * 234 - 15, 18 + 3 * 246 - 9));
    assert_eq!(got.unwrap(), cell(2, 3));
    assert_eq!(c.settings().instances[0].monitor, mid("p"));
}

#[test]
fn drop_window_at_adds_no_margin_under_a_glass_surface() {
    let mut c = core_with(vec![monitor("a", 3840, 2025, 1.25, true)]);
    let a = c.add(WidgetKind::Clock, Size::Small, None).unwrap();
    c.set_surface(Surface::Translucent);
    // The window is the card: x 322 is the tile's own corner, x 323 rounds to col 2.
    assert_eq!(
        c.drop_window_at(a, &mid("a"), (322, 55)).unwrap(),
        cell(1, 0)
    );
    assert_eq!(
        c.drop_window_at(a, &mid("a"), (323, 55)).unwrap(),
        cell(2, 0)
    );
}

#[test]
fn set_surface_changes_the_windows_not_the_cells() {
    let mut c = core_with(vec![monitor("a", 3840, 2025, 1.25, true)]);
    c.add(WidgetKind::Clock, Size::Small, None).unwrap();
    let opaque = c.placed()[0].clone();
    c.set_surface(Surface::Liquid);
    let glass = c.placed()[0].clone();
    assert_eq!(glass.cell, opaque.cell);
    assert_eq!(
        (glass.window.x, glass.window.w),
        (opaque.window.x + 13, opaque.window.w - 26)
    );
}

#[test]
fn drop_window_at_unknown_monitor_uses_the_primary_margin() {
    let mut c = core_with(vec![monitor("a", 3840, 2025, 1.25, true)]);
    let a = c.add(WidgetKind::Clock, Size::Small, None).unwrap();
    assert_eq!(
        c.drop_window_at(a, &mid("gone"), (310, 7)).unwrap(),
        cell(2, 0)
    );
}

#[test]
fn resize_keeps_cell_when_it_fits() {
    let mut c = core_with(vec![monitor("a", 1920, 1000, 1.0, true)]);
    let a = c.add(WidgetKind::Clock, Size::Small, None).unwrap();
    c.resize(a, Size::Large).unwrap();
    assert_eq!(
        (c.settings().instances[0].size, cell_of(&c, a)),
        (Size::Large, cell(0, 0))
    );
}

#[test]
fn resize_moves_to_nearest_free_cell_otherwise() {
    let mut c = core_with(vec![monitor("a", 1920, 1000, 1.0, true)]);
    let a = c.add(WidgetKind::Clock, Size::Small, None).unwrap();
    c.add(WidgetKind::Clock, Size::Small, None).unwrap();
    c.resize(a, Size::Wide).unwrap();
    assert_eq!(cell_of(&c, a), cell(0, 1));
}

#[test]
fn resize_without_room_is_refused_and_changes_nothing() {
    let mut c = core_with(vec![tiny()]);
    let a = c.add(WidgetKind::Clock, Size::Small, None).unwrap();
    let before = c.settings().clone();
    assert_eq!(c.resize(a, Size::Large), Err(Refusal::NoRoom));
    assert_eq!(c.settings(), &before);
}

#[test]
fn locked_refuses_move_resize_remove_but_not_add() {
    let mut c = core_with(vec![monitor("a", 1920, 1000, 1.0, true)]);
    let a = c.add(WidgetKind::Clock, Size::Small, None).unwrap();
    c.set_locked(true);
    assert_eq!(c.remove(a), Err(Refusal::Locked));
    assert_eq!(c.resize(a, Size::Wide), Err(Refusal::Locked));
    assert_eq!(c.drop_at(a, &mid("a"), (0, 0)), Err(Refusal::Locked));
    assert!(c.add(WidgetKind::Weather, Size::Small, None).is_ok());
}

#[test]
fn unknown_instance_is_refused() {
    let mut c = core_with(vec![tiny()]);
    assert_eq!(c.remove(InstanceId(9)), Err(Refusal::UnknownInstance));
    assert_eq!(
        c.resize(InstanceId(9), Size::Wide),
        Err(Refusal::UnknownInstance)
    );
}

#[test]
fn remove_deletes_the_instance() {
    let mut c = core_with(vec![tiny()]);
    let a = c.add(WidgetKind::Clock, Size::Small, None).unwrap();
    c.remove(a).unwrap();
    assert!(c.settings().instances.is_empty());
}

#[test]
fn can_grow_lists_only_sizes_with_room() {
    let mut c = core_with(vec![tiny()]);
    let a = c.add(WidgetKind::Clock, Size::Small, None).unwrap();
    // 2 x 1 grid: Large never fits, Wide does.
    assert_eq!(
        c.snapshot().tiles[0].can_grow,
        vec![Size::Small, Size::Wide]
    );
    c.add(WidgetKind::Clock, Size::Small, None).unwrap();
    let tiles = c.snapshot().tiles;
    assert_eq!(tiles[0].id, a);
    assert_eq!(tiles[0].can_grow, vec![Size::Small]);
}

#[test]
fn set_widget_pct_clamps_and_keeps_cells() {
    let mut c = core_with(vec![monitor("a", 1920, 1000, 1.0, true)]);
    let a = c.add(WidgetKind::Clock, Size::Small, None).unwrap();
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
        c.add(WidgetKind::Clock, Size::Small, None).unwrap();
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
        kind: WidgetKind::Clock,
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
        kind: WidgetKind::Clock,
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
            kind: WidgetKind::Clock,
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
    let id = c.add(WidgetKind::Clock, Size::Small, None).unwrap();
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

#[test]
fn refusal_wire_format_is_camel_case() {
    assert_eq!(
        serde_json::to_string(&Refusal::NoRoom).unwrap(),
        "\"noRoom\""
    );
    assert_eq!(
        serde_json::to_string(&Refusal::UnknownInstance).unwrap(),
        "\"unknownInstance\""
    );
}
