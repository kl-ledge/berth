use super::tests::{core_with, mid, monitor};
use super::*;
use crate::appearance::accent::Rgb;
use crate::bar::{
    BarPanelView, Brightness, MonitorBrightness, NetworkView, Observation, PanelTarget, StatusView,
    Toggle, TrayIcon, TrayKey, WindowId,
};
use crate::layout::WidgetKind;
use crate::snapshot::ActiveApp;

fn two_monitors() -> Core {
    core_with(vec![
        monitor("a", 3840, 2160, 1.25, true),
        monitor("b", 2160, 3840, 1.5, false),
    ])
}

fn fullscreen_on(c: &mut Core, window: isize, m: &str) {
    c.observe_window(Observation {
        window: WindowId(window),
        covers: Some(mid(m)),
        maximized_on: None,
    });
}

fn icon(key: &str) -> TrayIcon {
    TrayIcon {
        key: TrayKey(key.into()),
        tip: key.into(),
        name: key.into(),
        image_id: None,
    }
}

fn key(k: &str) -> TrayKey {
    TrayKey(k.into())
}

#[test]
fn bar_layout_has_one_bar_per_monitor_at_its_scale() {
    let bars = two_monitors().bar_layout();
    let got: Vec<_> = bars
        .iter()
        .map(|b| (b.monitor.clone(), b.rect.h, b.visible))
        .collect();
    assert_eq!(got, [(mid("a"), 40, true), (mid("b"), 48, true)]);
}

#[test]
fn fullscreen_hides_only_that_monitors_bar() {
    let mut c = two_monitors();
    fullscreen_on(&mut c, 1, "b");
    let visible: Vec<_> = c.bar_layout().iter().map(|b| b.visible).collect();
    assert_eq!(visible, [true, false]);
}

#[test]
fn fullscreen_does_not_hide_when_the_setting_is_off() {
    let mut c = two_monitors();
    c.set_fullscreen_hides_bar(false);
    fullscreen_on(&mut c, 1, "b");
    assert!(c.bar_layout().iter().all(|b| b.visible));
}

#[test]
fn removing_a_monitor_forgets_its_fullscreen_window() {
    let mut c = two_monitors();
    fullscreen_on(&mut c, 1, "b");
    c.set_monitors(vec![monitor("a", 3840, 2160, 1.25, true)]);
    c.set_monitors(vec![
        monitor("a", 3840, 2160, 1.25, true),
        monitor("b", 2160, 3840, 1.5, false),
    ]);
    assert!(c.bar_layout().iter().all(|b| b.visible));
}

#[test]
fn an_open_panel_leaves_the_bar_layout_alone() {
    // The panels have a window of their own: no bar grows under them.
    let mut c = two_monitors();
    let before = c.bar_layout();
    c.set_bar_panel(Some(BarPanelView {
        monitor: before[0].monitor.clone(),
        target: PanelTarget::Control,
    }));
    assert_eq!(c.bar_layout(), before);
}

#[test]
fn bar_pct_changes_every_bar_height() {
    let mut c = two_monitors();
    c.set_bar_pct(150);
    let heights: Vec<_> = c.bar_layout().iter().map(|b| b.rect.h).collect();
    assert_eq!(heights, [60, 72]);
    c.set_bar_pct(500);
    assert_eq!(c.settings().bar_pct, 150);
    c.set_bar_pct(1);
    assert_eq!(c.settings().bar_pct, 75);
}

#[test]
fn pin_then_hide_moves_an_icon_between_lists() {
    let mut c = two_monitors();
    c.set_tray(vec![icon("a"), icon("b")]);
    c.pin_tray(&key("b"), true);
    let tray = c.snapshot().bar.tray;
    assert_eq!(
        (tray.pinned, tray.hidden),
        (vec![icon("b")], vec![icon("a")])
    );
    c.pin_tray(&key("b"), false);
    let tray = c.snapshot().bar.tray;
    assert_eq!(
        (tray.pinned, tray.hidden),
        (vec![], vec![icon("a"), icon("b")])
    );
}

#[test]
fn pinning_twice_keeps_one_entry() {
    let mut c = two_monitors();
    c.pin_tray(&key("a"), true);
    c.pin_tray(&key("b"), true);
    c.pin_tray(&key("a"), true);
    assert_eq!(c.settings().tray_pinned, [key("a"), key("b")]);
}

#[test]
fn pinning_works_while_the_layout_is_locked() {
    let mut c = two_monitors();
    c.set_locked(true);
    c.pin_tray(&key("a"), true);
    assert_eq!(c.settings().tray_pinned, [key("a")]);
    c.pin_tray(&key("a"), false);
    assert!(c.settings().tray_pinned.is_empty());
}

#[test]
fn snapshot_carries_active_app_tray_and_status() {
    let mut c = two_monitors();
    assert_eq!(c.snapshot().bar.status.network, NetworkView::Unknown);
    let app = ActiveApp {
        name: "Code".into(),
        icon_id: Some("i1".into()),
        start_menu: false,
    };
    let status = StatusView {
        volume: None,
        network: NetworkView::Wired,
        battery: None,
        outputs: vec![],
        bluetooth: Toggle::On,
        dark_mode: Some(false),
        dnd: Some(true),
    };
    c.set_active_app(Some(app.clone()));
    c.set_tray(vec![icon("a")]);
    c.set_status(status.clone());
    let bar = c.snapshot().bar;
    // The views' guard refuses a snapshot whose key is spelled otherwise.
    assert_eq!(
        serde_json::to_string(&app).unwrap(),
        r#"{"name":"Code","iconId":"i1","startMenu":false}"#
    );
    assert_eq!(bar.app, Some(app));
    assert_eq!(bar.tray.hidden, [icon("a")]);
    assert_eq!(bar.status, status);
    c.set_active_app(None);
    assert_eq!(c.snapshot().bar.app, None);
}

#[test]
fn set_bar_pct_snaps_to_steps_of_5() {
    let mut c = two_monitors();
    for (given, want) in [
        (77, 75),
        (78, 80),
        (152, 150),
        (10, 75),
        (100, 100),
        (103, 105),
    ] {
        c.set_bar_pct(given);
        assert_eq!(c.settings().bar_pct, want, "given {given}");
    }
}

fn brightness_of(c: &Core) -> Vec<(MonitorId, Brightness)> {
    c.snapshot()
        .bar
        .brightness
        .into_iter()
        .map(|b| (b.monitor, b.brightness))
        .collect()
}

#[test]
fn brightness_starts_reading_for_each_monitor() {
    let c = two_monitors();
    assert_eq!(
        brightness_of(&c),
        [
            (mid("a"), Brightness::Reading),
            (mid("b"), Brightness::Reading)
        ]
    );
}

#[test]
fn set_brightness_updates_one_monitor_and_ignores_unknown_ones() {
    let mut c = two_monitors();
    c.set_brightness(&mid("b"), Brightness::Level { percent: 40 });
    c.set_brightness(&mid("zzz"), Brightness::Unsupported);
    assert_eq!(
        brightness_of(&c),
        [
            (mid("a"), Brightness::Reading),
            (mid("b"), Brightness::Level { percent: 40 })
        ]
    );
}

#[test]
fn brightness_of_a_monitor_that_left_is_dropped_and_returns_as_reading() {
    let mut c = two_monitors();
    c.set_brightness(&mid("b"), Brightness::Level { percent: 40 });
    c.set_monitors(vec![monitor("a", 3840, 2160, 1.25, true)]);
    assert_eq!(brightness_of(&c), [(mid("a"), Brightness::Reading)]);
    c.set_monitors(vec![
        monitor("a", 3840, 2160, 1.25, true),
        monitor("b", 2160, 3840, 1.5, false),
    ]);
    assert_eq!(brightness_of(&c)[1], (mid("b"), Brightness::Reading));
}

#[test]
fn brightness_serializes_with_a_kind_tag() {
    let json = serde_json::to_value(MonitorBrightness {
        monitor: mid("a"),
        brightness: Brightness::Level { percent: 40 },
    })
    .unwrap();
    assert_eq!(
        json,
        serde_json::json!({"monitor": "a", "brightness": {"kind": "level", "percent": 40}})
    );
    let json = serde_json::to_value(Brightness::Reading).unwrap();
    assert_eq!(json, serde_json::json!({"kind": "reading"}));
}

#[test]
fn bar_widgets_keep_their_order_in_the_snapshot() {
    let mut c = two_monitors();
    let kinds = ["music", "aircraft", "system", "network"].map(WidgetKind::from_static);
    c.set_bar_widgets(kinds.to_vec());
    assert_eq!(c.snapshot().settings.bar_widgets, kinds.to_vec());
}

#[test]
fn bar_widgets_drop_repeats() {
    let mut c = two_monitors();
    let music = WidgetKind::from_static("music");
    c.set_bar_widgets(vec![music.clone(), music.clone()]);
    assert_eq!(c.snapshot().settings.bar_widgets, vec![music]);
}

#[test]
fn a_bar_widget_is_wanted_without_any_tile() {
    let mut c = two_monitors();
    let network = WidgetKind::from_static(crate::meters::NETWORK_KIND);
    assert!(!c.wants(&network));
    c.set_bar_widgets(vec![network.clone()]);
    assert!(c.wants(&network));
    c.set_bar_widgets(Vec::new());
    assert!(!c.wants(&network));
}

#[test]
fn the_network_watch_wants_the_network_source() {
    let mut c = two_monitors();
    let network = WidgetKind::from_static(crate::meters::NETWORK_KIND);
    assert!(!c.wants(&network));
    c.set_network_watch(true);
    assert!(c.wants(&network));
    c.set_bar_widgets(vec![network.clone()]);
    c.set_network_watch(false);
    assert!(c.wants(&network));
}

#[test]
fn bar_widgets_ignore_the_layout_lock() {
    let mut c = two_monitors();
    c.set_locked(true);
    c.set_bar_widgets(vec![WidgetKind::from_static("music")]);
    assert_eq!(c.snapshot().settings.bar_widgets.len(), 1);
}

#[test]
fn the_snapshot_tells_which_bar_panel_is_open() {
    let mut c = two_monitors();
    assert_eq!(c.snapshot().bar.panel, None);
    let open = BarPanelView {
        monitor: mid("b"),
        target: PanelTarget::AppMenu { index: 1 },
    };
    c.set_bar_panel(Some(open.clone()));
    assert_eq!(c.snapshot().bar.panel, Some(open));
    c.set_bar_panel(None);
    assert_eq!(c.snapshot().bar.panel, None);
}

#[test]
fn the_system_accent_is_kept_until_replaced() {
    let mut core = two_monitors();
    assert_eq!(core.system_accent(), None);
    let palette: [Rgb; 8] = std::array::from_fn(|i| Rgb(i as u8, 2 * i as u8, 3 * i as u8));
    core.set_system_accent(Some(palette));
    assert_eq!(core.system_accent(), Some(&palette));
    core.set_system_accent(None);
    assert_eq!(core.system_accent(), None);
}
