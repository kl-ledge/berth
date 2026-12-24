use super::tests::{core_with, monitor};
use super::*;
use crate::dock::{AppKey, DockEntry, DockItemView, RunningApp, RunningWindow};
use crate::files::FileManager;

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
        windows: vec![RunningWindow {
            monitor: None,
            attention: false,
        }],
        prompt: false,
    }
}

/// One window asking for attention.
fn asking() -> Vec<RunningWindow> {
    vec![RunningWindow {
        monitor: None,
        attention: true,
    }]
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
    let p = c.dock_layouts().remove(0);
    assert!(p.visible);
    assert_eq!(p.monitor, MonitorId("a".into()));
    assert_eq!(p.reserve.h, 68);
    c.observe_window(Observation {
        window: WindowId(1),
        covers: Some(MonitorId("a".into())),
        maximized_on: None,
    });
    assert!(!c.dock_layouts()[0].visible);
    c.set_fullscreen_hides_bar(false);
    assert!(c.dock_layouts()[0].visible);
}

#[test]
fn an_app_joining_the_dock_leaves_its_window_where_it_stands() {
    // Moving the window for a wider shell showed one frame of the old picture at the new,
    // recentred origin, 27 px aside at 125 % (issue #36): the window must not move at all.
    let mut core = core(vec![entry("a")], &[]);
    let before = core.dock_layouts().remove(0);
    core.set_running(vec![open("b"), open("c")]);
    let after = core.dock_layouts().remove(0);
    assert_eq!(after.rect, before.rect);
    assert_eq!(after.hover_rect, before.hover_rect);
}

const TC: &str = r"C:\tc\TOTALCMD64.EXE";

fn tc() -> FileManager {
    FileManager::TotalCommander { exe: TC.into() }
}

fn tc_key() -> AppKey {
    tc().key()
}

#[test]
fn set_file_manager_cleans_the_program_path() {
    let mut c = core(vec![], &[]);
    let padded = format!("  \"{TC}\" ");
    c.set_file_manager(FileManager::TotalCommander {
        exe: padded.clone(),
    })
    .unwrap();
    assert_eq!(c.file_manager(), &tc());
    c.set_file_manager(FileManager::Hold {
        exe: padded.clone(),
    })
    .unwrap();
    assert_eq!(c.file_manager(), &FileManager::Hold { exe: TC.into() });
    let custom = FileManager::Custom {
        name: "X".into(),
        exe: padded,
        open_args: "{chemin}".into(),
        reveal_args: String::new(),
    };
    c.set_file_manager(custom).unwrap();
    assert_eq!(c.file_manager().exe(), TC);
    assert_eq!(c.file_manager().name(), "X");
}

#[test]
fn set_file_manager_refuses_an_empty_program() {
    let mut c = core(vec![], &[]);
    c.set_file_manager(tc()).unwrap();
    let empty_tc = FileManager::TotalCommander { exe: " ".into() };
    assert_eq!(c.set_file_manager(empty_tc), Err(Refusal::EmptyProgram));
    let empty_hold = FileManager::Hold { exe: "\"\"".into() };
    assert_eq!(c.set_file_manager(empty_hold), Err(Refusal::EmptyProgram));
    let empty_custom = FileManager::Custom {
        name: String::new(),
        exe: String::new(),
        open_args: String::new(),
        reveal_args: String::new(),
    };
    assert_eq!(c.set_file_manager(empty_custom), Err(Refusal::EmptyProgram));
    assert_eq!(c.file_manager(), &tc());
}

#[test]
fn the_files_slot_cannot_be_unpinned() {
    let mut c = core(vec![DockEntry::Files, entry("a")], &[]);
    let explorer = c.file_manager().key();
    assert_eq!(c.dock_pin(&explorer, false), Err(Refusal::FilesSlot));
    assert_eq!(dock(&c), [DockEntry::Files, entry("a")]);
    assert_eq!(c.dock_pin(&explorer, true), Ok(()));
    assert_eq!(dock(&c), [DockEntry::Files, entry("a")]);
}

#[test]
fn files_slot_target_follows_the_manager() {
    let mut c = core(vec![DockEntry::Files, SEP, entry("a")], &[]);
    c.set_file_manager(tc()).unwrap();
    assert_eq!(c.dock_target(&tc_key()).as_deref(), Some(TC));
    assert!(c.is_files_key(&tc_key()));
    assert!(!c.is_files_key(&key("a")));
    match &c.snapshot().dock.items[0] {
        DockItemView::App {
            key, name, files, ..
        } => {
            assert_eq!(key, &tc_key());
            assert_eq!(name, "Total Commander");
            assert!(*files);
        }
        other => panic!("unexpected {other:?}"),
    }
    assert_eq!(dock(&c), [DockEntry::Files, SEP, entry("a")]);
}

#[test]
fn hiding_the_slot_removes_it_with_its_separator() {
    let mut c = core(vec![DockEntry::Files, SEP, entry("a")], &[]);
    assert!(c.snapshot().settings.files_in_dock);
    c.set_files_in_dock(false);
    assert_eq!(dock(&c), [entry("a")]);
    assert!(!c.snapshot().settings.files_in_dock);
    c.set_files_in_dock(false);
    assert_eq!(dock(&c), [entry("a")]);
    assert!(!c.is_files_key(&c.file_manager().key()));
}

#[test]
fn showing_the_slot_puts_it_first() {
    let mut c = core(vec![entry("a")], &[]);
    c.set_files_in_dock(true);
    assert_eq!(dock(&c), [DockEntry::Files, entry("a")]);
    assert!(c.snapshot().settings.files_in_dock);
    c.set_files_in_dock(true);
    assert_eq!(dock(&c), [DockEntry::Files, entry("a")]);
}

#[test]
fn showing_the_slot_absorbs_the_managers_pin() {
    let pin = DockEntry::App {
        key: tc_key(),
        name: "TC".into(),
        target: TC.into(),
    };
    let mut c = core(vec![entry("a"), pin], &[]);
    c.set_file_manager(tc()).unwrap();
    c.set_files_in_dock(true);
    assert_eq!(dock(&c), [DockEntry::Files, entry("a")]);
}

#[test]
fn dock_move_counts_the_files_slot() {
    let mut c = core(vec![DockEntry::Files, entry("a"), entry("b")], &[]);
    c.dock_move(&key("b"), 0).unwrap();
    assert_eq!(dock(&c), [entry("b"), DockEntry::Files, entry("a")]);
    let explorer = c.file_manager().key();
    c.dock_move(&explorer, 2).unwrap();
    assert_eq!(dock(&c), [entry("b"), entry("a"), DockEntry::Files]);
}

#[test]
fn pinned_targets_include_the_slot() {
    let mut c = core(vec![DockEntry::Files, SEP, entry("a")], &[]);
    c.set_file_manager(tc()).unwrap();
    assert_eq!(
        c.pinned_targets(),
        [
            (tc_key(), TC.to_owned()),
            (key("a"), "C:\\a.exe".to_owned())
        ]
    );
}

/// The one app slot of `k`.
fn slot(c: &Core, k: &str) -> DockItemView {
    let mut slots = c
        .snapshot()
        .dock
        .items
        .into_iter()
        .filter(|i| matches!(i, DockItemView::App { key: kk, .. } if kk == &key(k)));
    let one = slots.next().expect("a slot");
    assert!(slots.next().is_none(), "one slot only");
    one
}

#[test]
fn a_pinned_app_carries_the_attention_of_its_running_entry() {
    let mut c = core(vec![entry("a")], &[]);
    assert!(matches!(
        slot(&c, "a"),
        DockItemView::App {
            attention: false,
            prompt: false,
            ..
        }
    ));
    c.set_running(vec![RunningApp {
        windows: asking(),
        ..open("a")
    }]);
    assert!(matches!(
        slot(&c, "a"),
        DockItemView::App {
            attention: true,
            prompt: false,
            ..
        }
    ));
}

#[test]
fn the_prompt_cannot_be_pinned_or_moved() {
    let mut c = core(vec![entry("a")], &[]);
    c.set_running(vec![RunningApp {
        prompt: true,
        windows: asking(),
        ..open("p")
    }]);
    assert_eq!(c.dock_pin(&key("p"), true), Err(Refusal::ElevationPrompt));
    assert_eq!(c.dock_move(&key("p"), 0), Err(Refusal::ElevationPrompt));
    assert_eq!(dock(&c), [entry("a")]);
    assert!(matches!(
        slot(&c, "p"),
        DockItemView::App {
            pinned: false,
            running: true,
            attention: true,
            prompt: true,
            ..
        }
    ));
}
