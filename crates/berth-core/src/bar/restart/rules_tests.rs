//! Tests of the identity and reuse rules, and of an early re-add.

use super::{identity, reuses_entry};
use crate::bar::{IconId, Sweep, TrayCommand};

const EXE: &str = r"C:\Apps\App.exe";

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
    assert!(reuses_entry(TrayCommand::Modify, EXE, None));
    assert!(reuses_entry(TrayCommand::Add, EXE, Some(EXE)));
    assert!(reuses_entry(
        TrayCommand::Add,
        EXE,
        Some(&EXE.to_lowercase())
    ));
    assert!(reuses_entry(TrayCommand::Add, EXE, None));
    assert!(!reuses_entry(
        TrayCommand::Add,
        EXE,
        Some(r"C:\Other\Other.exe")
    ));
}

#[test]
fn an_icon_re_added_before_the_restart_was_seen_is_found_by_its_unclickable_twin() {
    let old = IconId { window: 1, uid: 7 };
    let new = IconId { window: 2, uid: 7 };
    let other = IconId { window: 3, uid: 7 };
    let volume = identity(Some("{VOL}"), "", 7);
    let known = [
        (old, volume.clone(), false),
        (new, volume, true),
        (other, identity(None, EXE, 7), true),
    ];
    assert_eq!(Sweep::early_re_adds(&known), vec![new]);
}
