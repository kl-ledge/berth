//! `Core::dock_targets`: the docks a minimizing window can fly to.

use super::tests::core_with;
use crate::dock::{DockItemView, DockScope, DockScreens};
use crate::layout::{MonitorId, Rect};
use crate::placement::fixtures::{portrait, primary};

/// The primary dock's plate at rest, at 125 % (see `dock_hide_tests`).
const PLATE: Rect = Rect {
    x: 1812,
    y: 2075,
    w: 216,
    h: 73,
};

#[test]
fn dock_targets_follow_the_layouts_and_the_plates() {
    let mut c = core_with(vec![primary(), portrait()]);
    c.set_dock_screens(DockScreens::All);
    c.set_dock_plate(&MonitorId("primary".into()), Some(PLATE));
    assert!(c
        .dock_items(&DockScope::All)
        .iter()
        .any(|i| matches!(i, DockItemView::App { .. })));
    let layouts = c.dock_layouts();
    let targets = c.dock_targets();
    assert_eq!(targets.len(), 2);
    assert!(targets[0].primary && !targets[1].primary);
    assert_eq!(targets[0].monitor, primary().bounds);
    assert_eq!(targets[1].monitor, portrait().bounds);
    for (t, l) in targets.iter().zip(&layouts) {
        assert_eq!(t.shown, l.visible);
    }
    // The first app icon: the shell's left edge (plate x) plus the 16 px padding at 125 %.
    assert_eq!(targets[0].icons[0].1.x, 1812 + 20);
    // The portrait has no plate: its shell rests centred (a lone slot is 64 logical px, 96 at 150 %).
    let shell_w = 96;
    let rest_x = portrait().bounds.x + (portrait().bounds.w - shell_w) / 2;
    assert_eq!(targets[1].icons[0].1.x, rest_x + 24);
}
