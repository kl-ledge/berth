//! Which icons Berth lists: the callback rule of [`Entry`].
//!
//! The restart rules (`Sweep`, identity, reuse, an early re-add) are tested in `berth-core`.

use super::data::{Command, Entry, Notify};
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
    Entry::new(ID, EXE.into(), "App".into(), 0, 0)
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
