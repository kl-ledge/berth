//! Who gets the foreground once « Fermer la fenêtre » has closed the window in front.
//!
//! The menu gives the target the foreground, then asks it to close. When it goes, Windows
//! activates the topmost window left, Berth's bar (integration bench 2: the bar still held
//! the foreground 1 s later). As Windows does when the user closes a window, the next
//! window of the same application comes in front, else the window below.

use std::thread;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowLongW, IsIconic, IsWindow, GWL_EXSTYLE, WS_EX_TOOLWINDOW,
};

use super::shell::is_shell_class;
use super::{listed_title, sibling_windows};
use crate::focus::{foreground_window, give_foreground, is_own_window};
use crate::fullscreen::{class_name, is_cloaked};
use crate::WindowHandle;

/// How long the closed window has to go; past it (a « save? » dialog), it is left alone.
const CLOSE_WAIT: Duration = Duration::from_secs(2);
const POLL: Duration = Duration::from_millis(50);

/// The window to bring in front after a close: the first of `siblings` that `may_take`
/// the foreground (topmost first), else `below`.
pub(super) fn next_in_front(
    siblings: &[WindowHandle],
    may_take: impl Fn(WindowHandle) -> bool,
    below: Option<WindowHandle>,
) -> Option<WindowHandle> {
    siblings.iter().copied().find(|&w| may_take(w)).or(below)
}

/// Whether a window may get the foreground after a close: still open and not minimized.
pub(super) fn takes_foreground(open: bool, minimized: bool) -> bool {
    open && !minimized
}

/// Whether to hand the foreground on: only once the closed window is gone, and only from
/// one of Berth's windows (or none), never from what the application showed instead.
pub(super) fn hands_on(closed_gone: bool, foreground_is_ours: bool) -> bool {
    closed_gone && foreground_is_ours
}

/// After a close was asked of `closed`: waits for it to go, then brings in front the next
/// window of its application, else the window below. `siblings` were listed before the
/// close, topmost first. May block up to [`CLOSE_WAIT`].
pub(super) fn hand_on(closed: WindowHandle, siblings: &[WindowHandle]) {
    let start = Instant::now();
    let is_open = |w: WindowHandle| {
        // SAFETY: a window handle by value; a stale handle answers false.
        unsafe { IsWindow(Some(w.hwnd())) }.as_bool()
    };
    while is_open(closed) && start.elapsed() < CLOSE_WAIT {
        thread::sleep(POLL);
    }
    let ours = foreground_window().is_none_or(is_own_window);
    if !hands_on(!is_open(closed), ours) {
        return;
    }
    let others: Vec<WindowHandle> = siblings.iter().copied().filter(|&w| w != closed).collect();
    let may_take = |w: WindowHandle| takes_foreground(is_open(w), is_minimized(w));
    if let Some(next) = next_in_front(&others, may_take, window_below()) {
        give_foreground(next);
    }
}

fn is_minimized(window: WindowHandle) -> bool {
    // SAFETY: a window handle by value; a stale handle answers false.
    unsafe { IsIconic(window.hwnd()) }.as_bool()
}

/// The windows of `closed`'s application, topmost first, `closed` included.
pub(super) fn siblings_of(closed: WindowHandle) -> Vec<WindowHandle> {
    sibling_windows(closed)
        .into_iter()
        .map(|w| w.window)
        .collect()
}

/// The topmost window a user could switch to: visible, titled, unowned, not minimized, not
/// a tool window, not cloaked, not the shell's, not Berth's.
fn window_below() -> Option<WindowHandle> {
    let mut found: Option<WindowHandle> = None;
    // SAFETY: the callback receives the pointer to `found`, which outlives the call; it
    // runs on this thread, inside EnumWindows.
    let _ = unsafe { EnumWindows(Some(first_eligible), LPARAM(&mut found as *mut _ as isize)) };
    found
}

/// # Safety
/// Called by `EnumWindows` with the `LPARAM` made in [`window_below`].
unsafe extern "system" fn first_eligible(hwnd: HWND, lparam: LPARAM) -> windows::core::BOOL {
    // SAFETY: `lparam` is the `Option<WindowHandle>` pointer of `window_below`.
    let found = unsafe { &mut *(lparam.0 as *mut Option<WindowHandle>) };
    let window = WindowHandle(hwnd.0 as isize);
    // SAFETY: a window handle by value; a stale handle yields 0.
    let tool = unsafe { GetWindowLongW(hwnd, GWL_EXSTYLE) } as u32 & WS_EX_TOOLWINDOW.0 != 0;
    let eligible = !tool
        && !is_minimized(window)
        && !is_own_window(window)
        && !is_cloaked(hwnd)
        && !is_shell_class(&class_name(hwnd))
        && listed_title(hwnd).is_some();
    if eligible {
        *found = Some(window);
    }
    (!eligible).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: WindowHandle = WindowHandle(1);
    const B: WindowHandle = WindowHandle(2);
    const BELOW: WindowHandle = WindowHandle(9);

    #[test]
    fn the_next_window_of_the_application_comes_first() {
        assert_eq!(next_in_front(&[A, B], |_| true, Some(BELOW)), Some(A));
        assert_eq!(next_in_front(&[A, B], |w| w == B, Some(BELOW)), Some(B));
    }

    #[test]
    fn without_another_window_of_it_the_window_below_comes() {
        assert_eq!(next_in_front(&[A], |_| false, Some(BELOW)), Some(BELOW));
        assert_eq!(next_in_front(&[], |_| true, None), None);
    }

    #[test]
    fn a_minimized_window_never_gets_the_foreground() {
        // Giving it the foreground would leave a minimized window active, with nothing seen.
        assert!(takes_foreground(true, false));
        assert!(!takes_foreground(true, true));
        assert!(!takes_foreground(false, false));
        let minimized = |w: WindowHandle| w == A;
        assert_eq!(
            next_in_front(
                &[A, B],
                |w| takes_foreground(true, minimized(w)),
                Some(BELOW)
            ),
            Some(B)
        );
    }

    #[test]
    fn the_foreground_moves_on_only_from_berth_once_the_window_is_gone() {
        assert!(hands_on(true, true));
        // A « save? » dialog keeps the window and the foreground.
        assert!(!hands_on(false, true));
        assert!(!hands_on(true, false));
    }
}
