use super::*;

#[test]
fn marker_lists_bars_then_broadcast_then_taskbar() {
    assert_eq!(
        marker_actions(&[0x10, 0x20], Some(false), None),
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
    let were = EdgeSnapping {
        dock_moving: true,
        snap_sizing: false,
    };
    assert_eq!(
        marker_actions(&[], Some(false), Some(were)).last(),
        Some(&RestoreAction::EdgeSnapping(were))
    );
    assert!(!marker_actions(&[], Some(false), None)
        .iter()
        .any(|a| matches!(a, RestoreAction::EdgeSnapping(_))));
}

#[test]
fn marker_keeps_the_original_autohide() {
    assert_eq!(
        marker_actions(&[0x10], Some(true), None).last(),
        Some(&RestoreAction::ShowNativeTaskbar { autohide: true })
    );
}

#[test]
fn marker_without_bars_has_nothing_to_unregister() {
    assert_eq!(
        marker_actions(&[], Some(false), None),
        vec![
            RestoreAction::RebroadcastTaskbarCreated,
            RestoreAction::ShowNativeTaskbar { autohide: false },
        ]
    );
}

#[test]
fn marker_of_a_taskbar_left_alone_shows_none() {
    assert_eq!(
        marker_actions(&[0x10], None, None),
        vec![
            RestoreAction::RemoveAppBars {
                windows: vec![0x10]
            },
            RestoreAction::RebroadcastTaskbarCreated,
        ]
    );
}
