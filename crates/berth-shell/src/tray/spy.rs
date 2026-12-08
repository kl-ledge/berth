//! The spy window: its thread, its window procedure and what it passes on to Explorer.
//!
//! Everything here runs on the tray thread. The window procedure may be entered again
//! while it waits on Explorer (a thread that sends a message still serves the messages
//! sent to it), so no `RefCell` borrow is held across [`forward`] or the event callback.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::io;
use std::rc::Rc;
use std::sync::mpsc::{Receiver, Sender};
use std::time::Instant;

use berth_core::bar::{Sweep, RESTART_CALL_LOG_CAP};
use windows::core::w;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::{
    DefWindowProcW, DispatchMessageW, GetMessageW, PeekMessageW, PostMessageW,
    RegisterWindowMessageW, SetTimer, MSG, PM_NOREMOVE, WM_APP, WM_COPYDATA, WM_TIMER,
};

use super::data::{forwards_posted, CopyData, Entry};
use super::notify::copy_data;
use super::relay::explorer_tray;
use super::restart::{finish_retry, finish_sweep, mark_restart, prune_gone, RETRY_TIMER};
use super::window::{self, keep_on_top, PRUNE_TIMER, TOPMOST_TIMER};
use super::{click, TrayClick, TrayEvent, TrayIconId};
use crate::log::log_line;
use crate::taskbar::rebroadcast_taskbar_created;

/// Thread message: requests wait in the channel.
pub(super) const WM_REQUESTS: u32 = WM_APP + 1;
/// How long the applications have to answer Berth's broadcast before the icons not sent
/// since the restart are dropped.
const SWEEP_MS: u32 = 5000;
/// Longest sweep started by Explorer's own broadcast, past Berth's longest wait before
/// asking (15 s) and its answer time.
const LONGEST_SWEEP_MS: u32 = 30_000;
/// The timer that ends a sweep.
pub(super) const SWEEP_TIMER: usize = 2;

/// Thread message: destroy the spy and end the thread.
pub(super) const WM_STOP: u32 = WM_APP + 2;

/// What the owner of the [`super::TrayHost`] asks the tray thread to do.
pub(super) enum Request {
    /// Send a click to an icon.
    Click(TrayIconId, TrayClick, (i32, i32)),
    /// Explorer restarted: mark the icons known now (see [`Sweep`]).
    MarkRestart,
    /// Ask the applications for their icons again, then drop those not sent since the
    /// restart.
    Recollect,
}

/// The owner's event callback, shared so that it can be called without holding a borrow.
type OnEvent = Rc<dyn Fn(TrayEvent)>;

thread_local! {
    pub(super) static ICONS: RefCell<HashMap<TrayIconId, Entry>> = RefCell::new(HashMap::new());
    static ON_EVENT: RefCell<Option<OnEvent>> = const { RefCell::new(None) };
    static TASKBAR_CREATED: Cell<u32> = const { Cell::new(0) };
    pub(super) static SWEEP: RefCell<Sweep> = RefCell::new(Sweep::default());
    /// Lines of `tray: restart call` still allowed in the sweep under way.
    static TRACE_LEFT: Cell<usize> = const { Cell::new(0) };
    /// When the sweep under way started, for the `+{ms}` of a restart-trace line.
    static SWEEP_AT: Cell<Option<Instant>> = const { Cell::new(None) };
    /// Clock of this thread: icon ages are milliseconds since the first read.
    static TRAY_CLOCK: Instant = Instant::now();
    /// The spy window now; [`Request::Recollect`] replaces it.
    static SPY: Cell<HWND> = Cell::new(HWND::default());
    /// Set while the spy broadcasts `TaskbarCreated`: a broadcast reaches the sender's own
    /// windows during the call.
    static OWN_BROADCAST: Cell<bool> = const { Cell::new(false) };
}

/// Body of the tray thread: create the spy, report readiness, ask the applications for
/// their icons, serve messages until [`WM_STOP`], then give the icons back to Explorer.
pub(super) fn run(
    on_event: Box<dyn Fn(TrayEvent) + Send>,
    requests: &Receiver<Request>,
    ready: &Sender<io::Result<u32>>,
) {
    // Icons are encoded by WinRT on this thread; the MTA needs no message pumping for it.
    // SAFETY: called once on this thread, balanced by CoUninitialize below when it succeeded.
    let com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
    let mut msg = MSG::default();
    // A thread has no message queue until it calls a message function; PostThreadMessageW
    // fails before that.
    // SAFETY: `msg` is a valid MSG owned by this frame.
    let _ = unsafe { PeekMessageW(&mut msg, None, 0, 0, PM_NOREMOVE) };
    // SAFETY: a static string.
    TASKBAR_CREATED.set(unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) });
    match window::create(Some(window_proc)) {
        Ok(window) => {
            SPY.set(window);
            ON_EVENT.set(Some(Rc::from(on_event as Box<dyn Fn(TrayEvent)>)));
            // SAFETY: takes no arguments.
            let _ = ready.send(Ok(unsafe { GetCurrentThreadId() }));
            log_line(&format!(
                "tray: spy window up, Explorer tray {}",
                if explorer_tray().is_some() {
                    "found"
                } else {
                    "missing"
                }
            ));
            broadcast();
            serve(requests);
            window::destroy(SPY.get());
            ON_EVENT.set(None);
            // With the spy gone, the applications give their icons to Explorer alone.
            broadcast();
            log_line("tray: spy window down");
        }
        Err(e) => {
            let _ = ready.send(Err(e));
        }
    }
    if com {
        // SAFETY: no WinRT object outlives the calls that made them on this thread.
        unsafe { CoUninitialize() };
    }
}

/// Runs the message loop until [`WM_STOP`], `WM_QUIT` or an error.
fn serve(requests: &Receiver<Request>) {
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
            (true, WM_REQUESTS) => requests.try_iter().for_each(handle),
            // SAFETY: `msg` was just filled by GetMessageW.
            _ => unsafe {
                DispatchMessageW(&msg);
            },
        }
    }
}

fn handle(request: Request) {
    match request {
        Request::Click(id, what, at) => {
            let target = ICONS.with_borrow(|icons| {
                icons
                    .get(&id)
                    .and_then(|e| e.callback.map(|callback| (callback, e.version)))
            });
            match target {
                Some((callback, version)) => {
                    click::send(id.window, id.uid, callback, version, what, at)
                }
                None => log_line(&format!("tray: no callback to click {id:?} with")),
            }
        }
        Request::MarkRestart => mark_restart(),
        Request::Recollect => {
            mark_restart();
            // A new window stands above Explorer's new taskbar, so that the applications'
            // answers to the broadcast reach the spy.
            match window::recreate(SPY.get(), Some(window_proc)) {
                Ok(new) => SPY.set(new),
                Err(e) => log_line(&format!("tray: spy window not made again: {e}")),
            }
            let first = window::is_first(SPY.get());
            SWEEP.with_borrow_mut(Sweep::asked);
            broadcast();
            // SAFETY: the window is this thread's; no callback, so WM_TIMER is posted.
            unsafe { SetTimer(Some(SPY.get()), SWEEP_TIMER, SWEEP_MS, None) };
            log_line(&format!(
                "tray: icons asked for again, spy {} the first Shell_TrayWnd",
                if first { "is" } else { "is not" }
            ));
        }
    }
}

/// Broadcasts `TaskbarCreated`, which the spy then does not take for Explorer's.
fn broadcast() {
    OWN_BROADCAST.set(true);
    rebroadcast_taskbar_created();
    OWN_BROADCAST.set(false);
}

/// The registered `TaskbarCreated` message.
pub(super) fn taskbar_created() -> u32 {
    TASKBAR_CREATED.get()
}

/// Milliseconds since this thread's clock started (its first read).
pub(super) fn now_ms() -> u64 {
    TRAY_CLOCK.with(|start| u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX))
}

/// Starts the restart trace for a sweep that just began: 200 lines, timed from now.
pub(super) fn begin_restart_trace() {
    TRACE_LEFT.set(RESTART_CALL_LOG_CAP);
    SWEEP_AT.set(Some(Instant::now()));
}

/// Milliseconds since [`begin_restart_trace`], or 0 when no sweep was traced.
pub(super) fn restart_trace_elapsed_ms() -> u64 {
    SWEEP_AT.with(|at| {
        at.get()
            .map(|start| u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX))
            .unwrap_or(0)
    })
}

/// Takes one of the sweep's trace lines. False once the 200 lines of one sweep are used.
pub(super) fn take_restart_trace_line() -> bool {
    TRACE_LEFT.with(|left| {
        let remaining = left.get();
        if remaining == 0 {
            false
        } else {
            left.set(remaining - 1);
            true
        }
    })
}

/// Calls the owner's callback, holding no borrow: it may take a while or ask for a click.
pub(super) fn emit(event: TrayEvent) {
    if let Some(on_event) = ON_EVENT.with_borrow(Clone::clone) {
        on_event(event);
    }
}

/// # Safety
/// Called by Windows on the tray thread for the spy window. For `WM_COPYDATA`, `lparam`
/// points to a `COPYDATASTRUCT` valid for the call.
unsafe extern "system" fn window_proc(
    window: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_COPYDATA if lparam.0 != 0 => {
            // SAFETY: see the function's contract.
            let data = unsafe { &*(lparam.0 as *const COPYDATASTRUCT) };
            let bytes: &[u8] = if data.lpData.is_null() {
                &[]
            } else {
                // SAFETY: the system copied `cbData` bytes to `lpData` for this call.
                unsafe { std::slice::from_raw_parts(data.lpData.cast(), data.cbData as usize) }
            };
            LRESULT(copy_data(CopyData::of(data.dwData), bytes, wparam, lparam))
        }
        WM_TIMER if wparam.0 == TOPMOST_TIMER => {
            keep_on_top(window);
            LRESULT(0)
        }
        WM_TIMER if wparam.0 == SWEEP_TIMER => {
            finish_sweep(window);
            LRESULT(0)
        }
        WM_TIMER if wparam.0 == RETRY_TIMER => {
            finish_retry(window);
            LRESULT(0)
        }
        WM_TIMER if wparam.0 == PRUNE_TIMER => {
            prune_gone();
            LRESULT(0)
        }
        // Explorer's own broadcast: the earliest sign of its restart, before the
        // applications answer it.
        m if m == TASKBAR_CREATED.get() && !OWN_BROADCAST.get() => {
            mark_restart();
            // Ends the sweep should Berth never ask for the icons (no restart seen).
            // SAFETY: the window is this thread's; no callback, so WM_TIMER is posted.
            unsafe { SetTimer(Some(window), SWEEP_TIMER, LONGEST_SWEEP_MS, None) };
            LRESULT(0)
        }
        m if forwards_posted(m, TASKBAR_CREATED.get()) => {
            if let Some(tray) = explorer_tray() {
                // SAFETY: integers only, passed on as received.
                let _ = unsafe { PostMessageW(Some(tray), m, wparam, lparam) };
            }
            LRESULT(0)
        }
        // SAFETY: forwards the arguments Windows gave us unchanged.
        _ => unsafe { DefWindowProcW(window, msg, wparam, lparam) },
    }
}
