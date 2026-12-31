//! Tests of the sizes a tile may take: what its widget allows, what its screen holds, and the
//! stored size that comes back.

use serde_json::{json, Value};

use super::tests::{cell, cell_of, core_with, mid, monitor};
use super::*;
use crate::external::parse_manifest;

pub(super) fn size(cols: u16, rows: u16) -> Size {
    Size::new(cols, rows).unwrap()
}

pub(super) fn demo() -> WidgetKind {
    WidgetKind::from_static("demo")
}

/// The widget « demo », allowing `sizes`.
pub(super) fn widget(sizes: Value) -> Vec<Found> {
    let manifest = json!({
        "format": 2, "id": "demo", "name": "Demo", "description": "D.", "sizes": sizes
    });
    vec![Found {
        folder: "demo".into(),
        manifest: Ok(parse_manifest("demo", manifest.to_string().as_bytes()).unwrap()),
        revision: 1,
    }]
}

pub(super) fn free() -> Value {
    json!({ "min": "1x1", "max": "8x8" })
}

/// A screen whose grid is `cols` by `rows` at 100 %, above the dock's 68 px strip.
pub(super) fn screen(id: &str, cols: i32, rows: i32, primary: bool) -> MonitorInfo {
    monitor(id, 48 + 156 * cols, 24 + 164 * rows + 68, 1.0, primary)
}

pub(super) fn core_on(cols: i32, rows: i32, sizes: Value) -> Core {
    let mut c = core_with(vec![screen("a", cols, rows, true)]);
    c.set_external(widget(sizes));
    c
}

pub(super) fn shown_size(c: &Core, id: InstanceId) -> Option<Size> {
    let placed = c.placed();
    placed.iter().find(|p| p.instance.id == id).map(|p| p.size)
}

pub(super) fn stored(c: &Core, id: InstanceId) -> Size {
    let instances = &c.settings().instances;
    instances.iter().find(|i| i.id == id).unwrap().size
}

#[test]
fn a_kind_allows_what_ships_or_its_manifest_says() {
    let mut c = core_on(6, 4, free());
    let clock = WidgetKind::from_static("clock");
    assert_eq!(
        c.allowed(&clock),
        Some(Allowed::List(vec![Size::SMALL, Size::WIDE, Size::LARGE]))
    );
    assert_eq!(
        c.allowed(&demo()),
        Some(Allowed::Range {
            min: size(1, 1),
            max: size(8, 8)
        })
    );
    // A folder named after a built-in widget is in error: the widget keeps its sizes.
    let broken = |folder: &str| Found {
        folder: folder.into(),
        manifest: Err("widget.json n’est pas lisible.".into()),
        revision: 1,
    };
    c.set_external(vec![broken("demo"), broken("clock")]);
    assert_eq!(c.allowed(&demo()), None);
    assert!(c.allowed(&clock).is_some());
    c.set_external(Vec::new());
    assert_eq!(c.allowed(&demo()), None);
}

#[test]
fn a_new_tile_takes_the_smallest_size_allowed() {
    let mut c = core_on(6, 4, json!(["2x2", "1x4", "3x1"]));
    let id = c
        .add_on(demo(), c.smallest_size(&demo()), &mid("a"))
        .unwrap();
    assert_eq!(stored(&c, id), size(3, 1));
}

#[test]
fn a_new_tile_takes_the_size_asked_if_the_widget_allows_it() {
    let mut c = core_on(6, 4, json!(["3x3"]));
    let id = c.add_on_sized(demo(), size(3, 3), &mid("a")).unwrap();
    assert_eq!(stored(&c, id), size(3, 3));
    let before = c.settings().clone();
    let refused = c.add_on_sized(demo(), Size::SMALL, &mid("a"));
    assert_eq!(refused, Err(Refusal::BadValue));
    // Not installed any more: no size is allowed.
    c.set_external(Vec::new());
    let refused = c.add_on_sized(demo(), size(3, 3), &mid("a"));
    assert_eq!(refused, Err(Refusal::BadValue));
    assert_eq!(c.settings(), &before);
}

#[test]
fn a_size_the_widget_does_not_allow_is_refused() {
    let mut c = core_on(6, 4, json!(["1x1", "2x2"]));
    let id = c.add(demo(), Size::SMALL, None).unwrap();
    let before = c.settings().clone();
    assert_eq!(c.resize(id, Size::WIDE), Err(Refusal::BadValue));
    assert_eq!(c.settings(), &before);
    // Not installed any more: no size is allowed.
    c.set_external(Vec::new());
    assert_eq!(c.resize(id, Size::LARGE), Err(Refusal::BadValue));
    assert_eq!(c.settings(), &before);
}

/// A 4×4 tile on a screen of 6 by 3 cells, where it is shown 4×3.
pub(super) fn reduced() -> (Core, InstanceId) {
    let mut c = core_on(6, 4, free());
    let id = c.add(demo(), size(4, 4), None).unwrap();
    c.set_monitors(vec![screen("a", 6, 3, true)]);
    assert_eq!(shown_size(&c, id), Some(size(4, 3)));
    (c, id)
}

#[test]
fn a_reduced_tile_is_published_and_framed_as_shown_and_comes_back() {
    let (mut c, id) = reduced();
    let tile = &c.snapshot().tiles[0];
    assert_eq!(tile.size, size(4, 3));
    let frame = c.tile_frame(id).unwrap();
    assert_eq!(
        (frame.tile.w, frame.tile.h),
        (4 * 156 - 14, 3 * 164 - 14),
        "{frame:?}"
    );
    assert_eq!(stored(&c, id), size(4, 4));
    c.set_monitors(vec![screen("a", 6, 4, true)]);
    assert_eq!(shown_size(&c, id), Some(size(4, 4)));
}

#[test]
fn the_copy_of_a_reduced_tile_has_the_size_shown() {
    let (mut c, id) = reduced();
    c.resize(id, size(2, 3)).unwrap();
    assert_eq!(stored(&c, id), size(2, 3));
    let (mut c, id) = reduced();
    c.set_monitors(vec![screen("a", 8, 3, true)]);
    let copy = c.duplicate(id).unwrap();
    assert_eq!(stored(&c, copy), size(4, 3));
    assert_eq!(cell_of(&c, copy), cell(4, 0));
}

#[test]
fn choosing_the_size_shown_replaces_the_stored_one() {
    let (mut c, id) = reduced();
    c.resize(id, size(4, 3)).unwrap();
    assert_eq!(stored(&c, id), size(4, 3));
    c.set_monitors(vec![screen("a", 6, 4, true)]);
    assert_eq!(shown_size(&c, id), Some(size(4, 3)));
}

#[test]
fn moving_a_reduced_tile_keeps_its_stored_size() {
    let (mut c, id) = reduced();
    c.drop_at(id, &mid("a"), (24 + 2 * 156, 12)).unwrap();
    assert_eq!(cell_of(&c, id), cell(2, 0));
    assert_eq!(
        (stored(&c, id), shown_size(&c, id)),
        (size(4, 4), Some(size(4, 3)))
    );
}

#[test]
fn a_tile_dropped_on_another_screen_takes_the_room_it_needs_there() {
    // Shown 4×3 on `a`, it is 4×4 on `b`: the wanted cell leaves room for four rows.
    let (mut c, id) = reduced();
    // Beside `a`, so that the dock of `a` does not cut its grid.
    let mut b = screen("b", 6, 5, false);
    (b.bounds.x, b.work.x) = (5000, 5000);
    c.set_monitors(vec![screen("a", 6, 3, true), b]);
    let low = (5000 + 24, 12 + 2 * 164);
    assert_eq!(c.drop_at(id, &mid("b"), low), Ok(cell(0, 1)));
    assert_eq!(shown_size(&c, id), Some(size(4, 4)));
}

#[test]
fn a_size_the_widget_drops_then_gives_back_returns() {
    let mut c = core_on(6, 4, json!(["1x1", "2x2", "2x4"]));
    let id = c.add(demo(), size(2, 4), None).unwrap();
    c.set_external(widget(json!(["1x1", "2x2"])));
    assert_eq!(shown_size(&c, id), Some(size(2, 2)));
    assert_eq!(stored(&c, id), size(2, 4));
    c.set_external(widget(json!(["1x1", "2x4"])));
    assert_eq!(shown_size(&c, id), Some(size(2, 4)));
}

#[test]
fn a_tile_view_carries_what_is_offered_and_what_has_room() {
    let mut c = core_on(4, 3, free());
    c.add(demo(), Size::SMALL, None).unwrap();
    let tile = c.snapshot().tiles.remove(0);
    let offered = [(1, 1), (2, 1), (2, 2), (1, 4), (2, 4), (4, 2)].map(|(c, r)| size(c, r));
    assert_eq!(tile.sizes, offered);
    let room = [(1, 1), (2, 1), (2, 2), (4, 2)].map(|(c, r)| size(c, r));
    assert_eq!(tile.can_grow, room);
    assert!(tile.resizable);
    assert_eq!(c.snapshot().external[0].sizes, offered);
}

#[test]
fn the_handle_shows_with_several_sizes_and_an_open_layout() {
    let mut c = core_on(6, 4, json!(["1x1", "2x2"]));
    c.add(demo(), Size::SMALL, None).unwrap();
    let resizable = |c: &Core| c.snapshot().tiles[0].resizable;
    assert!(resizable(&c));
    c.set_locked(true);
    assert!(!resizable(&c));
    c.set_locked(false);
    c.set_external(widget(json!(["1x1"])));
    assert!(!resizable(&c));
    // Not installed: it offers the size it has, and nothing to resize.
    c.set_external(Vec::new());
    let tile = c.snapshot().tiles.remove(0);
    assert!(!tile.resizable);
    assert_eq!(
        (tile.sizes, tile.can_grow),
        (vec![Size::SMALL], vec![Size::SMALL])
    );
}
