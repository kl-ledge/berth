//! Tests of the single second ask of [`super::Sweep`]: who is asked again, what the final
//! check drops, and that nothing follows it.

use super::{Phase, Sweep, Swept};
use crate::bar::IconId;

const RDP: &str = "Bureau à distance (Bureau à distance)";

fn id(uid: u32) -> IconId {
    IconId { window: 1, uid }
}

fn all_alive(_: &IconId) -> bool {
    true
}

fn all_gone(_: &IconId) -> bool {
    false
}

/// B0 trace of #12: `msrdc.exe` removes its icon after Berth asked, and never adds it.
#[test]
fn a_listed_icon_removed_after_asking_and_never_added_is_asked_for_again() {
    let mut sweep = Sweep::default();
    sweep.restart([id(1), id(2)], []);
    sweep.asked();
    sweep.seen(id(2));
    assert!(sweep.left(id(1), RDP.into(), true));
    let swept = sweep.finish(all_alive);
    assert_eq!(
        swept,
        Swept {
            left: vec![RDP.into()],
            retry: vec![id(1)],
            ..Swept::default()
        }
    );
    assert!(sweep.retrying());
}

#[test]
fn a_listed_icon_removed_before_berth_asked_is_asked_for_again_too() {
    let mut sweep = Sweep::default();
    sweep.restart([id(1)], []);
    assert!(sweep.left(id(1), RDP.into(), true));
    sweep.asked();
    assert_eq!(sweep.finish(all_alive).retry, vec![id(1)]);
}

/// Hidden first (still listed), then deleted while hidden: the application meant it.
#[test]
fn an_icon_hidden_then_removed_in_the_sweep_is_not_asked_for_again() {
    let mut sweep = Sweep::default();
    sweep.restart([id(1)], []);
    sweep.asked();
    assert!(sweep.left(id(1), RDP.into(), true));
    assert!(!sweep.left(id(1), RDP.into(), false));
    assert_eq!(sweep.finish(all_alive).retry, vec![]);
    assert!(!sweep.retrying());
}

#[test]
fn a_remove_then_an_add_is_not_asked_for_again() {
    let mut sweep = Sweep::default();
    sweep.restart([id(1)], []);
    sweep.asked();
    assert!(sweep.left(id(1), "Teams".into(), true));
    sweep.seen(id(1));
    let swept = sweep.finish(all_alive);
    assert_eq!(swept.retry, vec![]);
    assert_eq!(swept.left, vec!["Teams".to_owned()]);
    assert!(!sweep.retrying());
}

#[test]
fn an_icon_that_was_not_listed_is_neither_kept_nor_asked_for_again() {
    let mut sweep = Sweep::default();
    sweep.restart([id(1)], []);
    sweep.asked();
    assert!(!sweep.left(id(1), "Sonar".into(), false));
    assert_eq!(sweep.finish(all_alive).retry, vec![]);
    assert!(!sweep.retrying());
}

#[test]
fn an_icon_new_since_the_restart_is_not_asked_for_again() {
    let mut sweep = Sweep::default();
    sweep.restart([], []);
    sweep.seen(id(5));
    sweep.asked();
    assert!(!sweep.left(id(5), "New".into(), true));
    assert_eq!(sweep.finish(all_alive).retry, vec![]);
}

#[test]
fn a_left_icon_whose_owner_window_is_gone_is_dropped_not_asked_for_again() {
    let mut sweep = Sweep::default();
    sweep.restart([id(1)], []);
    sweep.asked();
    assert!(sweep.left(id(1), RDP.into(), true));
    let swept = sweep.finish(all_gone);
    assert_eq!((swept.gone, swept.retry), (vec![id(1)], vec![]));
    assert!(!sweep.retrying());
}

#[test]
fn the_final_check_drops_only_the_icons_not_sent_again() {
    let mut sweep = Sweep::default();
    sweep.restart([id(1), id(2)], []);
    sweep.asked();
    sweep.left(id(1), "A".into(), true);
    sweep.left(id(2), "B".into(), true);
    assert_eq!(sweep.finish(all_alive).retry, vec![id(1), id(2)]);
    sweep.seen(id(1));
    assert_eq!(sweep.finish_retry(), vec![id(2)]);
    assert!(!sweep.retrying());
    assert_eq!(sweep.finish_retry(), vec![]);
}

#[test]
fn nothing_follows_the_final_check() {
    let mut sweep = Sweep::default();
    sweep.restart([id(1)], []);
    sweep.asked();
    sweep.left(id(1), RDP.into(), true);
    sweep.finish(all_alive);
    assert_eq!(sweep.finish_retry(), vec![id(1)]);
    assert!(!sweep.active());
    assert_eq!(sweep.phase(id(1)), None);
    assert!(!sweep.left(id(1), RDP.into(), true));
    assert_eq!(sweep.finish(all_alive), Swept::default());
    assert_eq!(sweep.finish_retry(), vec![]);
}

#[test]
fn an_icon_asked_for_again_stays_listed_until_the_final_check() {
    let mut sweep = Sweep::default();
    sweep.restart([id(1), id(2)], []);
    sweep.asked();
    sweep.left(id(1), RDP.into(), true);
    sweep.finish(all_alive);
    assert!(sweep.left(id(1), RDP.into(), true));
    assert!(!sweep.left(id(2), "Other".into(), true));
    assert_eq!(sweep.finish_retry(), vec![id(1)]);
}

#[test]
fn a_call_while_asking_again_is_after_asking_again() {
    let mut sweep = Sweep::default();
    sweep.restart([id(1)], []);
    sweep.asked();
    sweep.left(id(1), RDP.into(), true);
    sweep.finish(all_alive);
    assert!(!sweep.active());
    assert_eq!(sweep.phase(id(1)), Some(Phase::AfterAskingAgain));
    assert_eq!(sweep.phase(id(9)), Some(Phase::AfterAskingAgain));
    sweep.finish_retry();
    assert_eq!(sweep.phase(id(1)), None);
}

#[test]
fn a_restart_during_the_final_check_carries_its_icons_into_the_new_sweep() {
    let mut sweep = Sweep::default();
    sweep.restart([id(1)], []);
    sweep.asked();
    sweep.left(id(1), RDP.into(), true);
    sweep.finish(all_alive);
    // The kept entry is still among the icons the shell knows at the next restart.
    sweep.restart([id(1), id(2)], []);
    assert!(!sweep.retrying());
    sweep.asked();
    sweep.seen(id(2));
    let swept = sweep.finish(all_alive);
    assert_eq!((swept.silent, swept.retry), (vec![], vec![id(1)]));
    assert_eq!(sweep.finish_retry(), vec![id(1)]);
}

#[test]
fn each_owner_window_is_asked_once() {
    let swept = Swept {
        retry: vec![
            IconId { window: 1, uid: 1 },
            IconId { window: 1, uid: 2 },
            IconId { window: 2, uid: 1 },
        ],
        ..Swept::default()
    };
    assert_eq!(swept.windows_to_ask(), vec![1, 2]);
}
