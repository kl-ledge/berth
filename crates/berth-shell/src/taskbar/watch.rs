//! The thread that keeps the native taskbar hidden: what makes it look, and when.
//!
//! A WinEvent hook on `EVENT_OBJECT_SHOW`, for taskbar windows only, hides them at once
//! and starts a series of checks ([`Schedule`]), because Explorer may show a taskbar
//! again just after it was hidden (not documented: observed, and the re-hide delays are
//! measured on the bench of ADR 0005). A 500 ms sweep catches what the hook misses. The
//! hook waits for SHOW, not CREATE: Seelen UI notes that changing a taskbar's state while
//! Explorer creates it can crash Explorer.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::io;
use std::sync::{mpsc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, KillTimer, PeekMessageW, PostThreadMessageW, SetTimer,
    EVENT_OBJECT_SHOW, MSG, OBJID_WINDOW, PM_NOREMOVE, WINEVENT_OUTOFCONTEXT,
    WINEVENT_SKIPOWNPROCESS, WM_APP, WM_TIMER,
};

use super::{auto_hides, hide_visible, is_foreign_taskbar, set_autohide};
use crate::log::log_line;
use crate::WindowHandle;

/// Pauses, in ms, between the checks that follow a show of the taskbar; the first check
/// is immediate.
const CHECK_PAUSES_MS: [u64; 14] = [0, 50, 50, 50, 50, 50, 50, 50, 50, 50, 250, 500, 1000, 2000];

/// Period of the sweep that catches a show the hook missed.
const SWEEP_MS: u32 = 500;

/// Thread message: hide the taskbars of a restarted Explorer.
const WM_HIDE_AGAIN: u32 = WM_APP + 1;
/// Thread message: stop watching.
const WM_STOP: u32 = WM_APP + 2;

/// When the next checks are due after the last show of a taskbar. Pure.
#[derive(Debug, Default)]
pub(super) struct Schedule {
    due: VecDeque<Instant>,
}

impl Schedule {
    /// Plans the checks of [`CHECK_PAUSES_MS`] from `now`, dropping those still pending.
    pub(super) fn restart(&mut self, now: Instant) {
        self.due.clear();
        let mut at = now;
        for pause in CHECK_PAUSES_MS {
            at += Duration::from_millis(pause);
            self.due.push_back(at);
        }
    }

    /// Whether a check is due at `now`; checks overdue together count as one.
    pub(super) fn take_due(&mut self, now: Instant) -> bool {
        let mut any = false;
        while self.due.front().is_some_and(|&at| at <= now) {
            self.due.pop_front();
            any = true;
        }
        any
    }

    /// How long from `now` until the next check; `None` once none is planned.
    pub(super) fn next_wait(&self, now: Instant) -> Option<Duration> {
        self.due
            .front()
            .map(|&at| at.saturating_duration_since(now))
    }
}

/// The running watch thread.
pub(super) struct Watch {
    thread_id: u32,
    thread: Option<JoinHandle<()>>,
}

impl Watch {
    /// Starts the thread, its hook and its sweep.
    ///
    /// # Errors
    /// Fails when the thread or its hook cannot be created.
    pub(super) fn spawn() -> io::Result<Watch> {
        let (ready, started) = mpsc::channel();
        let thread = thread::Builder::new()
            .name("berth-shell-taskbar".into())
            .spawn(move || run(ready))?;
        match started.recv() {
            Ok(Ok(thread_id)) => Ok(Watch {
                thread_id,
                thread: Some(thread),
            }),
            Ok(Err(e)) => {
                let _ = thread.join();
                Err(e)
            }
            Err(_) => {
                let _ = thread.join();
                Err(io::Error::other("taskbar watch thread ended early"))
            }
        }
    }

    /// Asks the thread to hide the taskbars of a restarted Explorer.
    pub(super) fn hide_again(&self) {
        self.post(WM_HIDE_AGAIN);
    }

    /// Stops the thread and waits for it; does nothing the second time.
    pub(super) fn stop(&mut self) {
        if let Some(thread) = self.thread.take() {
            self.post(WM_STOP);
            let _ = thread.join();
        }
    }

    fn post(&self, message: u32) {
        // SAFETY: posting to a thread id touches no memory of ours; if the thread has
        // ended, the call fails.
        let _ = unsafe { PostThreadMessageW(self.thread_id, message, WPARAM(0), LPARAM(0)) };
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.stop();
    }
}

/// What the thread knows between messages; only its hook and its loop touch it.
#[derive(Default)]
struct State {
    schedule: Schedule,
    /// Timer of the next scheduled check, 0 when none.
    check_timer: usize,
}

/// When a taskbar last showed (or may have); read from other threads by
/// [`last_show`]. There is one watch per process.
static LAST_SHOW: Mutex<Option<Instant>> = Mutex::new(None);

/// When a taskbar last showed, as the watch saw it; `None` before the first show.
pub(super) fn last_show() -> Option<Instant> {
    *LAST_SHOW.lock().unwrap_or_else(PoisonError::into_inner)
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

/// Body of the watch thread: set up, report readiness, serve messages until `WM_STOP`.
fn run(ready: mpsc::Sender<io::Result<u32>>) {
    let mut msg = MSG::default();
    // A thread has no message queue until it calls a message function; PostThreadMessageW
    // fails before that. Source:
    // <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-postthreadmessagew>
    // SAFETY: `msg` is a valid MSG owned by this frame.
    let _ = unsafe { PeekMessageW(&mut msg, None, 0, 0, PM_NOREMOVE) };
    // WINEVENT_OUTOFCONTEXT delivers events on this thread, through its message loop.
    // SAFETY: `on_show` matches WINEVENTPROC and lives for the whole program.
    let hook = unsafe {
        SetWinEventHook(
            EVENT_OBJECT_SHOW,
            EVENT_OBJECT_SHOW,
            None,
            Some(on_show),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        )
    };
    if hook.is_invalid() {
        let _ = ready.send(Err(io::Error::last_os_error()));
        return;
    }
    // SAFETY: a thread timer without callback arrives as WM_TIMER in this thread's queue.
    let sweep = unsafe { SetTimer(None, 0, SWEEP_MS, None) };
    // SAFETY: takes no arguments.
    let _ = ready.send(Ok(unsafe { GetCurrentThreadId() }));
    serve(sweep);
    // SAFETY: the timers and the hook were created on this thread and are released once.
    unsafe {
        let _ = KillTimer(None, sweep);
        let check = STATE.with_borrow(|s| s.check_timer);
        if check != 0 {
            let _ = KillTimer(None, check);
        }
        let _ = UnhookWinEvent(hook);
    }
}

/// Runs the message loop until `WM_STOP`, `WM_QUIT` or an error.
fn serve(sweep: usize) {
    let mut msg = MSG::default();
    loop {
        // SAFETY: `msg` is a valid MSG owned by this frame. GetMessageW returns -1 on
        // error, which must end the loop rather than spin.
        let got = unsafe { GetMessageW(&mut msg, None, 0, 0) }.0;
        if got == 0 || got == -1 {
            return;
        }
        match (msg.hwnd.is_invalid(), msg.message) {
            (true, WM_STOP) => return,
            (true, WM_HIDE_AGAIN) => {
                if !auto_hides() {
                    set_autohide(true);
                }
                shown(Instant::now(), "after an Explorer restart");
            }
            (true, WM_TIMER) if msg.wParam.0 == sweep => check("by the 500 ms sweep"),
            (true, WM_TIMER) if msg.wParam.0 == STATE.with_borrow(|s| s.check_timer) => {
                run_due(Instant::now(), "on a scheduled check");
            }
            // SAFETY: `msg` was just filled by GetMessageW; WinEvents and window
            // messages go through their usual dispatch.
            _ => unsafe {
                DispatchMessageW(&msg);
            },
        }
    }
}

/// # Safety
/// Called by Windows on the watch thread, through its message loop.
unsafe extern "system" fn on_show(
    _: HWINEVENTHOOK,
    _: u32,
    window: HWND,
    object: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    if object == OBJID_WINDOW.0 && is_foreign_taskbar(WindowHandle(window.0 as isize)) {
        shown(Instant::now(), "as it showed");
    }
}

/// A taskbar showed (or may have) at `now`: check at once, then on the schedule.
fn shown(now: Instant, why: &str) {
    STATE.with_borrow_mut(|s| s.schedule.restart(now));
    *LAST_SHOW.lock().unwrap_or_else(PoisonError::into_inner) = Some(now);
    run_due(now, why);
}

/// Hides the taskbars if a scheduled check is due at `now`, then sets the timer of the
/// next one.
fn run_due(now: Instant, why: &str) {
    let due = STATE.with_borrow_mut(|s| s.schedule.take_due(now));
    if due {
        check(why);
    }
    let (old, wait) = STATE.with_borrow(|s| (s.check_timer, s.schedule.next_wait(now)));
    // SAFETY: thread timers of this thread, without callback; KillTimer of a timer that
    // already fired is harmless.
    let timer = unsafe {
        if old != 0 {
            let _ = KillTimer(None, old);
        }
        wait.map_or(0, |wait| {
            SetTimer(None, 0, wait.as_millis().max(1) as u32, None)
        })
    };
    STATE.with_borrow_mut(|s| s.check_timer = timer);
}

/// Whether to turn auto-hide back on after a check hid `hidden` taskbars; `auto_hides`
/// is asked only when something was hidden.
pub(super) fn reasserts_autohide(hidden: usize, auto_hides: impl FnOnce() -> bool) -> bool {
    hidden > 0 && !auto_hides()
}

/// Hides every visible taskbar and logs it, with the time since the last show.
///
/// A taskbar shown again with auto-hide off would keep reserving its space while hidden:
/// a Berth that quits just after this one started turns auto-hide off as it gives the
/// taskbar back. So a check that hid something turns auto-hide back on; the state from
/// before Berth stays in the marker and is restored at the exit.
fn check(why: &str) {
    let hidden = hide_visible();
    if reasserts_autohide(hidden, auto_hides) {
        set_autohide(true);
    }
    if hidden > 0 {
        let since = last_show().map(|at| at.elapsed().as_millis());
        log_line(&format!(
            "taskbar: hid {hidden} bar(s) {why}, {} ms after the last show event",
            since.map_or("no".into(), |ms| ms.to_string())
        ));
    }
}
