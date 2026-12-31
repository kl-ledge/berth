use super::*;
use crate::layout::{Rect, WidgetKind};
use crate::settings::{Surface, TransparencyMode, TransparencySlider};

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

/// 2 columns x 1 row at 100 %: pitch 156x164. The dock's 68 px strip at the bottom
/// leaves a 400 x 200 free zone for the grid.
fn tiny() -> MonitorInfo {
    monitor("a", 400, 268, 1.0, true)
}

pub(super) fn core_with(monitors: Vec<MonitorInfo>) -> Core {
    Core::new(Settings::default(), monitors, "0.1.0")
}

pub(super) fn cell(col: u16, row: u16) -> Cell {
    Cell { col, row }
}

pub(super) fn cell_of(core: &Core, id: InstanceId) -> Cell {
    core.settings()
        .instances
        .iter()
        .find(|i| i.id == id)
        .unwrap()
        .cell
}

#[test]
fn update_state_reaches_the_snapshot() {
    let mut core = core_with(vec![monitor("a", 1920, 1000, 1.0, true)]);
    assert_eq!(core.snapshot().update, crate::update::UpdateView::Idle);
    let ready = crate::update::UpdateView::Ready {
        version: "0.3.0".into(),
    };
    core.set_update(ready.clone());
    assert_eq!(core.snapshot().update, ready);
    assert_eq!(core.update(), &ready);
}

#[test]
fn an_update_check_begins_once_at_a_time() {
    use crate::update::UpdateView;
    let mut core = core_with(vec![monitor("a", 1920, 1000, 1.0, true)]);
    assert!(core.begin_update_check());
    assert_eq!(core.update(), &UpdateView::Checking);
    assert!(!core.begin_update_check());
    core.set_update(UpdateView::UpToDate);
    assert!(core.begin_update_check());
    let ready = UpdateView::Ready {
        version: "0.3.0".into(),
    };
    core.set_update(ready.clone());
    assert!(!core.begin_update_check());
    assert_eq!(core.update(), &ready);
}

#[test]
fn search_hotkey_setting_and_state_reach_the_snapshot() {
    let mut core = core_with(vec![monitor("a", 1920, 1000, 1.0, true)]);
    assert_eq!(core.snapshot().search.hotkey, HotkeyState::Off);
    core.set_search_hotkey(false);
    core.set_hotkey_state(HotkeyState::Taken);
    let snap = core.snapshot();
    assert!(!snap.settings.search_hotkey);
    assert_eq!(snap.search.hotkey, HotkeyState::Taken);
}

#[test]
fn add_places_at_first_free_cell_on_primary() {
    let mut c = core_with(vec![
        monitor("b", 1920, 1000, 1.0, false),
        monitor("a", 1920, 1000, 1.0, true),
    ]);
    let id = c
        .add(WidgetKind::from_static("clock"), Size::SMALL, None)
        .unwrap();
    let i = &c.settings().instances[0];
    assert_eq!(
        (i.id, i.monitor.clone(), i.cell),
        (id, mid("a"), cell(0, 0))
    );
}

#[test]
fn add_same_kind_twice_gives_two_ids() {
    let mut c = core_with(vec![monitor("a", 1920, 1000, 1.0, true)]);
    let a = c
        .add(WidgetKind::from_static("clock"), Size::SMALL, None)
        .unwrap();
    let b = c
        .add(WidgetKind::from_static("clock"), Size::SMALL, None)
        .unwrap();
    assert_ne!(a, b);
    assert_eq!(cell_of(&c, b), cell(1, 0));
}

#[test]
fn add_is_refused_when_grid_full() {
    let mut c = core_with(vec![tiny()]);
    c.add(WidgetKind::from_static("clock"), Size::SMALL, None)
        .unwrap();
    c.add(WidgetKind::from_static("clock"), Size::SMALL, None)
        .unwrap();
    assert_eq!(
        c.add(WidgetKind::from_static("clock"), Size::SMALL, None),
        Err(Refusal::NoRoom)
    );
    assert_eq!(c.settings().instances.len(), 2);
    assert_eq!(c.settings().next_id, 3);
}

#[test]
fn drop_at_snaps_and_avoids_occupied_cells() {
    let mut c = core_with(vec![monitor("a", 1920, 1000, 1.0, true)]);
    let a = c
        .add(WidgetKind::from_static("clock"), Size::SMALL, None)
        .unwrap();
    let b = c
        .add(WidgetKind::from_static("clock"), Size::SMALL, None)
        .unwrap();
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
    let a = c
        .add(WidgetKind::from_static("clock"), Size::SMALL, None)
        .unwrap();
    c.drop_at(a, &mid("b"), (24 + 156, 12)).unwrap();
    let i = &c.settings().instances[0];
    assert_eq!((i.monitor.clone(), i.cell), (mid("b"), cell(1, 0)));
}

#[test]
fn drop_at_unknown_monitor_means_primary() {
    let mut c = core_with(vec![monitor("a", 1920, 1000, 1.0, true)]);
    let a = c
        .add(WidgetKind::from_static("clock"), Size::SMALL, None)
        .unwrap();
    c.drop_at(a, &mid("nope"), (24 + 156, 12)).unwrap();
    assert_eq!(c.settings().instances[0].monitor, mid("a"));
}

#[test]
fn drop_at_pins_nearest_rounding_on_trial_grid() {
    let mut c = core_with(vec![monitor("a", 3840, 2025, 1.25, true)]);
    let a = c
        .add(WidgetKind::from_static("clock"), Size::SMALL, None)
        .unwrap();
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
    let a = c
        .add(WidgetKind::from_static("clock"), Size::SMALL, None)
        .unwrap();
    // At 1.25 the margin is (8, 3): window x 314 puts the tile at 322, x 315 at 323.
    assert_eq!(
        c.drop_window_at(a, &mid("a"), (314, 7)).unwrap(),
        cell(1, 0)
    );
    assert_eq!(
        c.drop_window_at(a, &mid("a"), (315, 7)).unwrap(),
        cell(2, 0)
    );
    // At 1.5 the margin is (9, 3); origin (36, 18), pitch (234, 246).
    let got = c.drop_window_at(a, &mid("p"), (36 + 2 * 234 - 9, 18 + 3 * 246 - 3));
    assert_eq!(got.unwrap(), cell(2, 3));
    assert_eq!(c.settings().instances[0].monitor, mid("p"));
}

#[test]
fn drop_window_at_adds_no_margin_under_a_glass_surface() {
    let mut c = core_with(vec![monitor("a", 3840, 2025, 1.25, true)]);
    let a = c
        .add(WidgetKind::from_static("clock"), Size::SMALL, None)
        .unwrap();
    c.set_transparency(TransparencySlider::All, 60);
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
fn transparency_crossing_zero_changes_the_windows_not_the_cells() {
    let mut c = core_with(vec![monitor("a", 3840, 2025, 1.25, true)]);
    c.add(WidgetKind::from_static("clock"), Size::SMALL, None)
        .unwrap();
    let opaque = c.placed()[0].clone();
    c.set_transparency(TransparencySlider::All, 1);
    let glass = c.placed()[0].clone();
    assert_eq!(glass.cell, opaque.cell);
    assert_eq!(
        (glass.window.x, glass.window.w),
        (opaque.window.x + 8, opaque.window.w - 16)
    );
}

#[test]
fn a_bare_tile_keeps_the_opaque_margin() {
    let mut c = core_with(vec![monitor("a", 3840, 2025, 1.25, true)]);
    let a = c
        .add(WidgetKind::from_static("clock"), Size::SMALL, None)
        .unwrap();
    let opaque = c.placed();
    c.set_transparency_mode(TransparencyMode::Separate);
    c.set_transparency(TransparencySlider::Windows, 60);
    c.set_transparency(TransparencySlider::Widgets, 100);
    assert_eq!(c.placed(), opaque);
    // As at slider 0: the opaque window starts left of and above its card.
    let windows = [(315, 7), (322, 55)];
    let bare = windows.map(|at| c.drop_window_at(a, &mid("a"), at).unwrap());
    c.set_transparency_mode(TransparencyMode::Together);
    let at_zero = windows.map(|at| c.drop_window_at(a, &mid("a"), at).unwrap());
    assert_eq!(bare, at_zero);
}

#[test]
fn drop_window_at_unknown_monitor_uses_the_primary_margin() {
    let mut c = core_with(vec![monitor("a", 3840, 2025, 1.25, true)]);
    let a = c
        .add(WidgetKind::from_static("clock"), Size::SMALL, None)
        .unwrap();
    assert_eq!(
        c.drop_window_at(a, &mid("gone"), (315, 7)).unwrap(),
        cell(2, 0)
    );
}

#[test]
fn resize_keeps_cell_when_it_fits() {
    let mut c = core_with(vec![monitor("a", 1920, 1000, 1.0, true)]);
    let a = c
        .add(WidgetKind::from_static("clock"), Size::SMALL, None)
        .unwrap();
    c.resize(a, Size::LARGE).unwrap();
    assert_eq!(
        (c.settings().instances[0].size, cell_of(&c, a)),
        (Size::LARGE, cell(0, 0))
    );
}

#[test]
fn resize_moves_to_nearest_free_cell_otherwise() {
    let mut c = core_with(vec![monitor("a", 1920, 1000, 1.0, true)]);
    let a = c
        .add(WidgetKind::from_static("clock"), Size::SMALL, None)
        .unwrap();
    c.add(WidgetKind::from_static("clock"), Size::SMALL, None)
        .unwrap();
    c.resize(a, Size::WIDE).unwrap();
    assert_eq!(cell_of(&c, a), cell(0, 1));
}

#[test]
fn resize_without_room_is_refused_and_changes_nothing() {
    let mut c = core_with(vec![tiny()]);
    let a = c
        .add(WidgetKind::from_static("clock"), Size::SMALL, None)
        .unwrap();
    let before = c.settings().clone();
    assert_eq!(c.resize(a, Size::LARGE), Err(Refusal::NoRoom));
    assert_eq!(c.settings(), &before);
}

#[test]
fn locked_refuses_move_resize_remove_but_not_add() {
    let mut c = core_with(vec![monitor("a", 1920, 1000, 1.0, true)]);
    let a = c
        .add(WidgetKind::from_static("clock"), Size::SMALL, None)
        .unwrap();
    c.set_locked(true);
    assert_eq!(c.remove(a), Err(Refusal::Locked));
    assert_eq!(c.resize(a, Size::WIDE), Err(Refusal::Locked));
    assert_eq!(c.drop_at(a, &mid("a"), (0, 0)), Err(Refusal::Locked));
    assert!(c
        .add(WidgetKind::from_static("weather"), Size::SMALL, None)
        .is_ok());
}

#[test]
fn unknown_instance_is_refused() {
    let mut c = core_with(vec![tiny()]);
    assert_eq!(c.remove(InstanceId(9)), Err(Refusal::UnknownInstance));
    assert_eq!(
        c.resize(InstanceId(9), Size::WIDE),
        Err(Refusal::UnknownInstance)
    );
}

#[test]
fn remove_deletes_the_instance() {
    let mut c = core_with(vec![tiny()]);
    let a = c
        .add(WidgetKind::from_static("clock"), Size::SMALL, None)
        .unwrap();
    c.remove(a).unwrap();
    assert!(c.settings().instances.is_empty());
}

#[test]
fn can_grow_lists_only_sizes_with_room() {
    let mut c = core_with(vec![tiny()]);
    let a = c
        .add(WidgetKind::from_static("clock"), Size::SMALL, None)
        .unwrap();
    // 2 x 1 grid: Large never fits, Wide does.
    assert_eq!(
        c.snapshot().tiles[0].can_grow,
        vec![Size::SMALL, Size::WIDE]
    );
    c.add(WidgetKind::from_static("clock"), Size::SMALL, None)
        .unwrap();
    let tiles = c.snapshot().tiles;
    assert_eq!(tiles[0].id, a);
    assert_eq!(tiles[0].can_grow, vec![Size::SMALL]);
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

#[test]
fn tiles_stay_above_the_dock_when_the_work_area_reaches_the_bottom() {
    use crate::placement::fixtures::{primary, DOCK};
    // Work (0, 40, 3840, 2120): the dock reserves nothing, its strip starts at y 2075.
    let mut c = core_with(vec![primary()]);
    while c
        .add(WidgetKind::from_static("clock"), Size::SMALL, None)
        .is_ok()
    {}
    let placed = c.placed();
    assert!(!placed.is_empty());
    let lowest = placed.iter().map(|p| p.window.y + p.window.h).max();
    assert!(
        lowest.is_some_and(|b| b <= DOCK.y),
        "lowest bottom {lowest:?}"
    );
}

#[test]
fn widget_data_shows_in_the_snapshot_and_is_kept_by_kind() {
    let mut c = core_with(vec![monitor("a", 1920, 1000, 1.0, true)]);
    let k = WidgetKind::from_static("system");
    c.set_widget_data(&k, serde_json::json!({"cpu": 12}))
        .unwrap();
    assert_eq!(c.snapshot().widgets[&k], serde_json::json!({"cpu": 12}));
    c.clear_widget_data(&k);
    assert!(c.snapshot().widgets.is_empty());
}

#[test]
fn widget_data_over_64_kib_is_refused_and_the_old_value_stays() {
    let mut c = core_with(vec![monitor("a", 1920, 1000, 1.0, true)]);
    let k = WidgetKind::from_static("system");
    c.set_widget_data(&k, serde_json::json!(1)).unwrap();
    let big = serde_json::json!("x".repeat(WIDGET_DATA_MAX));
    assert!(matches!(
        c.set_widget_data(&k, big),
        Err(WidgetDataError::TooLarge { .. })
    ));
    assert_eq!(c.snapshot().widgets[&k], serde_json::json!(1));
}

#[test]
fn wants_follows_the_placed_instances() {
    let mut c = core_with(vec![monitor("a", 1920, 1000, 1.0, true)]);
    let k = WidgetKind::from_static("network");
    assert!(!c.wants(&k));
    let id = c.add(k.clone(), Size::SMALL, None).unwrap();
    assert!(c.wants(&k));
    c.remove(id).unwrap();
    assert!(!c.wants(&k));
}

#[test]
fn set_theme_is_published_in_the_snapshot() {
    let mut c = core_with(vec![monitor("a", 3840, 2025, 1.25, true)]);
    assert_eq!(c.snapshot().settings.theme, ThemeChoice::Auto);
    c.set_theme(ThemeChoice::Dark);
    assert_eq!(c.snapshot().settings.theme, ThemeChoice::Dark);
}

#[test]
fn set_accent_custom_rejects_bad_hex() {
    let mut c = core_with(vec![monitor("a", 3840, 2025, 1.25, true)]);
    assert!(c.set_accent_custom("#12ab9").is_err());
    assert!(c.set_accent_custom("blue").is_err());
    assert_eq!(c.snapshot().settings.accent_custom, "#d6543d");
    assert!(c.set_accent_custom("#12AB9f").is_ok());
    assert_eq!(c.snapshot().settings.accent_custom, "#12ab9f");
}

#[test]
fn the_common_transparency_is_clamped_and_worn_by_every_part() {
    let mut c = core_with(vec![monitor("a", 3840, 2025, 1.25, true)]);
    let before = c.snapshot().settings;
    assert_eq!((before.worn.windows, before.glass_pct), (0, 0));
    assert_eq!(before.surface, Surface::Opaque);
    c.set_transparency(TransparencySlider::All, 40);
    let s = c.snapshot().settings;
    let worn = s.worn;
    assert_eq!(
        [worn.topbar, worn.widgets, worn.dock, worn.windows],
        [40; 4]
    );
    assert_eq!((s.transparency.all, s.glass_pct), (40, 40));
    assert_eq!(s.surface, Surface::Translucent);
    c.set_transparency(TransparencySlider::All, 500);
    assert_eq!(c.snapshot().settings.transparency.all, 100);
}

#[test]
fn a_part_of_its_own_reaches_the_snapshot_and_is_bare_at_100() {
    let mut c = core_with(vec![monitor("a", 3840, 2025, 1.25, true)]);
    c.set_transparency(TransparencySlider::Dock, 100);
    assert_eq!(c.snapshot().settings.worn.dock, 0);
    c.set_transparency_mode(TransparencyMode::Separate);
    c.set_transparency(TransparencySlider::Topbar, 95);
    let s = c.snapshot().settings;
    assert_eq!((s.worn.dock, s.worn.topbar, s.worn.widgets), (100, 95, 0));
    assert!(s.bare.dock && !s.bare.topbar && !s.bare.widgets);
    // The windows alone say what Windows blurs behind them.
    assert_eq!(s.surface, Surface::Opaque);
}

#[test]
fn set_motion_reaches_the_snapshot() {
    use crate::settings::Motion;
    let mut c = core_with(vec![monitor("a", 3840, 2025, 1.25, true)]);
    assert_eq!(c.snapshot().settings.motion, Motion::System);
    c.set_motion(Motion::Reduced);
    assert_eq!(c.snapshot().settings.motion, Motion::Reduced);
    c.set_motion(Motion::None);
    assert_eq!(c.snapshot().settings.motion, Motion::None);
}

#[test]
fn the_snapshot_resolves_the_accent_again_when_its_inputs_change() {
    use crate::appearance::accent::{AccentChoice, Rgb};
    let mut c = core_with(vec![monitor("a", 3840, 2025, 1.25, true)]);
    let coral = c.snapshot().appearance.accent;
    assert_eq!(coral.light.accent, "#d6543d");
    c.set_accent(AccentChoice::Sage);
    let sage = c.snapshot().appearance.accent;
    assert_ne!(sage, coral);
    assert_eq!(c.snapshot().settings.accent, AccentChoice::Sage);
    c.set_accent(AccentChoice::Custom);
    c.set_accent_custom("#2040c0").unwrap();
    assert_ne!(c.snapshot().appearance.accent, sage);
    // Windows: the palette read by the shell reaches the snapshot.
    c.set_accent(AccentChoice::Windows);
    let before = c.snapshot().appearance.accent;
    c.set_system_accent(Some([Rgb(0, 120, 212); 8]));
    assert_ne!(c.snapshot().appearance.accent, before);
}

#[test]
fn the_snapshot_carries_the_windows_accent_whatever_the_choice() {
    use crate::appearance::accent::{AccentChoice, Rgb};
    let mut c = core_with(vec![monitor("a", 3840, 2025, 1.25, true)]);
    // Nothing read from Windows: the page shows its own fallback.
    assert_eq!(c.snapshot().appearance.system_accent, None);
    // The bench's red palette (`AccentPalette`, 2026-12-16), with Corail chosen: the
    // Windows swatch shows the shade the light theme would wear.
    let red = [
        Rgb(0xfa, 0xa6, 0x83),
        Rgb(0xf3, 0x80, 0x64),
        Rgb(0xe7, 0x3d, 0x2e),
        Rgb(0xe2, 0x24, 0x1a),
        Rgb(0xc2, 0x1c, 0x14),
        Rgb(0x9a, 0x12, 0x0d),
        Rgb(0x6b, 0x06, 0x05),
        Rgb(0, 0, 0),
    ];
    c.set_system_accent(Some(red));
    assert_eq!(c.snapshot().settings.accent, AccentChoice::Coral);
    let shown = c.snapshot().appearance.system_accent.unwrap();
    // Both themes: Dark1 for light, Light2 for dark (the dark one is not coral's #f27a63).
    assert_eq!(
        (shown.light.as_str(), shown.dark.as_str()),
        ("#c21c14", "#f38064")
    );
    c.set_accent(AccentChoice::Windows);
    let snapshot = c.snapshot();
    let worn = snapshot.appearance.accent;
    assert_eq!(
        snapshot.appearance.system_accent,
        Some(crate::snapshot::SystemAccent {
            light: worn.light.accent,
            dark: worn.dark.accent,
        })
    );
}
