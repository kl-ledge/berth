//! The status thread: its window, its message loop and its reads.
//!
//! The window exists only to receive `WM_POWERBROADCAST` and `WM_SETTINGCHANGE`; it is
//! never shown.

use std::sync::{mpsc, Arc};
use std::thread::{self, JoinHandle};
use std::time::Instant;

use windows::core::{w, Error, Result};
use windows::Win32::Foundation::{E_FAIL, HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, MsgWaitForMultipleObjectsEx,
    PeekMessageW, PostThreadMessageW, RegisterClassW, MSG, MWMO_INPUTAVAILABLE,
    PBT_APMPOWERSTATUSCHANGE, PM_NOREMOVE, PM_REMOVE, QS_ALLINPUT, WM_APP, WM_POWERBROADCAST,
    WM_SETTINGCHANGE, WNDCLASSW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_POPUP,
};

use super::audio::Audio;
use super::coalesce::Coalescer;
use super::control::{self, Control};
use super::network::{self, NetworkEvents};
use super::radio::Radios;
use super::{accent, power, quiet, theme, SystemStatus, POLL};
use crate::log::log_line;

/// Thread message: something may have changed.
const WM_STATUS: u32 = WM_APP + 1;
/// Thread message: stop.
const WM_STOP: u32 = WM_APP + 2;
/// Thread message: controls are waiting on the channel. Only a wake-up: the loop drains the
/// channel on every turn, so a control whose post failed still runs at the next wake.
const WM_CONTROL: u32 = WM_APP + 3;

/// The running thread.
pub(super) struct Watch {
    thread_id: u32,
    thread: Option<JoinHandle<()>>,
    controls: mpsc::Sender<Control>,
}

impl Watch {
    /// Starts the thread and waits until it is ready.
    pub(super) fn spawn(on_change: impl Fn(SystemStatus) + Send + 'static) -> Result<Watch> {
        let (ready, started) = mpsc::channel();
        let (controls, queued) = mpsc::channel();
        let thread = thread::Builder::new()
            .name("berth-shell-status".into())
            .spawn(move || run(&on_change, &ready, &queued))
            .map_err(|e| Error::new(E_FAIL, e.to_string()))?;
        match started.recv() {
            Ok(Ok(thread_id)) => Ok(Watch {
                thread_id,
                thread: Some(thread),
                controls,
            }),
            Ok(Err(error)) => {
                let _ = thread.join();
                Err(error)
            }
            Err(_) => {
                let _ = thread.join();
                Err(Error::new(E_FAIL, "status watcher thread ended early"))
            }
        }
    }
}

impl Watch {
    /// Queues `control` and wakes the thread; dropped when the thread has ended.
    pub(super) fn control(&self, control: Control) {
        if self.controls.send(control).is_ok() {
            post(self.thread_id, WM_CONTROL);
        }
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        if let Some(thread) = self.thread.take() {
            post(self.thread_id, WM_STOP);
            let _ = thread.join();
        }
    }
}

fn post(thread_id: u32, message: u32) {
    // SAFETY: posting to a thread id touches no memory of ours; if the thread has ended,
    // the call fails.
    let _ = unsafe { PostThreadMessageW(thread_id, message, WPARAM(0), LPARAM(0)) };
}

/// Body of the thread.
fn run(
    on_change: &impl Fn(SystemStatus),
    ready: &mpsc::Sender<Result<u32>>,
    queued: &mpsc::Receiver<Control>,
) {
    // SAFETY: joins the MTA; paired with CoUninitialize below once every COM object is gone.
    let com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    if com.is_err() {
        let _ = ready.send(Err(Error::from(com)));
        return;
    }
    // A thread has no message queue until it calls a message function; PostThreadMessageW
    // fails before that. Source:
    // <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-postthreadmessagew>
    let mut msg = MSG::default();
    // SAFETY: `msg` is a valid MSG owned by this frame.
    let _ = unsafe { PeekMessageW(&mut msg, None, 0, 0, PM_NOREMOVE) };
    // SAFETY: takes no arguments.
    let thread_id = unsafe { GetCurrentThreadId() };
    match create_window() {
        Ok(window) => {
            serve(on_change, ready, queued, thread_id);
            // SAFETY: created on this thread by `create_window`, destroyed once.
            let _ = unsafe { DestroyWindow(window) };
        }
        Err(error) => {
            let _ = ready.send(Err(error));
        }
    }
    // SAFETY: pairs with the CoInitializeEx above; everything COM was dropped in `serve`.
    unsafe { CoUninitialize() };
}

/// Registers the sources, reports readiness, and serves messages until `WM_STOP`.
fn serve(
    on_change: &impl Fn(SystemStatus),
    ready: &mpsc::Sender<Result<u32>>,
    queued: &mpsc::Receiver<Control>,
    thread_id: u32,
) {
    let notice: Arc<dyn Fn() + Send + Sync> = Arc::new(move || post(thread_id, WM_STATUS));
    let mut audio = match Audio::new(notice.clone()) {
        Ok(audio) => Some(audio),
        Err(error) => {
            log_line(&format!("status: no audio notifications: {error}"));
            None
        }
    };
    let events = {
        let notice = notice.clone();
        NetworkEvents::new(move || notice())
    };
    let _ = ready.send(Ok(thread_id));
    // After `ready`: asking for radio access waits on Windows, and `spawn` need not.
    let radios = match Radios::new(notice) {
        Ok(radios) => Some(radios),
        Err(error) => {
            log_line(&format!("status: no radios: {error}"));
            None
        }
    };

    let mut coalescer = Coalescer::default();
    let mut next_poll = Instant::now() + POLL;
    coalescer.notice_now(Instant::now());
    loop {
        let now = Instant::now();
        let wait = [
            coalescer.next_wait(now),
            Some(next_poll - now.min(next_poll)),
        ]
        .into_iter()
        .flatten()
        .min()
        .unwrap_or(POLL);
        // SAFETY: no handles are waited on; wakes on any queued message or the timeout.
        // MWMO_INPUTAVAILABLE returns for input already seen by a Peek.
        unsafe {
            MsgWaitForMultipleObjectsEx(
                None,
                wait.as_millis().min(u32::MAX as u128) as u32,
                QS_ALLINPUT,
                MWMO_INPUTAVAILABLE,
            )
        };
        let mut msg = MSG::default();
        // SAFETY: `msg` is a valid MSG owned by this frame; dispatched messages go to the
        // window procedure of this thread's window.
        while unsafe { PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE) }.as_bool() {
            match (msg.hwnd.is_invalid(), msg.message) {
                (true, WM_STOP) => {
                    drop(radios);
                    drop(events);
                    drop(audio.take());
                    return;
                }
                (true, WM_STATUS) => coalescer.notice(Instant::now()),
                (true, WM_CONTROL) => {}
                _ => unsafe {
                    DispatchMessageW(&msg);
                },
            }
        }
        for control in queued.try_iter() {
            control::execute(control, audio.as_mut(), radios.as_ref());
            coalescer.notice(Instant::now());
        }
        let now = Instant::now();
        if now >= next_poll {
            next_poll = now + POLL;
            coalescer.notice(now);
        }
        let read = || SystemStatus {
            volume: audio.as_mut().and_then(Audio::read),
            network: network::read(),
            battery: power::read(),
            outputs: audio.as_ref().map(Audio::outputs).unwrap_or_default(),
            bluetooth: radios.as_ref().and_then(Radios::read),
            dark_mode: theme::read(),
            dnd: quiet::read(),
            accent: accent::read(),
        };
        if let Some(status) = coalescer.settle(now, read) {
            on_change(status);
        }
    }
}

/// Creates the hidden window that receives `WM_POWERBROADCAST` and `WM_SETTINGCHANGE`. It is
/// a top-level window because message-only windows do not receive broadcast messages. Source:
/// <https://learn.microsoft.com/windows/win32/winmsg/window-features#message-only-windows>
fn create_window() -> Result<HWND> {
    let class = w!("BerthShellStatus");
    // SAFETY: plain Win32 calls with static strings; `wc` lives across RegisterClassW and
    // `window_proc` matches WNDPROC for the program's lifetime. A second registration of
    // the class fails harmlessly.
    unsafe {
        let instance = HINSTANCE(GetModuleHandleW(None)?.0);
        let wc = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: instance,
            lpszClassName: class,
            ..Default::default()
        };
        RegisterClassW(&wc);
        CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            class,
            w!("Berth shell status"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(instance),
            None,
        )
    }
}

/// # Safety
/// Called by Windows on the status thread for the window made by [`create_window`].
unsafe extern "system" fn window_proc(
    window: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_POWERBROADCAST && wparam.0 == PBT_APMPOWERSTATUSCHANGE as usize {
        // SAFETY: takes no arguments.
        post(unsafe { GetCurrentThreadId() }, WM_STATUS);
        return LRESULT(1);
    }
    if msg == WM_SETTINGCHANGE {
        // Settings broadcasts it with "ImmersiveColorSet" when the theme or the accent
        // changes; the one read covers both. Other settings cost one extra read. When `theme::set` broadcasts from this thread, the
        // call lands here synchronously and only posts, so nothing re-enters the loop.
        // SAFETY: takes no arguments.
        post(unsafe { GetCurrentThreadId() }, WM_STATUS);
        return LRESULT(0);
    }
    // SAFETY: forwards the arguments Windows gave us unchanged.
    unsafe { DefWindowProcW(window, msg, wparam, lparam) }
}
