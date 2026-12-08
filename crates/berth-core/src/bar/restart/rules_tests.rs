//! Tests of the identity and reuse rules, and of an early re-add.

use super::{identity, restart_call_line, reuses_entry, stale, RestartCall};
use crate::bar::{IconId, Phase, Sweep, TrayCommand};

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
fn stale_icons_are_those_whose_owner_window_is_gone() {
    let ids = [
        IconId { window: 2, uid: 1 },
        IconId { window: 1, uid: 3 },
        IconId { window: 1, uid: 1 },
    ];
    let alive = |id: &IconId| id.uid == 3;
    assert_eq!(
        stale(ids, alive),
        vec![IconId { window: 1, uid: 1 }, IconId { window: 2, uid: 1 },]
    );
    assert_eq!(stale(ids, |_| true), vec![]);
}

#[test]
fn a_call_from_the_same_process_reuses_the_entry() {
    assert!(reuses_entry(4, Some(4)));
    assert!(reuses_entry(0, Some(0)));
}

#[test]
fn a_modify_from_another_process_under_the_same_handle_starts_a_new_entry() {
    assert!(!reuses_entry(4, Some(9)));
}

#[test]
fn an_add_from_another_process_under_the_same_handle_starts_a_new_entry() {
    assert!(!reuses_entry(4, Some(11)));
}

#[test]
fn an_unreadable_owner_never_drops_an_entry() {
    assert!(reuses_entry(4, None));
    assert!(reuses_entry(0, None));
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

#[test]
fn a_restart_call_line_names_the_command_phase_and_answer() {
    let line = restart_call_line(
        &RestartCall {
            command: TrayCommand::Remove,
            window: 0x1a2b,
            uid: 7,
            exe: r"C:\Windows\System32\msrdc.exe",
            callback: false,
            hidden: Some(true),
            phase: Phase::AfterAsking,
        },
        1500,
        None,
    );
    assert_eq!(
        line,
        "tray: restart call Remove window=0x1a2b uid=7 exe=C:\\Windows\\System32\\msrdc.exe \
         callback=false hidden=Some(true) phase=AfterAsking +1500 explorer_answer=None"
    );
    let answered = restart_call_line(
        &RestartCall {
            command: TrayCommand::Add,
            window: 0x10,
            uid: 1,
            exe: "msrdc.exe",
            callback: true,
            hidden: None,
            phase: Phase::Before,
        },
        0,
        Some(1),
    );
    assert_eq!(
        answered,
        "tray: restart call Add window=0x10 uid=1 exe=msrdc.exe callback=true hidden=None \
         phase=Before +0 explorer_answer=Some(1)"
    );
}
