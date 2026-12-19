//! System event listener: display changes, foreground changes, fullscreen windows, other
//! processes' popup menus closing, changes of the window list, Explorer restarts and the
//! end of the Windows session; it also answers Windows' question of where a window
//! minimizes to ([`MinRectQuery`]).
//!
//! One thread owns a hidden window and WinEvent hooks and turns what they receive into
//! [`ShellEvent`]s. It decides nothing: reacting to an event, and the rectangle a window
//! minimizes to, are the caller's.

mod min_rect;
mod win_events;
mod windows_changed;

use std::cell::{Cell, RefCell};
use std::io;
use std::sync::mpsc;
use std::thread::{self, JoinHandle};

use windows::core::{h, w};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    DefWindowProcW, DeregisterShellHookWindow, DestroyWindow, KillTimer, PostMessageW,
    PostQuitMessage, RegisterShellHookWindow, RegisterWindowMessageW, SetTimer, SPI_SETWORKAREA,
    WM_CLOSE, WM_DESTROY, WM_DISPLAYCHANGE, WM_ENDSESSION, WM_SETTINGCHANGE, WM_TIMER,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_POPUP,
};

use crate::explorer::{explorer_tray, is_restart};
use crate::hidden_window::{self, pump};
use crate::log::log_line;
use crate::WindowHandle;
use win_events::{Hooks, HSHELL_HIGHBIT};

pub use min_rect::MinRectQuery;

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
        /// Sampled once, when the foreground changes; [`ShellEvent::WindowObserved`] follows
        /// a window that goes fullscreen while already in front.
        fullscreen_on: Option<String>,
    },
    /// What one window covers now; sent only when it differs from the last observation.
    ///
    /// Sent for the foreground window when it comes to the foreground, moves or is resized,
    /// and when Windows says it enters or leaves fullscreen; with `covers: None` for a
    /// window that covered a monitor and is minimised or destroyed. When such a window goes,
    /// the other windows last seen covering a monitor, and the foreground window, are
    /// observed again. Focus moving to another window says nothing about this one.
    WindowObserved {
        /// The window observed; it may be gone by the time the event is handled.
        window: WindowHandle,
        /// Identifier of the monitor it covers entirely, as in `fullscreen_on`; `None` when
        /// it covers none, is minimised, hidden or destroyed.
        covers: Option<String>,
    },
    /// The foreground window moved or changed size (`EVENT_OBJECT_LOCATIONCHANGE` on the
    /// window itself), by the user or not, minimizing and restoring included. Sent at every
    /// step of a move, whatever Windows' snapping; windows of this process do not count.
    /// Keep its handling short: a drag sends one per pointer move.
    ForegroundMoved {
        /// The window that moved; it may be gone by the time the event is handled.
        window: WindowHandle,
    },
    /// A popup menu of another process closed (`EVENT_SYSTEM_MENUPOPUPEND`), such as the
    /// menu an application shows for its notification icon. A submenu closing sends it too.
    MenuEnded,
    /// Explorer started again and recreated its taskbar: sent on `TaskbarCreated` only when
    /// Explorer's taskbar window changed, so that the broadcasts of Berth itself and of a
    /// change of the primary screen's scale are ignored.
    ExplorerRestarted,
    /// A top-level window was shown, hidden, cloaked, uncloaked or destroyed: the list of
    /// [`crate::task_windows`] may have changed. Bursts are coalesced: one event 150 ms
    /// after the last change. Windows of this process do not count.
    WindowsChanged,
    /// A window asks for attention: the native taskbar would flash its button
    /// (`HSHELL_FLASH`). Sent once per flash, so often for an application that flashes
    /// repeatedly; windows of this process do not count.
    Attention {
        /// The root of the flashing window's owner chain (a dialog gives its main
        /// window); it may be gone by the time the event is handled.
        window: WindowHandle,
    },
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
/// The listener thread's own copy of the source; no longer needs to be `Send` there.
type Source = Box<dyn Fn(MinRectQuery) -> Option<(i32, i32, i32, i32)>>;

/// What answers « where does this window minimize to? » (see [`EventListener::spawn`]).
pub type MinRectSource = Box<dyn Fn(MinRectQuery) -> Option<(i32, i32, i32, i32)> + Send>;

thread_local! {
    static CALLBACK: RefCell<Option<Callback>> = const { RefCell::new(None) };
    static MIN_RECT: RefCell<Option<Source>> = const { RefCell::new(None) };
    static TASKBAR_CREATED: Cell<u32> = const { Cell::new(0) };
    static SHELL_HOOK: Cell<u32> = const { Cell::new(0) };
    static EXPLORER_TRAY: Cell<Option<isize>> = const { Cell::new(None) };
}

const DEBOUNCE_TIMER: usize = 1;
const DEBOUNCE_MS: u32 = 300;

impl EventListener {
    /// Starts the listener thread; `on_event` runs on that thread for every event.
    ///
    /// `min_rect`, when given, runs on that thread too, each time Windows asks where a window
    /// minimizes to or restores from, and gives the rectangle `(x, y, w, h)`, physical
    /// pixels, or `None` to leave Windows' own choice. Without it (`None`) the question is
    /// answered `LRESULT(0)` without reading its lParam at all, as before Berth answered it:
    /// pass `None` until the bench verified that the `SHELLHOOKINFO` pointer is readable. The thread that minimizes waits for the answer,
    /// and it can be one of Berth's own (the main thread minimizing a Berth window, any
    /// synchronous `ShowWindow`): waiting on any lock that thread may hold deadlocks, however
    /// briefly it is held. `min_rect` can also run in the middle of `on_event`, when
    /// `on_event` makes a cross-thread Win32 call (`SetWindowPos` on another thread's
    /// window, say) and this thread handles incoming sent messages meanwhile; a std `Mutex`
    /// is not re-entrant, so it must not take a lock `on_event` may hold either.
    ///
    /// The rule for `min_rect`: never take the core lock; read only a snapshot behind a
    /// short, data-only lock that no thread holds across a Win32 call (or an atomic); never
    /// call Win32.
    ///
    /// # Requirements
    /// Call [`crate::init_dpi_awareness`] first, so that `fullscreen_on` compares physical
    /// pixels. Do not drop the listener from inside `on_event`: `Drop` joins the listener
    /// thread, which would then wait for itself.
    ///
    /// # Errors
    /// Fails when the thread, its window or its foreground hook cannot be created; the
    /// fullscreen hooks are best effort, logged when refused.
    ///
    /// # Panics
    /// A panic inside `on_event` or `min_rect` cannot unwind through Windows' callbacks and aborts
    /// the process.
    pub fn spawn(
        on_event: impl Fn(ShellEvent) + Send + 'static,
        min_rect: Option<MinRectSource>,
    ) -> io::Result<EventListener> {
        let (ready, started) = mpsc::channel();
        let thread = thread::Builder::new()
            .name("berth-shell-events".into())
            .spawn(move || listen(Box::new(on_event), min_rect, ready))?;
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
fn listen(
    on_event: Callback,
    min_rect: Option<MinRectSource>,
    ready: mpsc::Sender<io::Result<isize>>,
) {
    CALLBACK.set(Some(on_event));
    MIN_RECT.set(min_rect.map(|source| -> Source { source }));
    // Read before any TaskbarCreated can arrive, so the first one is compared to it.
    EXPLORER_TRAY.set(explorer_tray());
    let window = match create_window() {
        Ok(window) => window,
        Err(error) => {
            let _ = ready.send(Err(error));
            return;
        }
    };
    windows_changed::set_listener(window);
    let hooks = match Hooks::install() {
        Ok(hooks) => hooks,
        Err(error) => {
            // SAFETY: `window` was created on this thread and is not used afterwards.
            let _ = unsafe { DestroyWindow(window) };
            let _ = ready.send(Err(error));
            return;
        }
    };
    let _ = ready.send(Ok(window.0 as isize));
    pump();
    drop(hooks);
}

/// Creates the hidden window that receives broadcasts.
///
/// A message-only window (`HWND_MESSAGE`) would not receive `WM_DISPLAYCHANGE`,
/// `WM_SETTINGCHANGE` or `TaskbarCreated`, which are broadcast to top-level windows only;
/// a never-shown tool window gets them and stays out of the taskbar and Alt+Tab.
/// Source: <https://learn.microsoft.com/windows/win32/winmsg/window-features#message-only-windows>
fn create_window() -> io::Result<HWND> {
    // SAFETY: static strings; the calls keep no pointer.
    unsafe {
        // Explorer broadcasts this registered message after it recreates the taskbar.
        // Source: <https://learn.microsoft.com/windows/win32/shell/taskbar#taskbar-creation-notification>
        TASKBAR_CREATED.set(RegisterWindowMessageW(w!("TaskbarCreated")));
        // The shell hook messages arrive as this registered message.
        // Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-registershellhookwindow>
        SHELL_HOOK.set(RegisterWindowMessageW(w!("SHELLHOOK")));
    }
    let window = hidden_window::top_level(
        h!("BerthShellEvents"),
        h!("Berth shell events"),
        Some(window_proc),
        WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
        WS_POPUP,
    )?;
    // Best effort, like the fullscreen hooks: without it only the shell's own fullscreen
    // notices are missed, and the listener must keep running (see `Hooks::install`).
    // SAFETY: `window` was just created on this thread; no pointers.
    if !unsafe { RegisterShellHookWindow(window) }.as_bool() {
        let error = io::Error::last_os_error();
        log_line(&format!("events: shell hook window refused: {error}"));
    }
    Ok(window)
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
        WM_TIMER if wparam.0 == windows_changed::TIMER => windows_changed::on_timer(window),
        // Top-level windows get WM_QUERYENDSESSION (DefWindowProcW agrees) then
        // WM_ENDSESSION, whose wparam is TRUE when the session really ends.
        // Source: <https://learn.microsoft.com/windows/win32/shutdown/wm-endsession>
        WM_ENDSESSION if wparam.0 != 0 => emit(ShellEvent::SessionEnding),
        WM_DESTROY => {
            // SAFETY: `window` is this thread's, still alive during WM_DESTROY; ending the
            // message loop involves no memory.
            unsafe {
                let _ = DeregisterShellHookWindow(window);
                PostQuitMessage(0);
            }
        }
        m if m != 0 && m == TASKBAR_CREATED.get() => {
            let now = explorer_tray();
            if is_restart(EXPLORER_TRAY.replace(now), now) {
                emit(ShellEvent::ExplorerRestarted);
            }
        }
        // Answered with a value of its own: Windows reads the return of this one code.
        m if m != 0
            && m == SHELL_HOOK.get()
            && wparam.0 & !HSHELL_HIGHBIT == min_rect::HSHELL_GETMINRECT =>
        {
            return min_rect::on_get_min_rect(lparam.0)
        }
        m if m != 0 && m == SHELL_HOOK.get() => win_events::on_shell_hook(wparam.0, lparam.0),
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
        let listener = EventListener::spawn(|_| {}, None).expect("listener starts");
        drop(listener);
    }
}
