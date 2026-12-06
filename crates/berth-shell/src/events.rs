//! System event listener: display changes, foreground changes, Explorer restarts and
//! the end of the Windows session.
//!
//! One thread owns a hidden window and a WinEvent hook and turns what they receive
//! into [`ShellEvent`]s. It decides nothing: reacting to an event is the caller's job.

use std::cell::{Cell, RefCell};
use std::io;
use std::sync::mpsc;
use std::thread::{self, JoinHandle};

use windows::core::w;
use windows::Win32::Foundation::{
    ERROR_CLASS_ALREADY_EXISTS, HINSTANCE, HWND, LPARAM, LRESULT, WPARAM,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, KillTimer,
    PostMessageW, PostQuitMessage, RegisterClassW, RegisterWindowMessageW, SetTimer,
    TranslateMessage, EVENT_SYSTEM_FOREGROUND, MSG, SPI_SETWORKAREA, WINEVENT_OUTOFCONTEXT,
    WM_CLOSE, WM_DESTROY, WM_DISPLAYCHANGE, WM_ENDSESSION, WM_SETTINGCHANGE, WM_TIMER, WNDCLASSW,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_POPUP,
};

use crate::foreground::foreground_event;
use crate::WindowHandle;

/// Something in the Windows session that Berth may need to react to.
#[derive(Debug, Clone, PartialEq)]
pub enum ShellEvent {
    /// Screens were added, removed, moved, rescaled, or a work area changed.
    /// Bursts are coalesced: one event 300 ms after the last change.
    DisplaysChanged,
    /// Another window came to the foreground; its state is read at that moment only.
    ForegroundChanged {
        /// The window that came to the foreground; it may be gone by the time the event is
        /// handled, so a caller must tolerate a stale handle.
        window: WindowHandle,
        /// The desktop (`Progman` or `WorkerW`) is in front, as after Win+D.
        desktop: bool,
        /// The window belongs to this process.
        own: bool,
        /// Identifier of the monitor the window covers entirely, if any; always `None` for
        /// the desktop, the shell and this process's own windows.
        ///
        /// Sampled once, when the foreground changes: a window that goes fullscreen while
        /// already in front (F11, a video's fullscreen button) is not tracked. Lot 2 adds
        /// that tracking.
        fullscreen_on: Option<String>,
    },
    /// Explorer started again and recreated its taskbar.
    ExplorerRestarted,
    /// The Windows session is ending (log off, restart, shut down). Delivered from inside
    /// `WM_ENDSESSION`: Windows may end the process as soon as the callback returns, so
    /// the callback must finish its clean-up before returning.
    SessionEnding,
}

/// Running listener; it stops and its thread ends when the value is dropped.
pub struct EventListener {
    window: isize,
    thread: Option<JoinHandle<()>>,
}

type Callback = Box<dyn Fn(ShellEvent)>;

thread_local! {
    static CALLBACK: RefCell<Option<Callback>> = const { RefCell::new(None) };
    static TASKBAR_CREATED: Cell<u32> = const { Cell::new(0) };
}

const DEBOUNCE_TIMER: usize = 1;
const DEBOUNCE_MS: u32 = 300;

impl EventListener {
    /// Starts the listener thread; `on_event` runs on that thread for every event.
    ///
    /// # Requirements
    /// Call [`crate::init_dpi_awareness`] first, so that `fullscreen_on` compares physical
    /// pixels. Do not drop the listener from inside `on_event`: `Drop` joins the listener
    /// thread, which would then wait for itself.
    ///
    /// # Errors
    /// Fails when the thread, its window or its hook cannot be created.
    ///
    /// # Panics
    /// A panic inside `on_event` cannot unwind through Windows' callbacks and aborts
    /// the process.
    pub fn spawn(on_event: impl Fn(ShellEvent) + Send + 'static) -> io::Result<EventListener> {
        let (ready, started) = mpsc::channel();
        let thread = thread::Builder::new()
            .name("berth-shell-events".into())
            .spawn(move || listen(Box::new(on_event), ready))?;
        match started.recv() {
            Ok(Ok(window)) => Ok(EventListener {
                window,
                thread: Some(thread),
            }),
            Ok(Err(error)) => {
                let _ = thread.join();
                Err(error)
            }
            Err(_) => {
                let _ = thread.join();
                Err(io::Error::other("event listener thread ended early"))
            }
        }
    }
}

impl Drop for EventListener {
    fn drop(&mut self) {
        // SAFETY: posting to a window handle has no memory effect; if the window is
        // already gone the call fails and the thread has ended anyway.
        let _ = unsafe {
            PostMessageW(
                Some(HWND(self.window as *mut _)),
                WM_CLOSE,
                WPARAM(0),
                LPARAM(0),
            )
        };
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Body of the listener thread: set up, report readiness, pump messages until WM_CLOSE.
fn listen(on_event: Callback, ready: mpsc::Sender<io::Result<isize>>) {
    CALLBACK.set(Some(on_event));
    let window = match create_window() {
        Ok(window) => window,
        Err(error) => {
            let _ = ready.send(Err(error));
            return;
        }
    };
    // WINEVENT_OUTOFCONTEXT delivers the event on this thread, through its message loop.
    // Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-setwineventhook>
    // SAFETY: `on_foreground` matches WINEVENTPROC and lives for the whole program.
    let hook = unsafe {
        SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            None,
            Some(on_foreground),
            0,
            0,
            WINEVENT_OUTOFCONTEXT,
        )
    };
    if hook.is_invalid() {
        let error = io::Error::last_os_error();
        // SAFETY: `window` was created on this thread and is not used afterwards.
        let _ = unsafe { DestroyWindow(window) };
        let _ = ready.send(Err(error));
        return;
    }
    let _ = ready.send(Ok(window.0 as isize));
    pump();
    // SAFETY: `hook` was returned by SetWinEventHook above and is unhooked once.
    let _ = unsafe { UnhookWinEvent(hook) };
}

/// Runs the message loop until WM_QUIT or an error.
fn pump() {
    let mut msg = MSG::default();
    loop {
        // SAFETY: `msg` is a valid MSG owned by this frame.
        // GetMessageW returns -1 on error, which must end the loop rather than spin.
        // Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-getmessagew>
        let got = unsafe { GetMessageW(&mut msg, None, 0, 0) }.0;
        if got == 0 || got == -1 {
            return;
        }
        // SAFETY: `msg` was just filled by GetMessageW.
        unsafe {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

/// Creates the hidden window that receives broadcasts.
///
/// A message-only window (`HWND_MESSAGE`) would not receive `WM_DISPLAYCHANGE`,
/// `WM_SETTINGCHANGE` or `TaskbarCreated`, which are broadcast to top-level windows only;
/// a never-shown tool window gets them and stays out of the taskbar and Alt+Tab.
/// Source: <https://learn.microsoft.com/windows/win32/winmsg/window-features#message-only-windows>
fn create_window() -> io::Result<HWND> {
    let class = w!("BerthShellEvents");
    // SAFETY: plain Win32 calls with static strings; `wc` lives across RegisterClassW,
    // and `window_proc` matches WNDPROC for the program's lifetime.
    unsafe {
        let instance = HINSTANCE(GetModuleHandleW(None)?.0);
        let wc = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: instance,
            lpszClassName: class,
            ..Default::default()
        };
        if RegisterClassW(&wc) == 0 {
            let error = io::Error::last_os_error();
            if error.raw_os_error() != Some(ERROR_CLASS_ALREADY_EXISTS.0 as i32) {
                return Err(error);
            }
        }
        // Explorer broadcasts this registered message after it recreates the taskbar.
        // Source: <https://learn.microsoft.com/windows/win32/shell/taskbar#taskbar-creation-notification>
        TASKBAR_CREATED.set(RegisterWindowMessageW(w!("TaskbarCreated")));
        Ok(CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            class,
            w!("Berth shell events"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(instance),
            None,
        )?)
    }
}

/// # Safety
/// Called by Windows on the listener thread for the window made by [`create_window`].
unsafe extern "system" fn window_proc(
    window: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_DISPLAYCHANGE => arm_debounce(window),
        WM_SETTINGCHANGE if wparam.0 == SPI_SETWORKAREA.0 as usize => arm_debounce(window),
        WM_TIMER if wparam.0 == DEBOUNCE_TIMER => {
            // SAFETY: the timer belongs to `window`, on this thread.
            let _ = unsafe { KillTimer(Some(window), DEBOUNCE_TIMER) };
            emit(ShellEvent::DisplaysChanged);
        }
        // Top-level windows get WM_QUERYENDSESSION (DefWindowProcW agrees) then
        // WM_ENDSESSION, whose wparam is TRUE when the session really ends.
        // Source: <https://learn.microsoft.com/windows/win32/shutdown/wm-endsession>
        WM_ENDSESSION if wparam.0 != 0 => emit(ShellEvent::SessionEnding),
        WM_DESTROY => {
            // SAFETY: ends this thread's message loop; no memory involved.
            unsafe { PostQuitMessage(0) };
        }
        m if m != 0 && m == TASKBAR_CREATED.get() => emit(ShellEvent::ExplorerRestarted),
        // SAFETY: forwards the arguments Windows gave us unchanged.
        _ => return unsafe { DefWindowProcW(window, msg, wparam, lparam) },
    }
    LRESULT(0)
}

/// Restarts the 300 ms countdown: SetTimer with an existing ID replaces that timer.
/// Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-settimer>
fn arm_debounce(window: HWND) {
    // SAFETY: `window` is the listener's own window, on its thread; no callback is given,
    // so the timer arrives as WM_TIMER.
    unsafe { SetTimer(Some(window), DEBOUNCE_TIMER, DEBOUNCE_MS, None) };
}

/// # Safety
/// Called by Windows on the listener thread, through its message loop.
unsafe extern "system" fn on_foreground(
    _: HWINEVENTHOOK,
    _: u32,
    window: HWND,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    if !window.is_invalid() {
        emit(foreground_event(window));
    }
}

fn emit(event: ShellEvent) {
    CALLBACK.with_borrow(|callback| {
        if let Some(callback) = callback {
            callback(event);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listener_stops_when_dropped() {
        let listener = EventListener::spawn(|_| {}).expect("listener starts");
        drop(listener);
    }
}
