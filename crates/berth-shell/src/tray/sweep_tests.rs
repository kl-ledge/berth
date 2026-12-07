//! Tests of [`super::Sweep`].

use super::*;

fn id(uid: u32) -> TrayIconId {
    TrayIconId { window: 1, uid }
}

fn all_gone(_: &TrayIconId) -> bool {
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
    sweep.restart([id(1), TrayIconId { window: 2, uid: 1 }], []);
    sweep.asked();
    let alive = |icon: &TrayIconId| icon.window == 1;
    assert_eq!(
        sweep.finish(alive),
        Swept {
            gone: vec![TrayIconId { window: 2, uid: 1 }],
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
    sweep.left(id(1), "Discord".into());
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
    sweep.left(id(1), "Bureau à distance".into());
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
    sweep.left(id(1), "Discord".into());
    sweep.left(id(1), "Discord".into());
    sweep.unclickable("Discord".into());
    sweep.unclickable("Discord".into());
    let swept = sweep.finish(all_gone);
    assert_eq!((swept.left.len(), swept.unclickable.len()), (1, 1));
    assert_eq!(swept.gone, vec![]);
}

#[test]
fn nothing_is_named_outside_a_restart() {
    let mut sweep = Sweep::default();
    sweep.left(id(1), "Discord".into());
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
