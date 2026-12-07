//! Which icons Berth lists across an Explorer restart: the callback rule of [`Entry`], the
//! held-out icons of [`Sweep`] and the reuse of an entry by a later `NIM_ADD`.

use super::data::{Command, Entry, Notify};
use super::identity::{identity, reuses_entry};
use super::sweep::Sweep;
use super::TrayIconId;

const ID: TrayIconId = TrayIconId { window: 1, uid: 7 };
const EXE: &str = r"C:\Apps\App.exe";

fn call(command: Command, callback: Option<u32>) -> Notify {
    Notify {
        command,
        window: ID.window,
        uid: ID.uid,
        callback,
        icon: None,
        tip: None,
        guid: None,
        hidden: None,
        version: None,
    }
}

fn entry() -> Entry {
    Entry::new(ID, EXE.into(), "App".into())
}

#[test]
fn a_modify_without_callback_then_an_add_with_one_is_clickable() {
    let mut e = entry();
    e.apply(&call(Command::Modify, None), None);
    assert!(!e.info.clickable);
    e.apply(&call(Command::Add, Some(0x401)), None);
    assert!(e.info.clickable);
}

#[test]
fn a_held_icon_stays_out_while_it_lives_but_keeps_its_callback() {
    let mut e = entry();
    e.apply(&call(Command::Add, Some(0x401)), None);
    e.hold();
    assert!(!e.info.clickable);
    e.apply(&call(Command::Modify, Some(0x401)), None);
    assert!(!e.info.clickable);
    assert_eq!(e.callback, Some(0x401));
}

#[test]
fn only_an_add_with_a_callback_during_a_restart_of_an_icon_that_had_none_is_held() {
    let had_none = identity(None, EXE, 7);
    let had_one = identity(None, EXE, 8);
    let mut sweep = Sweep::default();
    assert!(!sweep.hold(&had_none, Command::Add, true, "App".into()));
    sweep.restart([ID], [had_none.clone()]);
    assert!(sweep.hold(&had_none, Command::Add, true, "App".into()));
    assert!(!sweep.hold(&had_none, Command::Modify, true, "App".into()));
    assert!(!sweep.hold(&had_none, Command::Add, false, "App".into()));
    assert!(!sweep.hold(&had_one, Command::Add, true, "App".into()));
    sweep.asked();
    assert!(sweep.hold(&had_none, Command::Add, true, "App".into()));
    let swept = sweep.finish(|_| true);
    assert_eq!(swept.held, vec!["App".to_owned()]);
    assert!(!sweep.hold(&had_none, Command::Add, true, "App".into()));
}

#[test]
fn identity_prefers_the_guid_and_ignores_case() {
    assert_eq!(
        identity(Some("{AB}"), EXE, 1),
        identity(Some("{ab}"), "", 2)
    );
    assert_eq!(
        identity(None, EXE, 1),
        identity(None, &EXE.to_uppercase(), 1)
    );
    assert_ne!(identity(None, EXE, 1), identity(None, EXE, 2));
}

#[test]
fn an_add_from_another_executable_under_a_recycled_handle_starts_a_new_entry() {
    assert!(reuses_entry(Command::Modify, EXE, None));
    assert!(reuses_entry(Command::Add, EXE, Some(EXE)));
    assert!(reuses_entry(Command::Add, EXE, Some(&EXE.to_lowercase())));
    assert!(reuses_entry(Command::Add, EXE, None));
    assert!(!reuses_entry(
        Command::Add,
        EXE,
        Some(r"C:\Other\Other.exe")
    ));
}

#[test]
fn an_icon_re_added_before_the_restart_was_seen_is_found_by_its_unclickable_twin() {
    let old = TrayIconId { window: 1, uid: 7 };
    let new = TrayIconId { window: 2, uid: 7 };
    let other = TrayIconId { window: 3, uid: 7 };
    let volume = identity(Some("{VOL}"), "", 7);
    let known = [
        (old, volume.clone(), false),
        (new, volume.clone(), true),
        (other, identity(None, EXE, 7), true),
    ];
    assert_eq!(Sweep::early_re_adds(&known), vec![new]);
}
