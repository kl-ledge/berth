//! Tests of [`super::Sweep`].

use super::{Phase, Sweep, Swept};
use crate::bar::{identity, IconId, TrayCommand};

const EXE: &str = r"C:\Apps\App.exe";

fn id(uid: u32) -> IconId {
    IconId { window: 1, uid }
}

fn all_gone(_: &IconId) -> bool {
    false
}

#[test]
fn an_icon_sent_only_to_explorer_after_the_restart_is_kept() {
    let mut sweep = Sweep::default();
    sweep.restart([id(1), id(2), id(3)], []);
    sweep.seen(id(1));
    sweep.asked();
    sweep.seen(id(2));
    assert_eq!(
        sweep.finish(all_gone),
        Swept {
            gone: vec![id(3)],
            silent: vec![id(1)],
            ..Swept::default()
        }
    );
}

#[test]
fn an_unanswered_icon_is_kept_while_its_owner_window_lives() {
    let mut sweep = Sweep::default();
    sweep.restart([id(1), IconId { window: 2, uid: 1 }], []);
    sweep.asked();
    let alive = |icon: &IconId| icon.window == 1;
    assert_eq!(
        sweep.finish(alive),
        Swept {
            gone: vec![IconId { window: 2, uid: 1 }],
            silent: vec![id(1)],
            ..Swept::default()
        }
    );
}

#[test]
fn an_icon_new_since_the_restart_is_never_gone() {
    let mut sweep = Sweep::default();
    sweep.restart([], []);
    sweep.seen(id(7));
    sweep.asked();
    assert_eq!(sweep.finish(all_gone).gone, vec![]);
}

#[test]
fn a_removed_icon_is_named_but_not_gone() {
    let mut sweep = Sweep::default();
    sweep.restart([id(1)], []);
    sweep.left(id(1), "Discord".into(), false);
    sweep.asked();
    assert_eq!(
        sweep.finish(all_gone),
        Swept {
            left: vec!["Discord".into()],
            ..Swept::default()
        }
    );
}

#[test]
fn icons_their_application_took_away_are_named() {
    let mut sweep = Sweep::default();
    sweep.restart([id(1), id(2)], []);
    sweep.asked();
    sweep.left(id(1), "Bureau à distance".into(), false);
    sweep.seen(id(2));
    sweep.unclickable("Sécurité Windows".into());
    assert_eq!(
        sweep.finish(all_gone),
        Swept {
            left: vec!["Bureau à distance".into()],
            unclickable: vec!["Sécurité Windows".into()],
            ..Swept::default()
        }
    );
}

#[test]
fn a_name_is_given_once_and_hiding_counts_as_leaving() {
    let mut sweep = Sweep::default();
    sweep.restart([id(1)], []);
    sweep.left(id(1), "Discord".into(), false);
    sweep.left(id(1), "Discord".into(), false);
    sweep.unclickable("Discord".into());
    sweep.unclickable("Discord".into());
    let swept = sweep.finish(all_gone);
    assert_eq!((swept.left.len(), swept.unclickable.len()), (1, 1));
    assert_eq!(swept.gone, vec![]);
}

#[test]
fn nothing_is_named_outside_a_restart() {
    let mut sweep = Sweep::default();
    sweep.left(id(1), "Discord".into(), false);
    sweep.unclickable("Discord".into());
    sweep.restart([], []);
    sweep.asked();
    assert_eq!(sweep.finish(all_gone), Swept::default());
}

#[test]
fn nothing_is_swept_outside_a_restart() {
    let mut sweep = Sweep::default();
    sweep.seen(id(1));
    assert_eq!(sweep.finish(all_gone), Swept::default());
    sweep.restart([id(1)], []);
    sweep.asked();
    assert_eq!(sweep.finish(all_gone).gone, vec![id(1)]);
    assert_eq!(sweep.finish(all_gone), Swept::default());
}

#[test]
fn only_an_add_with_a_callback_during_a_restart_of_an_icon_that_had_none_is_held() {
    let had_none = identity(None, EXE, 7);
    let had_one = identity(None, EXE, 8);
    let known = IconId { window: 1, uid: 7 };
    let mut sweep = Sweep::default();
    assert!(!sweep.hold(&had_none, TrayCommand::Add, true, "App".into()));
    sweep.restart([known], [had_none.clone()]);
    assert!(sweep.hold(&had_none, TrayCommand::Add, true, "App".into()));
    assert!(!sweep.hold(&had_none, TrayCommand::Modify, true, "App".into()));
    assert!(!sweep.hold(&had_none, TrayCommand::Add, false, "App".into()));
    assert!(!sweep.hold(&had_one, TrayCommand::Add, true, "App".into()));
    sweep.asked();
    assert!(sweep.hold(&had_none, TrayCommand::Add, true, "App".into()));
    let swept = sweep.finish(|_| true);
    assert_eq!(swept.held, vec!["App".to_owned()]);
    assert!(!sweep.hold(&had_none, TrayCommand::Add, true, "App".into()));
}

#[test]
fn the_first_call_of_an_icon_before_berth_asks_is_before() {
    let mut sweep = Sweep::default();
    assert_eq!(sweep.phase(id(1)), None);
    sweep.restart([id(1)], []);
    assert_eq!(sweep.phase(id(1)), Some(Phase::Before));
    assert_eq!(sweep.phase(id(9)), Some(Phase::Before));
}

#[test]
fn a_later_call_before_berth_asks_is_after_restart() {
    let mut sweep = Sweep::default();
    sweep.restart([id(1)], []);
    sweep.seen(id(1));
    assert_eq!(sweep.phase(id(1)), Some(Phase::AfterRestart));
}

#[test]
fn a_call_after_berth_asked_is_after_asking() {
    let mut sweep = Sweep::default();
    sweep.restart([id(1)], []);
    sweep.asked();
    assert_eq!(sweep.phase(id(1)), Some(Phase::AfterAsking));
    sweep.seen(id(1));
    assert_eq!(sweep.phase(id(1)), Some(Phase::AfterAsking));
}
