//! Tests of [`super`].

use super::*;
use windows::Win32::UI::WindowsAndMessaging::{WS_POPUP, WS_THICKFRAME};

#[test]
fn covering_within_one_pixel_counts() {
    let monitor = (0, 0, 3840, 2160);
    assert!(covers((-1, -1, 3842, 2162), monitor));
    assert!(covers((1, 0, 3839, 2160), monitor));
    assert!(!covers((2, 0, 3838, 2160), monitor));
}

#[test]
fn fullscreen_means_covering_the_whole_monitor() {
    let monitor = (0, 0, 3840, 2160);
    assert!(covers((0, 0, 3840, 2160), monitor));
    assert!(covers((-8, -8, 3856, 2176), monitor));
    assert!(!covers((0, 0, 3840, 2100), monitor));
    assert!(!covers((-2160, 0, 2160, 3840), monitor));
}

#[test]
fn a_maximized_window_with_a_caption_is_never_fullscreen() {
    // With the taskbar hidden and no app bar reserved, a maximized window covers its whole
    // monitor (bench B5); a fullscreen browser or game drops its caption.
    assert!(is_maximized_window(WS_CAPTION.0 | WS_THICKFRAME.0, true));
    assert!(!is_maximized_window(WS_POPUP.0, true));
    assert!(!is_maximized_window(WS_CAPTION.0, false));
}

#[test]
fn layered_transparent_windows_never_count() {
    assert!(is_click_through(WS_EX_LAYERED.0 | WS_EX_TRANSPARENT.0));
    assert!(!is_click_through(WS_EX_LAYERED.0));
    assert!(!is_click_through(WS_EX_TRANSPARENT.0));
    assert!(!is_click_through(0));
}

#[test]
fn the_shell_window_is_the_desktop() {
    // Read only: the shell's desktop window is Progman.
    // SAFETY: takes no arguments.
    let shell = unsafe { GetShellWindow() };
    assert!(is_desktop(WindowHandle(shell.0 as isize)));
    assert!(!is_desktop(WindowHandle(0)));
}

#[test]
fn desktop_classes_are_progman_and_workerw() {
    assert!(is_desktop_class("Progman"));
    assert!(is_desktop_class("WorkerW"));
    assert!(!is_desktop_class("Chrome_WidgetWin_1"));
}

#[test]
fn search_and_start_menu_hosts_are_excluded_by_file_name() {
    assert!(is_shell_host(
        r"C:\Windows\SystemApps\MicrosoftWindows.Client.CBS_cw5n1h2txyewy\SearchHost.exe"
    ));
    assert!(is_shell_host(r"C:\X\startmenuexperiencehost.EXE"));
    assert!(!is_shell_host(r"C:\Program Files\Edge\msedge.exe"));
    assert!(!is_shell_host(r"C:\X\NotSearchHost.exe"));
}

#[test]
fn an_unchanged_observation_is_sent_once() {
    let mut tracker = Tracker::default();
    assert!(tracker.record(1, Some("a".into())));
    assert!(!tracker.record(1, Some("a".into())));
    assert!(tracker.record(1, None));
    assert!(!tracker.record(1, None));
    assert!(tracker.record(2, None));
    assert!(tracker.record(1, None));
}

#[test]
fn a_displaced_fullscreen_window_is_rechecked_when_the_other_goes() {
    let mut tracker = Tracker::default();
    tracker.record(1, Some("a".into()));
    tracker.record(2, Some("a".into()));
    assert!(tracker.is_covering(2));
    tracker.record(2, None);
    assert!(!tracker.is_covering(2));
    assert_eq!(tracker.to_recheck(2, Some(3)), vec![1, 3]);
    assert_eq!(tracker.to_recheck(2, Some(1)), vec![1]);
}

#[test]
fn the_last_fullscreen_window_going_rechecks_the_foreground() {
    let mut tracker = Tracker::default();
    tracker.record(1, Some("a".into()));
    tracker.record(1, None);
    assert_eq!(tracker.to_recheck(1, Some(3)), vec![3]);
    assert_eq!(tracker.to_recheck(1, None), Vec::<isize>::new());
}

#[test]
fn the_window_that_went_is_never_rechecked_even_in_front() {
    let mut tracker = Tracker::default();
    tracker.record(1, Some("a".into()));
    tracker.record(2, Some("b".into()));
    tracker.record(2, None);
    assert_eq!(tracker.to_recheck(2, Some(2)), vec![1]);
    assert_eq!(tracker.to_recheck(1, Some(1)), Vec::<isize>::new());
}

#[test]
fn a_hidden_or_cloaked_covering_window_releases_its_monitor() {
    let mut tracker = Tracker::default();
    tracker.record(1, Some("a".into()));
    tracker.record(2, Some("b".into()));
    assert_eq!(tracker.release(2, Some(3)), Some(vec![1, 3]));
    assert!(!tracker.is_covering(2));
    assert_eq!(tracker.release(2, Some(3)), None);
    assert_eq!(tracker.release(9, None), None);
}

#[test]
fn a_hidden_window_covering_a_monitor_does_not_count() {
    let primary = crate::monitors().into_iter().find(|m| m.primary).unwrap();
    let window = crate::desktop_layer::tests::test_window(0, primary.bounds);
    let covered = covered_monitor(window.hwnd());
    crate::desktop_layer::tests::destroy(window);
    assert_eq!(covered, None);
}
