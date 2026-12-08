//! Tests of the identity and reuse rules, and of an early re-add.

use super::{
    early_re_adds, identity, restart_call_line, reuses_entry, stale, Known, RestartCall,
    EARLY_WINDOW_MS,
};
use crate::bar::{IconId, Phase, TrayCommand, TrayKey};

fn icon(
    id: IconId,
    identity: &str,
    clickable: bool,
    first_ms: u64,
    added_ms: Option<u64>,
) -> Known {
    Known {
        id,
        identity: identity.to_owned(),
        clickable,
        first_ms,
        added_ms,
    }
}

const EXE: &str = r"C:\Apps\App.exe";

#[test]
fn identity_is_the_tray_key() {
    assert_eq!(
        identity(Some("{AB-CD}"), r"C:\X.exe", 1),
        TrayKey::new(Some("{AB-CD}"), r"C:\X.exe", 1).0
    );
    assert_eq!(
        identity(Some("{ab-cd}"), r"C:\X.exe", 9),
        TrayKey::new(Some("{AB-CD}"), "", 2).0
    );
    assert_eq!(
        identity(None, r"C:\Program Files\Discord\Discord.exe", 3),
        TrayKey::new(None, r"c:\program files\discord\discord.exe", 3).0
    );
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
fn an_add_just_before_the_restart_is_held_when_its_silent_twin_is_older() {
    let old = IconId { window: 1, uid: 7 };
    let new = IconId { window: 2, uid: 7 };
    let other = IconId { window: 3, uid: 7 };
    let volume = identity(Some("{VOL}"), "", 7);
    let now = 10_000;
    let known = [
        icon(old, &volume, false, 0, None),
        icon(new, &volume, true, 0, Some(now - 1_000)),
        icon(other, &identity(None, EXE, 7), true, 0, Some(now - 1_000)),
    ];
    assert_eq!(early_re_adds(&known, now), vec![new]);
}

#[test]
fn a_long_listed_icon_is_never_held_whatever_its_twin() {
    let twin = IconId { window: 1, uid: 7 };
    let listed = IconId { window: 2, uid: 7 };
    let known = [
        icon(twin, "exe:a#7", false, 0, None),
        icon(listed, "exe:a#7", true, 0, Some(1_000)),
    ];
    assert_eq!(early_re_adds(&known, 1_000 + EARLY_WINDOW_MS + 1), vec![]);
}

#[test]
fn an_add_older_than_its_twin_is_not_held() {
    let twin = IconId { window: 1, uid: 7 };
    let added = IconId { window: 2, uid: 7 };
    let at = 5_000;
    let known = [
        icon(twin, "exe:a#7", false, at, None),
        icon(added, "exe:a#7", true, 0, Some(at - 1)),
    ];
    assert_eq!(early_re_adds(&known, at), vec![]);
}

#[test]
fn an_add_past_the_early_window_is_not_held() {
    let twin = IconId { window: 1, uid: 7 };
    let added = IconId { window: 2, uid: 7 };
    let at = 1_000;
    let known = [
        icon(twin, "exe:a#7", false, 0, None),
        icon(added, "exe:a#7", true, 0, Some(at)),
    ];
    assert_eq!(early_re_adds(&known, at + EARLY_WINDOW_MS), vec![added]);
    assert_eq!(early_re_adds(&known, at + EARLY_WINDOW_MS + 1), vec![]);
}

#[test]
fn two_clickable_siblings_without_a_silent_one_are_both_kept() {
    let now = 4_000;
    let known = [
        icon(IconId { window: 1, uid: 7 }, "exe:a#7", true, 0, Some(now)),
        icon(IconId { window: 2, uid: 7 }, "exe:a#7", true, 0, Some(now)),
    ];
    assert_eq!(early_re_adds(&known, now), vec![]);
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
