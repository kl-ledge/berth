use super::actions::{
    active_key, choose, closable, decide, decide_prompt, scope_for, Click, Front,
};
use super::worker::{Job, Jobs};
use super::*;
use crate::png::{png_data_url, png_id};
use berth_core::dock::{Aimed, DockScope, RunningWindow};
use berth_shell::Screen;

const CHROME: &str = r"C:\Program Files\Google\Chrome\Application\chrome.exe";
const CALC: &str = "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App";

fn exe(window: isize, path: &str) -> TaskWindow {
    TaskWindow {
        window: WindowHandle(window),
        pid: 100,
        app: AppIdentity::Exe(path.into()),
    }
}

fn aumid(window: isize, id: &str) -> TaskWindow {
    TaskWindow {
        window: WindowHandle(window),
        pid: 200,
        app: AppIdentity::Aumid(id.into()),
    }
}

#[test]
fn windows_group_by_app_key() {
    let groups = group(&[exe(1, CHROME), exe(2, r"C:\a.exe"), exe(3, CHROME)]);
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[0].key, AppKey::exe(CHROME));
    assert_eq!(groups[0].target, CHROME);
    assert_eq!(groups[0].windows, vec![WindowHandle(1), WindowHandle(3)]);

    let mut running = Running::default();
    running.learn(AppKey::exe(CHROME), "Google Chrome".into(), None);
    let apps = running.apps(&groups);
    assert_eq!(apps[0].name, "Google Chrome");
    assert_eq!(apps[0].windows.len(), 2);
    assert_eq!(apps[0].target, CHROME);
}

#[test]
fn exe_and_aumid_make_distinct_keys() {
    let groups = group(&[exe(1, CHROME), aumid(2, CALC)]);
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[1].key, AppKey::aumid(CALC));
    assert_eq!(groups[1].target, format!("shell:AppsFolder\\{CALC}"));
    assert_ne!(groups[0].key, groups[1].key);
}

#[test]
fn known_keys_are_not_read_again() {
    let mut running = Running::default();
    let groups = group(&[exe(1, CHROME), aumid(2, CALC)]);
    let missing: Vec<AppKey> = running.unknown(&groups).map(|g| g.key.clone()).collect();
    assert_eq!(missing, vec![AppKey::exe(CHROME), AppKey::aumid(CALC)]);

    running.learn(AppKey::exe(CHROME), "Chrome".into(), Some(b"png"));
    let missing: Vec<AppKey> = running.unknown(&groups).map(|g| g.key.clone()).collect();
    assert_eq!(missing, vec![AppKey::aumid(CALC)]);

    let icon_id = running.apps(&groups)[0].icon_id.clone().unwrap();
    assert_eq!(running.image(&icon_id), Some(png_data_url(b"png")));
}

#[test]
fn icons_go_with_the_last_app_using_them() {
    let mut running = Running::default();
    running.learn(AppKey::exe(CHROME), "Chrome".into(), Some(b"png"));
    let id = png_id(b"png");
    running.forget_gone(&group(&[exe(1, CHROME)]));
    assert!(running.image(&id).is_some());
    running.forget_gone(&[]);
    assert_eq!(running.image(&id), None);
    assert_eq!(running.unknown(&group(&[exe(1, CHROME)])).count(), 1);
}

#[test]
fn a_pinned_icon_outlives_its_running_app() {
    let mut running = Running::default();
    running.learn(AppKey::exe(CHROME), "Chrome".into(), Some(b"png"));
    let pinned = vec![(AppKey::exe(CHROME), CHROME.to_string())];
    // Known while running: its icon is taken over, nothing to read.
    assert!(running.pinned_missing(&pinned).is_empty());
    running.forget_gone(&[]);
    assert_eq!(running.image(&png_id(b"png")), Some(png_data_url(b"png")));
    // Unpinned: its icon goes, and a new pin reads it again.
    assert!(running.pinned_missing(&[]).is_empty());
    assert_eq!(running.image(&png_id(b"png")), None);
    assert_eq!(running.pinned_missing(&pinned), pinned);
}

#[test]
fn active_key_is_the_front_window_s() {
    let groups = group(&[exe(1, CHROME), aumid(2, CALC)]);
    assert_eq!(
        active_key(&groups, Some(WindowHandle(2))),
        Some(AppKey::aumid(CALC))
    );
    assert_eq!(active_key(&groups, Some(WindowHandle(9))), None);
    assert_eq!(active_key(&groups, None), None);
}

#[test]
fn click_decision() {
    let (a, b, other) = (WindowHandle(1), WindowHandle(2), WindowHandle(9));
    let shown = |window| {
        Some(Front {
            window,
            minimized: false,
        })
    };
    assert_eq!(decide(&[], None, false), Click::Launch);
    assert_eq!(decide(&[a, b], shown(other), false), Click::Activate(a));
    assert_eq!(decide(&[a, b], None, false), Click::Activate(a));
    assert_eq!(decide(&[a, b], shown(b), false), Click::Minimize(b));
    assert_eq!(decide(&[a, b], shown(b), true), Click::Launch);
}

#[test]
fn a_minimized_window_still_in_front_is_restored_not_minimized_again() {
    let (a, b) = (WindowHandle(1), WindowHandle(2));
    let minimized = |window| {
        Some(Front {
            window,
            minimized: true,
        })
    };
    assert_eq!(decide(&[a], minimized(a), false), Click::Activate(a));
    assert_eq!(decide(&[a, b], minimized(b), false), Click::Activate(b));
    assert_eq!(
        decide(&[a], minimized(WindowHandle(9)), false),
        Click::Activate(a)
    );
}

#[test]
fn listed_ids_are_fresh() {
    let mut running = Running::default();
    let first = running.list(&[WindowHandle(1), WindowHandle(2)]);
    assert_eq!(running.listed(first[1]), Some(WindowHandle(2)));
    let second = running.list(&[WindowHandle(1)]);
    assert_ne!(first[0], second[0]);
    assert_eq!(running.listed(first[0]), None);
    assert_eq!(running.listed(second[0]), Some(WindowHandle(1)));
}

#[test]
fn windows_keep_the_order_they_were_first_seen_in() {
    let (a, b, c) = (WindowHandle(1), WindowHandle(2), WindowHandle(3));
    let mut running = Running::default();
    running.see(&[a, b], |_| true);
    running.see(&[b, a, c], |_| true);
    assert_eq!(running.first_seen_order(&[c, b, a]), vec![a, b, c]);
    // A window opened since the last reading goes last.
    let new = WindowHandle(9);
    assert_eq!(running.first_seen_order(&[new, b, a]), vec![a, b, new]);
}

#[test]
fn a_window_that_no_longer_exists_loses_its_place() {
    let (a, b) = (WindowHandle(1), WindowHandle(2));
    let mut running = Running::default();
    running.see(&[a, b], |_| true);
    running.see(&[b], |window| window != a);
    // A new window under the same handle.
    running.see(&[a, b], |_| true);
    assert_eq!(running.first_seen_order(&[a, b]), vec![b, a]);
}

#[test]
fn a_window_absent_from_one_list_keeps_its_place() {
    let (a, b) = (WindowHandle(1), WindowHandle(2));
    let mut running = Running::default();
    running.see(&[a, b], |_| true);
    // On another virtual desktop: it leaves the taskbar's list, then comes back.
    running.see(&[b], |_| true);
    running.see(&[b, a], |_| true);
    assert_eq!(running.first_seen_order(&[b, a]), vec![a, b]);
}

#[test]
fn a_menu_list_does_not_invalidate_the_preview_ids() {
    let (a, b) = (WindowHandle(1), WindowHandle(2));
    let mut running = Running::default();
    let first = running.list_preview(&[a, b]);
    let menu = running.list(&[a, b]);
    assert_eq!(running.previewed(first[0]), Some(a));
    assert_eq!(running.previewed(first[1]), Some(b));
    assert!(!first.contains(&menu[0]));
    let second = running.list_preview(&[a, b]);
    assert_eq!(running.previewed(first[0]), None);
    assert_eq!(running.previewed(second[1]), Some(b));
    // Nor the other way round.
    assert_eq!(running.listed(menu[0]), Some(a));
}

#[test]
fn queued_jobs_make_one_turn() {
    let burst = [Job::Running, Job::Running, Job::Pinned, Job::Running];
    assert_eq!(
        Jobs::coalesce(Job::Running, burst),
        Jobs {
            pinned: true,
            running: true
        }
    );
    assert_eq!(
        Jobs::coalesce(Job::Running, []),
        Jobs {
            pinned: false,
            running: true
        }
    );
    assert_eq!(
        Jobs::coalesce(Job::Pinned, [Job::Pinned]),
        Jobs {
            pinned: true,
            running: false
        }
    );
}

#[test]
fn pairs_list_every_window_of_every_group() {
    let groups = group(&[exe(1, CHROME), aumid(2, CALC), exe(3, CHROME)]);
    assert_eq!(
        window_keys(&groups),
        vec![
            (WindowHandle(1), AppKey::exe(CHROME)),
            (WindowHandle(3), AppKey::exe(CHROME)),
            (WindowHandle(2), AppKey::aumid(CALC)),
        ]
    );
    assert!(window_keys(&[]).is_empty());
}

#[test]
fn apps_flag_attention_and_the_prompt() {
    let consent = berth_shell::consent_path();
    let groups = group(&[exe(1, r"C:\a.exe"), exe(2, r"C:\b.exe"), exe(3, &consent)]);
    let mut running = Running::default();
    running.attention.flash(2, None);
    let flags: Vec<(bool, bool)> = running
        .apps(&groups)
        .iter()
        .map(|a| (a.attention(), a.prompt))
        .collect();
    // The prompt always asks for attention: it waits for an answer.
    assert_eq!(flags, [(false, false), (true, false), (true, true)]);
    assert!(is_prompt_key(&AppKey::exe(&consent)));
    assert!(!is_prompt_key(&AppKey::exe(r"C:\a.exe")));
}

#[test]
fn a_click_on_the_prompt_always_activates_its_top_window() {
    let (w3, w4) = (WindowHandle(3), WindowHandle(4));
    assert_eq!(decide_prompt(&[w3, w4]), Some(Click::Activate(w3)));
    assert_eq!(decide_prompt(&[]), None);
    // Whatever is in front and whatever the click asks: never a launch nor a minimize.
    let front = Some(Front {
        window: w3,
        minimized: false,
    });
    assert_eq!(
        choose(true, &[w3, w4], front, true, true),
        Some(Click::Activate(w3))
    );
    assert_eq!(
        choose(true, &[w3, w4], front, false, true),
        Some(Click::Activate(w3))
    );
    assert_eq!(choose(true, &[], None, false, true), None);
    assert_eq!(
        choose(false, &[w3, w4], front, false, true),
        Some(Click::Minimize(w3))
    );
    assert_eq!(choose(false, &[], None, false, true), Some(Click::Launch));
}

#[test]
fn the_prompt_is_answered_from_any_dock() {
    let own = DockScope::Screen(monitor(1).unwrap());
    let prompt = AppKey::exe(&berth_shell::consent_path());
    assert_eq!(scope_for(&prompt, own.clone()), DockScope::All);
    assert_eq!(scope_for(&AppKey::exe(CHROME), own.clone()), own);
    // On another screen than the dock's: still brought forward, whatever the click asks.
    let w = WindowHandle(3);
    let front = Some(Front {
        window: w,
        minimized: false,
    });
    for new_instance in [false, true] {
        assert_eq!(
            choose(true, &[w], front, new_instance, false),
            Some(Click::Activate(w))
        );
    }
}

#[test]
fn a_dock_never_minimizes_another_screen_s_window() {
    let (a, b) = (WindowHandle(1), WindowHandle(2));
    let front = Some(Front {
        window: b,
        minimized: false,
    });
    assert_eq!(
        choose(false, &[a, b], front, false, false),
        Some(Click::Activate(b))
    );
    assert_eq!(
        choose(false, &[a, b], front, false, true),
        Some(Click::Minimize(b))
    );
    assert_eq!(
        choose(false, &[a, b], front, true, false),
        Some(Click::Launch)
    );
}

#[test]
fn closing_spares_the_other_screens() {
    let windows = vec![WindowHandle(1), WindowHandle(2)];
    let own = Aimed {
        windows: windows.clone(),
        local: true,
    };
    assert_eq!(closable(own), windows);
    let elsewhere = Aimed {
        windows,
        local: false,
    };
    assert!(closable(elsewhere).is_empty());
}

#[test]
fn a_dock_counts_the_windows_it_aims_at() {
    let groups = group(&[exe(1, CHROME), exe(2, CHROME), exe(3, CHROME)]);
    let mut running = Running::default();
    let chrome = AppKey::exe(CHROME);
    let own = |screen| DockScope::Screen(monitor(screen).unwrap());
    assert_eq!(running.count(&chrome, &DockScope::All), 0);
    place(&mut running, &[(1, 1), (2, 2), (3, 2)]);
    running.news(&groups);
    assert_eq!(running.count(&chrome, &DockScope::All), 3);
    assert_eq!(running.count(&chrome, &own(1)), 1);
    assert_eq!(running.count(&chrome, &own(2)), 2);
    // None on its screen: all of them.
    assert_eq!(running.count(&chrome, &own(3)), 3);
    assert_eq!(running.count(&AppKey::aumid(CALC), &own(1)), 0);
}

#[test]
fn attention_ends_when_its_window_is_in_front_or_gone() {
    let mut running = Running::default();
    running.attention.flash(1, None);
    running.attention.flash(2, None);
    running.update_attention(Some(WindowHandle(1)), |w| w != WindowHandle(2));
    let groups = group(&[exe(1, r"C:\a.exe"), exe(2, r"C:\b.exe")]);
    assert!(running.apps(&groups).iter().all(|a| !a.attention()));
}

/// Records each of `windows` on its screen, whose identifier is `m<screen>`.
fn place(running: &mut Running, windows: &[(isize, isize)]) {
    let found = windows
        .iter()
        .map(|&(w, screen)| (WindowHandle(w), Screen(screen)))
        .collect();
    running.screens.read(found, |s| monitor(s.0));
}

fn monitor(screen: isize) -> Option<MonitorId> {
    Some(MonitorId(format!("m{screen}")))
}

#[test]
fn apps_carry_each_window_s_screen_and_attention() {
    let consent = berth_shell::consent_path();
    let groups = group(&[
        exe(1, CHROME),
        exe(2, CHROME),
        exe(3, CHROME),
        exe(4, &consent),
    ]);
    let mut running = Running::default();
    place(&mut running, &[(1, 1), (2, 2), (4, 2)]);
    running.attention.flash(2, None);
    let apps = running.apps(&groups);
    let window = |monitor, attention| RunningWindow { monitor, attention };
    assert_eq!(
        apps[0].windows,
        [
            window(monitor(1), false),
            window(monitor(2), true),
            // Its screen could not be read.
            window(None, false),
        ]
    );
    // The prompt's windows always ask.
    assert_eq!(apps[1].windows, [window(monitor(2), true)]);
}

#[test]
fn a_window_changing_screen_is_news_for_the_core() {
    let groups = group(&[exe(1, CHROME), aumid(2, CALC)]);
    let mut running = Running {
        front: Some(WindowHandle(1)),
        ..Running::default()
    };
    place(&mut running, &[(1, 1), (2, 1)]);
    let given = running.news(&groups).unwrap();
    assert_eq!(given.active_key, Some(AppKey::exe(CHROME)));
    assert_eq!(given.active_monitor, monitor(1));
    assert_eq!(running.news(&groups), None);

    // The window behind: only its own monitor changes.
    place(&mut running, &[(1, 1), (2, 2)]);
    let given = running.news(&groups).unwrap();
    assert_eq!(given.apps[1].windows[0].monitor, monitor(2));
    assert_eq!(given.active_monitor, monitor(1));

    place(&mut running, &[(1, 2), (2, 2)]);
    assert_eq!(running.news(&groups).unwrap().active_monitor, monitor(2));
}

#[test]
fn the_elevation_prompt_has_no_preview() {
    let prompt = AppKey::exe(&berth_shell::consent_path());
    assert_eq!(super::actions::previewable(&prompt, 1), 0);
    assert_eq!(super::actions::previewable(&AppKey::exe(r"C:\a.exe"), 1), 1);
}
