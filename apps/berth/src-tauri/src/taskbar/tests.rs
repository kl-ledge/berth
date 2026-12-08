use super::*;

#[test]
fn marker_lists_bars_then_broadcast_then_taskbar() {
    assert_eq!(
        marker_actions(&[0x10, 0x20], Some(false), false),
        vec![
            RestoreAction::RemoveAppBars {
                windows: vec![0x10, 0x20]
            },
            RestoreAction::RebroadcastTaskbarCreated,
            RestoreAction::ShowNativeTaskbar { autohide: false },
        ]
    );
}

#[test]
fn marker_gives_snapping_back_last_only_when_berth_took_it() {
    assert_eq!(
        marker_actions(&[], Some(false), true).last(),
        Some(&RestoreAction::WindowArranging { on: true })
    );
    assert!(!marker_actions(&[], Some(false), false)
        .iter()
        .any(|a| matches!(a, RestoreAction::WindowArranging { .. })));
}

#[test]
fn marker_keeps_the_original_autohide() {
    assert_eq!(
        marker_actions(&[0x10], Some(true), false).last(),
        Some(&RestoreAction::ShowNativeTaskbar { autohide: true })
    );
}

#[test]
fn marker_without_bars_has_nothing_to_unregister() {
    assert_eq!(
        marker_actions(&[], Some(false), false),
        vec![
            RestoreAction::RebroadcastTaskbarCreated,
            RestoreAction::ShowNativeTaskbar { autohide: false },
        ]
    );
}

#[test]
fn marker_of_a_taskbar_left_alone_shows_none() {
    assert_eq!(
        marker_actions(&[0x10], None, false),
        vec![
            RestoreAction::RemoveAppBars {
                windows: vec![0x10]
            },
            RestoreAction::RebroadcastTaskbarCreated,
        ]
    );
}
