use super::tests::{core_with, mid, monitor};
use super::*;
use crate::layout::{MonitorInfo, Rect};
use crate::settings::DockHide;

fn one_clock(scale: f64) -> (Core, InstanceId) {
    let mut c = core_with(vec![monitor("a", 1920, 1000, scale, true)]);
    let id = c
        .add_on(WidgetKind::from_static("clock"), Size::SMALL, &mid("a"))
        .unwrap();
    (c, id)
}

fn plain() -> Core {
    core_with(vec![monitor("a", 1920, 1000, 1.0, true)])
}

#[test]
fn a_tile_frame_is_the_window_less_its_scaled_shadow_margin() {
    let (c, id) = one_clock(1.25);
    let f = c.tile_frame(id).unwrap();
    assert_eq!(f.tile.x - f.window.x, 8);
    assert_eq!(f.window.w - f.tile.w, 16);
    assert_eq!(f.tile.y - f.window.y, 3);
    assert_eq!(f.window.h - f.tile.h, 16);
    assert_eq!(f.dpi_scale, 1.25);
    assert_eq!(f.monitor, mid("a"));
}

#[test]
fn a_glass_tile_frame_is_its_window() {
    let (mut c, id) = one_clock(1.25);
    c.set_transparency(crate::settings::TransparencySlider::All, 40);
    let f = c.tile_frame(id).unwrap();
    assert_eq!(f.tile, f.window);
}

#[test]
fn an_unknown_tile_has_no_frame() {
    let (c, _) = one_clock(1.0);
    assert_eq!(c.tile_frame(InstanceId(99)), None);
}

#[test]
fn the_gallery_rises_from_the_reported_plate() {
    let mut c = plain();
    c.set_dock_plate(
        &mid("a"),
        Some(Rect {
            x: 800,
            y: 930,
            w: 320,
            h: 60,
        }),
    );
    let a = c.gallery_anchor(&mid("a"));
    assert_eq!((a.center_x, a.bottom), (960, 930));
    assert_eq!(
        a.work,
        Rect {
            x: 0,
            y: 0,
            w: 1920,
            h: 1000
        }
    );
    assert_eq!(a.dpi_scale, 1.0);
}

#[test]
fn without_a_plate_the_gallery_rises_from_the_dock_strip() {
    let c = plain();
    let rect = c.dock_layouts()[0].rect;
    let a = c.gallery_anchor(&mid("a"));
    assert_eq!(a.bottom, rect.y);
    assert_eq!(a.center_x, rect.x + rect.w / 2);
}

#[test]
fn a_hidden_dock_sends_the_gallery_to_the_bottom_of_the_work_area() {
    let mut c = plain();
    c.set_dock_hide(DockHide::Always);
    let a = c.gallery_anchor(&mid("a"));
    assert_eq!((a.center_x, a.bottom), (960, 1000));
}

#[test]
fn a_screen_without_a_dock_uses_its_work_area() {
    let mut b: MonitorInfo = monitor("b", 1920, 1000, 1.0, false);
    b.bounds.x = 1920;
    b.work.x = 1920;
    let c = core_with(vec![monitor("a", 1920, 1000, 1.0, true), b]);
    let a = c.gallery_anchor(&mid("b"));
    assert_eq!((a.center_x, a.bottom), (2880, 1000));
    assert_eq!(a.monitor, mid("b"));
}

#[test]
fn an_unknown_screen_anchors_on_the_primary() {
    let c = plain();
    let a = c.gallery_anchor(&mid("gone"));
    assert_eq!(a.monitor, mid("a"));
    assert_eq!(a, c.gallery_anchor(&mid("a")));
}
