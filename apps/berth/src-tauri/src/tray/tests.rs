use super::*;
use berth_shell::{TrayIconId, TrayIconInfo};
use std::sync::atomic::AtomicU64;

const DISCORD: &str = r"C:\Apps\Discord.exe";

fn icon(window: isize, uid: u32, png: Option<&[u8]>) -> TrayIconInfo {
    TrayIconInfo {
        id: TrayIconId { window, uid },
        guid: None,
        exe_path: DISCORD.into(),
        app_name: "Discord".into(),
        tip: "Discord".into(),
        png: png.map(<[u8]>::to_vec),
        visible: true,
        clickable: true,
    }
}

#[test]
fn icons_no_click_can_reach_are_not_presented() {
    let mut icons = Icons::default();
    icons.apply(TrayEvent::Upsert(icon(0x10, 1, None)));
    icons.apply(TrayEvent::Upsert(TrayIconInfo {
        exe_path: r"C:\Windows\explorer.exe".into(),
        clickable: false,
        ..icon(0x30, 100, None)
    }));
    let present = icons.present();
    assert_eq!(present.len(), 1);
    assert_eq!(present[0].key, TrayKey::new(None, DISCORD, 1));
}

#[test]
fn tray_key_maps_back_to_the_current_icon() {
    let mut icons = Icons::default();
    icons.apply(TrayEvent::Upsert(icon(0x10, 1, None)));
    icons.apply(TrayEvent::Upsert(icon(0x20, 1, None)));
    let key = TrayKey::new(None, DISCORD, 1);
    assert_eq!(
        icons.icon(&key),
        Some(TrayIconId {
            window: 0x20,
            uid: 1
        })
    );
    assert_eq!(icons.present().len(), 1);
    // The old window's removal leaves the new icon alone.
    icons.apply(TrayEvent::Remove(TrayIconId {
        window: 0x10,
        uid: 1,
    }));
    assert_eq!(icons.present().len(), 1);
}

#[test]
fn removed_icon_drops_its_key_and_image() {
    let mut icons = Icons::default();
    icons.apply(TrayEvent::Upsert(icon(0x10, 1, Some(b"foobar"))));
    let image_id = icons.present()[0].image_id.clone().unwrap();
    assert_eq!(
        icons.image(&image_id).as_deref(),
        Some("data:image/png;base64,Zm9vYmFy")
    );
    icons.apply(TrayEvent::Remove(TrayIconId {
        window: 0x10,
        uid: 1,
    }));
    assert_eq!(icons.icon(&TrayKey::new(None, DISCORD, 1)), None);
    assert_eq!(icons.image(&image_id), None);
    assert!(icons.present().is_empty());
}

#[test]
fn a_new_image_replaces_the_old_one_and_hidden_icons_are_not_shown() {
    let mut icons = Icons::default();
    icons.apply(TrayEvent::Upsert(icon(0x10, 1, Some(b"one"))));
    let first = icons.present()[0].image_id.clone().unwrap();
    let mut hidden = icon(0x10, 1, Some(b"two"));
    hidden.visible = false;
    icons.apply(TrayEvent::Upsert(hidden));
    assert_eq!(icons.image(&first), None);
    assert!(icons.present().is_empty());
    assert!(icons.icon(&TrayKey::new(None, DISCORD, 1)).is_some());
}

#[test]
fn icons_keep_their_arrival_order() {
    let mut icons = Icons::default();
    icons.apply(TrayEvent::Upsert(icon(0x10, 1, None)));
    icons.apply(TrayEvent::Upsert(icon(0x10, 2, None)));
    icons.apply(TrayEvent::Upsert(icon(0x10, 1, None)));
    let keys: Vec<String> = icons.present().into_iter().map(|i| i.key.0).collect();
    assert_eq!(
        keys,
        [
            TrayKey::new(None, DISCORD, 1).0,
            TrayKey::new(None, DISCORD, 2).0
        ]
    );
}

#[test]
fn present_icons_go_by_their_cleaned_tip_or_their_application() {
    let mut icons = Icons::default();
    let mut status = icon(0x10, 1, None);
    status.tip = " Discord \nConnecté".into();
    let mut silent = icon(0x20, 2, None);
    silent.tip = String::new();
    silent.app_name = "Razer App Engine".into();
    icons.apply(TrayEvent::Upsert(status));
    icons.apply(TrayEvent::Upsert(silent));
    let names: Vec<String> = icons.present().into_iter().map(|i| i.name).collect();
    assert_eq!(names, ["Discord", "Razer App Engine"]);
}

#[test]
fn no_recollect_while_explorer_still_shows_its_taskbar() {
    // The bench saw Explorer show its new taskbar for 6 s after a restart.
    assert!(!recollect_due(
        Some(Duration::from_millis(300)),
        Duration::from_secs(3)
    ));
}

#[test]
fn recollect_once_the_taskbar_has_been_quiet() {
    assert!(recollect_due(Some(RECOLLECT_QUIET), RECOLLECT_QUIET));
}

#[test]
fn recollect_at_the_latest_after_the_longest_wait() {
    assert!(recollect_due(
        Some(Duration::from_millis(100)),
        RECOLLECT_LONGEST
    ));
}

#[test]
fn recollect_without_a_hidden_taskbar_once_the_quiet_time_has_passed() {
    assert!(!recollect_due(None, Duration::from_millis(250)));
    assert!(recollect_due(None, RECOLLECT_QUIET));
}

#[test]
fn the_quiet_time_counts_from_the_restart() {
    // The restart may come before the new taskbar's first show: the last show seen is
    // then the one from Berth's start, long ago, and must not count.
    assert!(!recollect_due(
        Some(Duration::from_secs(3600)),
        Duration::from_millis(250)
    ));
    assert!(!recollect_due(
        Some(Duration::from_secs(3600)),
        Duration::from_secs(1)
    ));
}

#[test]
fn only_the_newest_restart_recollects() {
    let restarts = AtomicU64::new(0);
    let first = next_restart(&restarts);
    let second = next_restart(&restarts);
    assert!(!is_newest(&restarts, first));
    assert!(is_newest(&restarts, second));
}

#[test]
fn an_icon_met_without_a_callback_stays_out_after_a_re_add_that_gives_one() {
    // Final acceptance A′: Windows' volume and Security icons reach Berth only as
    // NIM_MODIFY until an Explorer restart, then as NIM_ADD with their callback.
    let security = |window, clickable| TrayIconInfo {
        guid: Some("{AB-CD}".into()),
        tip: "Sécurité Windows".into(),
        clickable,
        ..icon(window, 1, None)
    };
    let mut icons = Icons::default();
    icons.apply(TrayEvent::Upsert(icon(0x10, 2, None)));
    icons.apply(TrayEvent::Upsert(security(0x30, false)));
    // Re-added from a new window after the restart, and from the same one.
    icons.apply(TrayEvent::Upsert(security(0x40, true)));
    icons.apply(TrayEvent::Upsert(security(0x40, true)));
    assert_eq!(icons.present().len(), 1);
    // Removed by its application, then added again: met anew.
    icons.apply(TrayEvent::Remove(TrayIconId {
        window: 0x40,
        uid: 1,
    }));
    icons.apply(TrayEvent::Upsert(security(0x40, true)));
    assert_eq!(icons.present().len(), 2);
}
