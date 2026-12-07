use super::tests::{core_with, monitor};
use super::*;
use crate::dock::{AppKey, DockEntry, DockItemView, RunningApp};

fn key(k: &str) -> AppKey {
    AppKey(k.into())
}

fn entry(k: &str) -> DockEntry {
    DockEntry::App {
        key: key(k),
        name: k.to_uppercase(),
        target: format!("C:\\{k}.exe"),
    }
}

const SEP: DockEntry = DockEntry::Separator;

fn open(k: &str) -> RunningApp {
    RunningApp {
        key: key(k),
        name: k.to_uppercase(),
        target: format!("C:\\{k}.exe"),
        icon_id: None,
        windows: 1,
    }
}

/// A core whose dock holds `dock` and whose running apps are `running`.
fn core(dock: Vec<DockEntry>, running: &[&str]) -> Core {
    let mut c = core_with(vec![monitor("a", 1920, 1080, 1.0, true)]);
    c.settings.dock = dock;
    c.set_running(running.iter().map(|k| open(k)).collect());
    c
}

fn dock(c: &Core) -> &[DockEntry] {
    &c.settings().dock
}

/// The keys shown by the dock view, in order; `|` for a separator.
fn shown(c: &Core) -> Vec<String> {
    c.snapshot()
        .dock
        .items
        .iter()
        .map(|i| match i {
            DockItemView::App { key, .. } => key.0.clone(),
            DockItemView::Separator { .. } => "|".into(),
        })
        .collect()
}

#[test]
fn running_apps_keep_their_first_seen_order() {
    let mut c = core(vec![], &["c", "d"]);
    c.set_running(vec![open("d"), open("e"), open("c")]);
    assert_eq!(shown(&c), ["c", "d", "e"]);
    c.set_running(vec![open("e")]);
    assert_eq!(shown(&c), ["e"]);
}

#[test]
fn running_apps_keep_one_entry_per_key() {
    let mut c = core(vec![], &["c", "d", "c"]);
    assert_eq!(shown(&c), ["c", "d"]);
    c.set_running(vec![open("d"), open("e"), open("d"), open("c")]);
    assert_eq!(shown(&c), ["c", "d", "e"]);
}

#[test]
fn pinning_a_running_app_appends_it() {
    let mut c = core(vec![entry("a")], &["c"]);
    assert_eq!(c.dock_pin(&key("c"), true), Ok(()));
    assert_eq!(dock(&c), [entry("a"), entry("c")]);
    assert_eq!(c.dock_pin(&key("c"), true), Ok(()));
    assert_eq!(dock(&c), [entry("a"), entry("c")]);
}

#[test]
fn pinning_an_unknown_app_is_refused() {
    let mut c = core(vec![entry("a")], &[]);
    assert_eq!(c.dock_pin(&key("z"), true), Err(Refusal::UnknownApp));
    assert_eq!(dock(&c), [entry("a")]);
}

#[test]
fn unpinning_removes_the_separator_after_it() {
    let mut c = core(vec![entry("a"), SEP, entry("b")], &[]);
    assert_eq!(c.dock_pin(&key("a"), false), Ok(()));
    assert_eq!(dock(&c), [entry("b")]);

    let mut c = core(vec![entry("x"), entry("a"), SEP, entry("b")], &[]);
    c.dock_pin(&key("a"), false).unwrap();
    assert_eq!(dock(&c), [entry("x"), entry("b")]);
}

#[test]
fn unpinning_forgets_the_pinned_icon() {
    let mut c = core(vec![entry("a")], &[]);
    c.set_pinned_icon(key("a"), Some("i-a".into()));
    c.dock_pin(&key("a"), false).unwrap();
    c.set_running(vec![open("a")]);
    c.dock_pin(&key("a"), true).unwrap();
    c.set_running(vec![]);
    let icon = match &c.snapshot().dock.items[0] {
        DockItemView::App { icon_id, .. } => icon_id.clone(),
        other => panic!("unexpected {other:?}"),
    };
    assert_eq!(icon, None);
}

#[test]
fn separator_is_added_and_removed_after_a_pinned_app() {
    let mut c = core(vec![entry("a"), entry("b")], &[]);
    c.dock_separator(&key("a"), true).unwrap();
    c.dock_separator(&key("a"), true).unwrap();
    assert_eq!(dock(&c), [entry("a"), SEP, entry("b")]);
    c.dock_separator(&key("a"), false).unwrap();
    assert_eq!(dock(&c), [entry("a"), entry("b")]);
    assert_eq!(c.dock_separator(&key("z"), true), Err(Refusal::UnknownApp));
}

#[test]
fn move_reorders_and_carries_the_separator() {
    let mut c = core(vec![entry("a"), SEP, entry("b"), entry("c")], &[]);
    assert_eq!(c.dock_move(&key("a"), 2), Ok(()));
    assert_eq!(dock(&c), [entry("b"), entry("c"), entry("a")]);

    let mut c = core(vec![entry("a"), SEP, entry("b"), entry("c")], &[]);
    c.dock_move(&key("a"), 1).unwrap();
    assert_eq!(dock(&c), [entry("b"), entry("a"), SEP, entry("c")]);

    let mut c = core(vec![entry("a"), entry("b")], &[]);
    c.dock_move(&key("b"), 0).unwrap();
    assert_eq!(dock(&c), [entry("b"), entry("a")]);
    assert_eq!(c.dock_move(&key("z"), 0), Err(Refusal::UnknownApp));
}

#[test]
fn moving_a_running_app_pins_it_there() {
    let mut c = core(vec![entry("a"), entry("b")], &["c"]);
    assert_eq!(c.dock_move(&key("c"), 1), Ok(()));
    assert_eq!(dock(&c), [entry("a"), entry("c"), entry("b")]);
    assert_eq!(shown(&c), ["a", "c", "b"]);
}

#[test]
fn dock_target_prefers_the_pin_then_the_running_app() {
    let c = core(vec![entry("a")], &["c"]);
    assert_eq!(c.dock_target(&key("a")).as_deref(), Some("C:\\a.exe"));
    assert_eq!(c.dock_target(&key("c")).as_deref(), Some("C:\\c.exe"));
    assert_eq!(c.dock_target(&key("z")), None);
}

#[test]
fn dock_pct_snaps_to_5_and_gap_is_clamped() {
    let mut c = core(vec![], &[]);
    let pct = |c: &mut Core, v| {
        c.set_dock_pct(v);
        c.settings().dock_pct
    };
    assert_eq!(pct(&mut c, 102), 100);
    assert_eq!(pct(&mut c, 103), 105);
    assert_eq!(pct(&mut c, 200), 150);
    assert_eq!(pct(&mut c, 10), 75);
    c.set_dock_gap(2);
    assert_eq!(c.settings().dock_gap, 4);
    c.set_dock_gap(30);
    assert_eq!(c.settings().dock_gap, 24);
    c.set_dock_gap(16);
    assert_eq!(c.settings().dock_gap, 16);
    c.set_dock_magnify(false);
    let d = c.snapshot().dock;
    assert_eq!((d.pct, d.gap, d.magnify), (75, 16, false));
    assert!(!c.snapshot().settings.dock_magnify);
}

#[test]
fn pinned_icon_shows_while_closed() {
    let mut c = core(vec![entry("a")], &[]);
    c.set_pinned_icon(key("a"), Some("i-a".into()));
    let icon = |c: &Core| match &c.snapshot().dock.items[0] {
        DockItemView::App { icon_id, .. } => icon_id.clone(),
        other => panic!("unexpected {other:?}"),
    };
    assert_eq!(icon(&c), Some("i-a".into()));
    c.set_running(vec![RunningApp {
        icon_id: Some("live-a".into()),
        ..open("a")
    }]);
    assert_eq!(icon(&c), Some("live-a".into()));
    c.set_pinned_icon(key("a"), None);
    c.set_running(vec![]);
    assert_eq!(icon(&c), None);
}

#[test]
fn active_key_flags_the_app_in_front() {
    let mut c = core(vec![entry("a")], &["c"]);
    c.set_active_key(Some(key("c")));
    let active: Vec<bool> = c
        .snapshot()
        .dock
        .items
        .iter()
        .filter_map(|i| match i {
            DockItemView::App { active, .. } => Some(*active),
            DockItemView::Separator { .. } => None,
        })
        .collect();
    assert_eq!(active, [false, true]);
}

#[test]
fn a_loaded_dock_is_normalized() {
    let s = Settings {
        dock: vec![SEP, entry("a"), SEP, SEP],
        ..Settings::default()
    };
    let c = Core::new(s, vec![monitor("a", 1920, 1080, 1.0, true)], "0.1.0");
    assert_eq!(dock(&c), [entry("a")]);
}

#[test]
fn fullscreen_primary_hides_the_dock() {
    use crate::bar::{Observation, WindowId};
    use crate::layout::MonitorId;
    let mut c = core(vec![entry("a")], &[]);
    let p = c.dock_layout();
    assert!(p.visible);
    assert_eq!(p.monitor, MonitorId("a".into()));
    assert_eq!(p.reserve.h, 68);
    c.observe_window(Observation {
        window: WindowId(1),
        covers: Some(MonitorId("a".into())),
        maximized_on: None,
    });
    assert!(!c.dock_layout().visible);
    c.set_fullscreen_hides_bar(false);
    assert!(c.dock_layout().visible);
}

/// A core on the bench's two screens, the primary at 125 % with its work area reaching
/// the bottom (the dock no longer reserves its strip).
fn bench() -> Core {
    use crate::placement::fixtures::{portrait, primary};
    core_with(vec![primary(), portrait()])
}

/// What the shell reports when the window in front is maximized on `on`.
fn maximized(c: &mut Core, on: Option<&str>) {
    use crate::bar::{Observation, WindowId};
    use crate::layout::MonitorId;
    c.observe_window(Observation {
        window: WindowId(7),
        covers: None,
        maximized_on: on.map(|m| MonitorId(m.into())),
    });
}

#[test]
fn dock_hides_while_a_maximized_window_leads_its_screen() {
    let mut c = bench();
    assert!(c.dock_layout().visible);
    assert_eq!(c.dock_reveal(), None);
    maximized(&mut c, Some("primary"));
    assert!(!c.dock_layout().visible);
    assert_eq!(c.dock_reveal(), Some(false));
    assert!(c.set_dock_revealed(true));
    assert!(!c.set_dock_revealed(true));
    assert!(c.dock_layout().visible);
    // Still revealed once the window is no longer maximized: watched until it ends.
    maximized(&mut c, None);
    assert_eq!(c.dock_reveal(), Some(true));
    assert!(c.set_dock_revealed(false));
    assert_eq!(c.dock_reveal(), None);
    maximized(&mut c, Some("primary"));
    assert!(!c.dock_layout().visible);
    maximized(&mut c, None);
    assert!(c.dock_layout().visible);
}

#[test]
fn a_window_maximized_on_another_screen_keeps_the_dock() {
    let mut c = bench();
    maximized(&mut c, Some("portrait"));
    assert!(c.dock_layout().visible);
    assert_eq!(c.dock_reveal(), None);
}

#[test]
fn dock_strip_follows_dock_pct_even_while_hidden() {
    use crate::dock::dock_reserve;
    use crate::layout::Rect;
    use crate::placement::fixtures::{primary, DOCK};
    let mut c = bench();
    assert_eq!(c.dock_strip(), Some(DOCK));
    assert_eq!(c.dock_strip(), Some(dock_reserve(&primary(), 100)));
    c.set_dock_pct(150);
    let wide = dock_reserve(&primary(), 150);
    assert_eq!(
        wide,
        Rect {
            x: 0,
            y: 2055,
            w: 3840,
            h: 105
        }
    );
    assert_eq!(c.dock_strip(), Some(wide));
    maximized(&mut c, Some("primary"));
    assert!(!c.dock_layout().visible);
    assert_eq!(c.dock_strip(), Some(wide));
}
