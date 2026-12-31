//! Tests of the resize gesture: the size a dragged corner gives, and the drop that keeps the
//! tile where it is shown.

use serde_json::json;

use super::size_tests::{core_on, demo, free, reduced, screen, shown_size, size, stored, widget};
use super::tests::{cell, cell_of, core_with, mid, monitor};
use super::*;

/// The size and fit under a pointer `dx`, `dy` pixels from the corner of tile `id`.
fn at(c: &Core, id: InstanceId, dx: i32, dy: i32) -> (Size, Fit) {
    let tile = c.tile_frame(id).unwrap().tile;
    let target = c.resize_target(id, (tile.x + dx, tile.y + dy)).unwrap();
    (target.size, target.fit)
}

/// One 1×1 tile of a free widget at cell (1, 1) of a 6 by 4 grid.
fn one() -> (Core, InstanceId) {
    let mut c = core_on(6, 4, free());
    let id = c
        .add(demo(), Size::SMALL, Some((mid("a"), cell(1, 1))))
        .unwrap();
    (c, id)
}

#[test]
fn the_size_is_the_pointer_s_distance_in_rounded_pitches() {
    let (c, id) = one();
    // Pitch 156 by 164: the half is the limit.
    for (dx, dy, cells) in [
        (142, 150, (1, 1)),
        (233, 245, (1, 1)),
        (234, 246, (2, 2)),
        (312, 150, (2, 1)),
        (142, 492, (1, 3)),
    ] {
        assert_eq!(at(&c, id, dx, dy).0.cells(), cells, "{dx}, {dy}");
    }
}

#[test]
fn the_size_stops_at_one_cell_and_at_the_edge_of_the_tile_s_grid() {
    let (mut c, id) = one();
    for (dx, dy, cells) in [
        (-400, -400, (1, 1)),
        (-400, 312, (1, 2)),
        (90_000, 90_000, (5, 3)),
        (i32::MAX - 1000, i32::MIN + 1000, (5, 1)),
    ] {
        assert_eq!(at(&c, id, dx, dy).0.cells(), cells, "{dx}, {dy}");
    }
    // Over another screen, the size is still counted on the tile's own.
    let mut b = screen("b", 20, 12, false);
    (b.bounds.x, b.work.x) = (984, 984);
    c.set_monitors(vec![screen("a", 6, 4, true), b]);
    assert_eq!(at(&c, id, 1500, 100).0, size(5, 1));
}

#[test]
fn the_size_stops_at_eight_cells() {
    let mut c = core_on(20, 12, free());
    let id = c.add(demo(), Size::SMALL, None).unwrap();
    assert_eq!(at(&c, id, 90_000, 90_000), (size(8, 8), Fit::Ok));
}

#[test]
fn a_size_is_not_allowed_before_it_has_no_room() {
    let mut c = core_on(6, 4, json!(["1x1", "2x1", "3x1"]));
    let id = c.add(demo(), Size::SMALL, None).unwrap();
    let clock = WidgetKind::from_static("clock");
    c.add(clock, Size::SMALL, Some((mid("a"), cell(2, 0))))
        .unwrap();
    assert_eq!(at(&c, id, 142, 150), (size(1, 1), Fit::Ok));
    assert_eq!(at(&c, id, 312, 150), (size(2, 1), Fit::Ok));
    assert_eq!(at(&c, id, 468, 150), (size(3, 1), Fit::NoRoom));
    assert_eq!(at(&c, id, 468, 328), (size(3, 2), Fit::NotAllowed));
    assert_eq!(at(&c, id, 142, 328), (size(1, 2), Fit::NotAllowed));
}

#[test]
fn the_frame_lands_on_the_cells_at_any_widget_scale() {
    for pct in [75, 100, 150] {
        let screen = monitor("a", 3840, 2100, 1.25, true);
        let mut c = core_with(vec![screen.clone()]);
        c.set_external(widget(free()));
        c.set_widget_pct(pct);
        let id = c
            .add(demo(), Size::SMALL, Some((mid("a"), cell(2, 1))))
            .unwrap();
        let grid = c.grid(&screen);
        let last = grid.tile_rect(cell(4, 3), Size::SMALL);
        let target = c
            .resize_target(id, (last.x + last.w, last.y + last.h))
            .unwrap();
        assert_eq!(target.size, size(3, 3), "{pct} %");
        assert_eq!(
            target.tile,
            grid.tile_rect(cell(2, 1), size(3, 3)),
            "{pct} %"
        );
        assert_eq!(target.dpi_scale, 1.25);
    }
}

#[test]
fn nothing_to_aim_at_when_locked_unknown_or_of_one_size() {
    let (mut c, id) = one();
    assert_eq!(c.resize_target(InstanceId(99), (0, 0)), None);
    c.set_locked(true);
    assert_eq!(c.resize_target(id, (0, 0)), None);
    c.set_locked(false);
    assert!(c.resize_target(id, (0, 0)).is_some());
    c.set_external(widget(json!(["1x1"])));
    assert_eq!(c.resize_target(id, (0, 0)), None);
    c.set_external(Vec::new());
    assert_eq!(c.resize_target(id, (0, 0)), None);
}

#[test]
fn resizing_in_place_keeps_the_cell_and_the_neighbours() {
    let (mut c, id) = one();
    let clock = WidgetKind::from_static("clock");
    let other = c
        .add(clock, Size::SMALL, Some((mid("a"), cell(3, 1))))
        .unwrap();
    c.resize_in_place(id, size(2, 3)).unwrap();
    assert_eq!((stored(&c, id), cell_of(&c, id)), (size(2, 3), cell(1, 1)));
    let shown: Vec<_> = c.placed().iter().map(|p| (p.instance.id, p.cell)).collect();
    assert_eq!(shown, [(id, cell(1, 1)), (other, cell(3, 1))]);
}

#[test]
fn a_refused_resize_in_place_changes_nothing() {
    let (mut c, id) = one();
    let clock = WidgetKind::from_static("clock");
    c.add(clock.clone(), Size::SMALL, Some((mid("a"), cell(2, 1))))
        .unwrap();
    let fixed = c.add(clock, Size::SMALL, None).unwrap();
    let before = c.settings().clone();
    // Over a neighbour, though a free cell would hold it elsewhere; then past the grid.
    assert_eq!(c.resize_in_place(id, size(2, 1)), Err(Refusal::NoRoom));
    assert_eq!(c.resize_in_place(id, size(1, 4)), Err(Refusal::NoRoom));
    assert_eq!(c.resize_in_place(fixed, size(1, 2)), Err(Refusal::BadValue));
    assert_eq!(
        c.resize_in_place(InstanceId(99), size(1, 2)),
        Err(Refusal::UnknownInstance)
    );
    assert_eq!(c.settings(), &before);
}

#[test]
fn a_lock_or_a_removal_during_the_gesture_refuses_the_drop() {
    let (mut c, id) = one();
    let tile = c.tile_frame(id).unwrap().tile;
    let target = c.resize_target(id, (tile.x + 312, tile.y + 150)).unwrap();
    assert_eq!(target.fit, Fit::Ok);
    c.set_locked(true);
    assert_eq!(c.resize_in_place(id, target.size), Err(Refusal::Locked));
    assert_eq!(stored(&c, id), Size::SMALL);
    c.set_locked(false);
    c.remove(id).unwrap();
    assert_eq!(
        c.resize_in_place(id, target.size),
        Err(Refusal::UnknownInstance)
    );
}

#[test]
fn the_size_already_shown_stores_nothing() {
    let (mut c, id) = reduced();
    let before = c.settings().clone();
    c.resize_in_place(id, size(4, 3)).unwrap();
    assert_eq!(c.settings(), &before);
    c.set_monitors(vec![screen("a", 6, 4, true)]);
    assert_eq!(shown_size(&c, id), Some(size(4, 4)));

    // Parked on the primary screen: it goes home when its own comes back.
    let (mut c, id) = one();
    c.set_monitors(vec![screen("z", 6, 4, true)]);
    let before = c.settings().clone();
    c.resize_in_place(id, Size::SMALL).unwrap();
    assert_eq!(c.settings(), &before);
    // A real choice adopts the screen it is shown on.
    c.resize_in_place(id, size(2, 1)).unwrap();
    assert_eq!(c.settings().instances[0].monitor, mid("z"));
}

#[test]
fn the_fit_s_wire_names_are_camel_case() {
    let names = [Fit::Ok, Fit::NoRoom, Fit::NotAllowed].map(|f| json!(f));
    assert_eq!(names, [json!("ok"), json!("noRoom"), json!("notAllowed")]);
}
