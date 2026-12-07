//! Coalesces the changes of the window list into [`ShellEvent::WindowsChanged`]: one event
//! [`SETTLE`] after the last change of a burst.
//!
//! [`Debounce`] decides, with time passed in; the listener's timer only wakes it. It also
//! remembers which windows were listed at the last report, so that a window gone before
//! its event is handled can still be recognised. Which WinEvents count as a change is
//! `win_events`'s to say.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer};

use super::emit;
use crate::task_windows::listed_handles;
use crate::ShellEvent;

/// Quiet time after the last change before the event is sent.
pub(super) const SETTLE: Duration = Duration::from_millis(150);

/// The listener's timer id for [`SETTLE`]; the displays' debounce uses 1.
pub(super) const TIMER: usize = 2;

/// When to report after a burst of notices. Pure: time is passed in.
#[derive(Debug, Default)]
pub(super) struct Debounce {
    due: Option<Instant>,
}

impl Debounce {
    /// A change happened at `now`: the report moves to [`SETTLE`] after it.
    pub(super) fn notice(&mut self, now: Instant) {
        self.due = Some(now + SETTLE);
    }

    /// Whether the report is due at `now`; when it is, it is consumed. Otherwise the wait
    /// left, if a report is planned.
    pub(super) fn fire(&mut self, now: Instant) -> Result<(), Option<Duration>> {
        match self.due {
            Some(due) if due <= now => {
                self.due = None;
                Ok(())
            }
            due => Err(due.map(|due| due - now)),
        }
    }
}

thread_local! {
    static LISTENER: Cell<isize> = const { Cell::new(0) };
    static DEBOUNCE: RefCell<Debounce> = RefCell::new(Debounce::default());
    static LISTED: RefCell<HashSet<isize>> = RefCell::new(HashSet::new());
}

/// Remembers the listener's window, which owns the timer, and the windows listed now; call
/// it on the listener thread.
pub(super) fn set_listener(window: HWND) {
    LISTENER.set(window.0 as isize);
    refresh_listed();
}

/// Whether `window` was listed at the last report (or at the listener's start).
pub(super) fn was_listed(window: HWND) -> bool {
    LISTED.with_borrow(|listed| listed.contains(&(window.0 as isize)))
}

fn refresh_listed() {
    let now: HashSet<isize> = listed_handles().into_iter().collect();
    LISTED.set(now);
}

/// The window list changed: (re)arms the timer for one event after the burst.
pub(super) fn notice() {
    DEBOUNCE.with_borrow_mut(|d| d.notice(Instant::now()));
    arm(SETTLE);
}

/// The timer went off: sends the event if the burst is over, else waits for the rest.
pub(super) fn on_timer(window: HWND) {
    match DEBOUNCE.with_borrow_mut(|d| d.fire(Instant::now())) {
        Ok(()) => {
            // SAFETY: the timer belongs to `window`, on this thread.
            let _ = unsafe { KillTimer(Some(window), TIMER) };
            refresh_listed();
            emit(ShellEvent::WindowsChanged);
        }
        Err(Some(left)) => arm(left),
        Err(None) => {
            // SAFETY: as above.
            let _ = unsafe { KillTimer(Some(window), TIMER) };
        }
    }
}

/// SetTimer with an existing id replaces that timer, so each notice restarts the wait.
/// Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-settimer>
fn arm(wait: Duration) {
    let window = LISTENER.get();
    if window == 0 {
        return;
    }
    let ms = u32::try_from(wait.as_millis()).unwrap_or(u32::MAX).max(1);
    // SAFETY: the listener's own window, on its thread; no callback, so WM_TIMER arrives.
    unsafe { SetTimer(Some(HWND(window as *mut _)), TIMER, ms, None) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn burst_is_coalesced() {
        let t0 = Instant::now();
        let ms = Duration::from_millis;
        let mut d = Debounce::default();
        let mut sent = 0;
        for at in [0, 25, 50, 75, 100] {
            d.notice(t0 + ms(at));
            if d.fire(t0 + ms(at)).is_ok() {
                sent += 1;
            }
        }
        assert_eq!(d.fire(t0 + ms(200)), Err(Some(ms(50))));
        assert_eq!(d.fire(t0 + ms(250)), Ok(()));
        sent += 1;
        assert_eq!(sent, 1);
        assert_eq!(d.fire(t0 + ms(400)), Err(None));
    }
}
