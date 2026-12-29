use berth_core::snapshot::ActiveApp;

use super::*;

const EDITOR: WindowHandle = WindowHandle(0x100);
const SECOND: WindowHandle = WindowHandle(0x200);
const BROWSER: WindowHandle = WindowHandle(0x300);

fn info(pid: u32, name: &str, png: Option<&[u8]>) -> Option<AppInfo> {
    Some(AppInfo {
        pid,
        name: name.into(),
        icon_png: png.map(<[u8]>::to_vec),
    })
}

#[test]
fn app_activate_refuses_an_id_from_an_older_list() {
    let mut a = Active::default();
    a.record(Some(EDITOR), info(7, "Editor", None), false);
    let older = a.list(&[EDITOR, SECOND]);
    let newer = a.list(&[EDITOR, SECOND]);
    assert_eq!(a.listed(older[1]), None);
    assert_eq!(a.listed(newer[1]), Some(SECOND));
    // Another application in front: the list belongs to the previous one.
    a.record(Some(BROWSER), info(9, "Browser", None), false);
    assert_eq!(a.listed(newer[1]), None);
}

#[test]
fn the_desktop_is_no_application_and_the_start_reading_never_overtakes() {
    let mut a = Active::default();
    let editor = a.record(Some(EDITOR), info(7, "Editor", Some(b"png")), false);
    let icon_id = editor
        .clone()
        .flatten()
        .and_then(|app| app.icon_id)
        .unwrap();
    assert_eq!(editor.flatten().unwrap().name, "Editor");
    assert_eq!(a.icon.as_ref().map(|(id, _)| id), Some(&icon_id));
    assert_eq!(
        a.record(Some(BROWSER), info(9, "Browser", None), true),
        None
    );
    // Another window of the same application changes nothing for the core.
    assert_eq!(
        a.record(Some(SECOND), info(7, "Editor", Some(b"png")), false),
        None
    );
    assert_eq!(a.record(None, None, false), Some(None));
    assert_eq!(a.icon, None);
    assert_eq!(a.window, None);
}

#[test]
fn the_desktop_at_start_is_no_application() {
    let mut a = Active::default();
    assert_eq!(a.record(None, None, true), None);
    assert_eq!(a.window, None);
    assert_eq!(a.pid, None);
}

#[test]
fn a_window_of_an_unknown_application_is_never_a_target() {
    let mut a = Active::default();
    a.record(Some(EDITOR), info(7, "Editor", None), false);
    assert_eq!(a.record(Some(BROWSER), None, false), Some(None));
    assert_eq!(a.window, None);
}

#[test]
fn a_stale_window_choice_still_closes_the_panel() {
    // Returning before the close left the bar grown, with no menu, over the windows below.
    assert_eq!(activation_choice(None), Choice::Dismiss);
    let window = WindowHandle(0x42);
    assert_eq!(activation_choice(Some(window)), Choice::Activate(window));
}

#[test]
fn a_window_in_front_whose_event_never_came_is_noticed() {
    // After a switch of virtual desktop, the window in front may not be the last one the
    // foreground events named.
    let mut a = Active::default();
    a.record(Some(EDITOR), info(7, "Editor", None), false);
    assert!(a.missed(Some((BROWSER, false))));
    assert!(!a.missed(Some((EDITOR, false))));
}

#[test]
fn a_berth_window_or_none_in_front_is_no_missed_change() {
    let mut a = Active::default();
    a.record(Some(EDITOR), info(7, "Editor", None), false);
    assert!(!a.missed(Some((BROWSER, true))));
    assert!(!a.missed(None));
}

#[test]
fn the_start_menu_is_named_and_is_never_a_target() {
    let mut a = Active::default();
    let editor = a.record(Some(EDITOR), info(7, "Editor", Some(b"png")), false);
    let ids = a.list(&[EDITOR]);
    let start = ActiveApp {
        name: "Démarrer".into(),
        icon_id: None,
        start_menu: true,
    };
    assert_eq!(a.record_start_menu(false), Some(Some(start)));
    assert_eq!((a.window, a.pid, a.icon.clone()), (None, None, None));
    assert_eq!(a.listed(ids[0]), None);
    assert_eq!(a.record_start_menu(false), None);
    // The application comes back with its icon.
    let back = a.record(Some(EDITOR), info(7, "Editor", Some(b"png")), false);
    assert_eq!(back, editor);
    assert!(a.icon.is_some());
}

#[test]
fn the_start_menu_read_at_start_never_overtakes() {
    let mut a = Active::default();
    a.record(Some(EDITOR), info(7, "Editor", None), false);
    assert_eq!(a.record_start_menu(true), None);
    assert_eq!(a.window, Some(EDITOR));
}

#[test]
fn leaving_the_start_menu_for_a_berth_window_names_what_was_before_it() {
    let mut a = Active::default();
    a.record(Some(EDITOR), info(7, "Editor", None), false);
    assert_eq!(a.left_start_menu(), None);
    a.record_start_menu(false);
    // Read again while it is open: the window before it is still known.
    a.record_start_menu(false);
    assert_eq!(a.left_start_menu(), Some(Some(EDITOR)));
    a.record(None, None, false);
    assert_eq!(a.left_start_menu(), None);
    a.record_start_menu(false);
    assert_eq!(a.left_start_menu(), Some(None));
}
