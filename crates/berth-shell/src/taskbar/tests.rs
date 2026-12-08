//! Tests of [`super`]: the pure helpers, and a bench test that needs a real window.

use std::time::{Duration, Instant};

use windows::core::w;
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, RegisterClassW, WINDOW_EX_STYLE, WNDCLASSW,
    WS_POPUP,
};

use super::watch::{reasserts_autohide, Schedule};
use super::*;

#[test]
fn both_taskbar_classes_are_recognised() {
    assert!(is_taskbar_class("Shell_TrayWnd"));
    assert!(is_taskbar_class("Shell_SecondaryTrayWnd"));
    assert!(!is_taskbar_class("Shell_TrayWnd2"));
    assert!(!is_taskbar_class("shell_traywnd"));
    assert!(!is_taskbar_class("Progman"));
}

#[test]
fn a_re_hide_turns_auto_hide_back_on_when_it_is_off() {
    assert!(reasserts_autohide(1, || false));
    assert!(!reasserts_autohide(2, || true));
}

#[test]
fn nothing_hidden_asks_nothing_of_the_taskbar() {
    assert!(!reasserts_autohide(0, || panic!("asked without a re-hide")));
}

/// Times, in ms after `start`, at which `schedule` asks for a check, until it is done.
fn check_times(schedule: &mut Schedule, start: Instant) -> Vec<u128> {
    let mut now = start;
    let mut times = Vec::new();
    loop {
        if schedule.take_due(now) {
            times.push((now - start).as_millis());
        }
        match schedule.next_wait(now) {
            Some(wait) => now += wait,
            None => return times,
        }
    }
}

#[test]
fn a_show_is_followed_by_checks_at_growing_intervals() {
    let start = Instant::now();
    let mut schedule = Schedule::default();
    schedule.restart(start);
    assert_eq!(
        check_times(&mut schedule, start),
        [0, 50, 100, 150, 200, 250, 300, 350, 400, 450, 700, 1200, 2200, 4200]
    );
}

#[test]
fn a_new_show_starts_the_checks_again() {
    let start = Instant::now();
    let mut schedule = Schedule::default();
    schedule.restart(start);
    let later = start + Duration::from_millis(1000);
    assert!(schedule.take_due(later));
    schedule.restart(later);
    assert_eq!(
        check_times(&mut schedule, later),
        [0, 50, 100, 150, 200, 250, 300, 350, 400, 450, 700, 1200, 2200, 4200]
    );
}

#[test]
fn checks_already_past_are_taken_once() {
    let start = Instant::now();
    let mut schedule = Schedule::default();
    schedule.restart(start);
    let late = start + Duration::from_millis(500);
    assert!(schedule.take_due(late));
    assert!(!schedule.take_due(late));
    assert_eq!(schedule.next_wait(late), Some(Duration::from_millis(200)));
}

#[test]
fn an_idle_schedule_asks_for_nothing() {
    let mut schedule = Schedule::default();
    let now = Instant::now();
    assert!(!schedule.take_due(now));
    assert_eq!(schedule.next_wait(now), None);
}

/// # Safety
/// Called by Windows on the test thread for the test's window.
unsafe extern "system" fn plain_proc(w: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // SAFETY: forwards the arguments Windows gave us unchanged.
    unsafe { DefWindowProcW(w, m, wp, lp) }
}

#[test]
#[ignore = "bench: needs the owner's desktop"]
fn own_windows_are_never_listed_as_taskbars() {
    // SAFETY: static strings; `plain_proc` matches WNDPROC for the program's lifetime; the
    // window is hidden and destroyed on this thread before the test ends.
    let own = unsafe {
        let instance = HINSTANCE(GetModuleHandleW(None).unwrap().0);
        let wc = WNDCLASSW {
            lpfnWndProc: Some(plain_proc),
            hInstance: instance,
            lpszClassName: w!("Shell_TrayWnd"),
            ..Default::default()
        };
        RegisterClassW(&wc);
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("Shell_TrayWnd"),
            w!("Berth test tray"),
            WS_POPUP,
            0,
            0,
            10,
            10,
            None,
            None,
            Some(instance),
            None,
        )
        .unwrap()
    };
    let listed = taskbars();
    // SAFETY: created above on this thread, destroyed once.
    let _ = unsafe { DestroyWindow(own) };
    assert!(!listed.contains(&WindowHandle(own.0 as isize)));
}
