//! Windows being moved or sized: the start and end of each user move
//! or size loop, and window location changes.
//!
//! One thread installs two out-of-context WinEvent hooks and pumps messages. Out-of-context
//! events are delivered through the message queue of the thread that installed the hook,
//! so installing, pumping and unhooking all happen on that one thread.
//! Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-setwineventhook>
//!
//! It decides nothing about a move: what an event means is the caller's business.

use std::cell::RefCell;
use std::io;
use std::sync::mpsc;
use std::thread::{self, JoinHandle};

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows::Win32::UI::WindowsAndMessaging::{
    PeekMessageW, PostThreadMessageW, CHILDID_SELF, EVENT_OBJECT_LOCATIONCHANGE,
    EVENT_SYSTEM_MOVESIZEEND, EVENT_SYSTEM_MOVESIZESTART, MSG, OBJID_WINDOW, PM_NOREMOVE,
    WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS, WM_QUIT,
};

use crate::hidden_window::pump;
use crate::log::log_line;
use crate::WindowHandle;

/// What happened to a window, as the hook reports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveSizeEvent {
    /// The user started moving or sizing the window (`EVENT_SYSTEM_MOVESIZESTART`).
    Start(WindowHandle),
    /// The user stopped moving or sizing the window (`EVENT_SYSTEM_MOVESIZEEND`).
    End(WindowHandle),
    /// A window moved or changed size, by the user or not (`EVENT_OBJECT_LOCATIONCHANGE`
    /// on a window itself, `OBJID_WINDOW` and `CHILDID_SELF`). It may be a child window,
    /// not only a top-level one: the consumer checks that it is the window it cares about.
    Moved(WindowHandle),
}

type Callback = Box<dyn Fn(MoveSizeEvent)>;

thread_local! {
    static CALLBACK: RefCell<Option<Callback>> = const { RefCell::new(None) };
}

/// The installed hooks; they are removed and their thread ends when dropped.
pub struct MoveSizeHook {
    thread_id: u32,
    thread: Option<JoinHandle<()>>,
}

impl MoveSizeHook {
    /// Installs the hooks on a thread of their own and calls `on_event` on that thread for
    /// each event. The start and end of a loop are reported for every window, Berth's own
    /// included; location changes of Berth's own windows are skipped
    /// (`WINEVENT_SKIPOWNPROCESS`), as its animations would send one at every frame.
    ///
    /// Do not drop the value from inside `on_event`: `Drop` joins the hook thread, which
    /// would then wait for itself. Keep `on_event` short: location changes come at every
    /// step of every move, from every window.
    ///
    /// # Errors
    /// Fails when the thread cannot be created or Windows refuses a hook.
    ///
    /// # Panics
    /// A panic inside `on_event` cannot unwind through Windows' callbacks and aborts the
    /// process.
    pub fn start(on_event: impl Fn(MoveSizeEvent) + Send + 'static) -> io::Result<MoveSizeHook> {
        let (ready, started) = mpsc::channel();
        let thread = thread::Builder::new()
            .name("berth-shell-move-size".into())
            .spawn(move || listen(Box::new(on_event), ready))?;
        match started.recv() {
            Ok(Ok(thread_id)) => Ok(MoveSizeHook {
                thread_id,
                thread: Some(thread),
            }),
            Ok(Err(error)) => {
                let _ = thread.join();
                Err(error)
            }
            Err(_) => {
                let _ = thread.join();
                Err(io::Error::other("move-size hook thread ended early"))
            }
        }
    }
}

impl Drop for MoveSizeHook {
    fn drop(&mut self) {
        // The thread made its message queue before reporting ready, so the post reaches
        // it; WM_QUIT ends `pump`, and the hooks go with the thread's frame. A refused post
        // (a full queue, among others) would leave the thread pumping: joining it would
        // hang, so it is left to run, detached.
        // Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-postthreadmessagew>
        // SAFETY: posting a message carries no pointer.
        let posted = unsafe { PostThreadMessageW(self.thread_id, WM_QUIT, WPARAM(0), LPARAM(0)) };
        match (posted, self.thread.take()) {
            (Ok(()), Some(thread)) => {
                let _ = thread.join();
            }
            (Err(error), _) => log_line(&format!(
                "move-size: cannot stop the hook thread, left running: {error}"
            )),
            (Ok(()), None) => {}
        }
    }
}

/// Hooks installed by the hook thread; unhooked when dropped, on that thread.
struct Hooks(Vec<HWINEVENTHOOK>);

impl Drop for Hooks {
    fn drop(&mut self) {
        for &hook in &self.0 {
            // SAFETY: each hook was returned by SetWinEventHook and is unhooked once.
            let _ = unsafe { UnhookWinEvent(hook) };
        }
    }
}

/// Installs one out-of-context hook for events `first` to `last`, with `flags` besides.
fn hook(first: u32, last: u32, flags: u32) -> io::Result<HWINEVENTHOOK> {
    // SAFETY: `on_event` matches WINEVENTPROC and lives for the whole program.
    let hook = unsafe {
        SetWinEventHook(
            first,
            last,
            None,
            Some(on_event),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | flags,
        )
    };
    if hook.is_invalid() {
        return Err(io::Error::last_os_error());
    }
    Ok(hook)
}

/// Body of the hook thread: make the queue, hook, report, pump until `WM_QUIT`.
fn listen(on_event: Callback, ready: mpsc::Sender<io::Result<u32>>) {
    CALLBACK.set(Some(on_event));
    // A thread gets its message queue at its first call to a User function; PeekMessageW
    // makes it now, so that PostThreadMessageW from `Drop` cannot fail for want of one.
    // Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-postthreadmessagew>
    let mut msg = MSG::default();
    // SAFETY: `msg` is a valid MSG owned by this frame; nothing is removed.
    let _ = unsafe { PeekMessageW(&mut msg, None, 0, 0, PM_NOREMOVE) };
    let mut hooks = Hooks(Vec::new());
    for (first, last, flags) in [
        (EVENT_SYSTEM_MOVESIZESTART, EVENT_SYSTEM_MOVESIZEEND, 0),
        (
            EVENT_OBJECT_LOCATIONCHANGE,
            EVENT_OBJECT_LOCATIONCHANGE,
            WINEVENT_SKIPOWNPROCESS,
        ),
    ] {
        match hook(first, last, flags) {
            Ok(installed) => hooks.0.push(installed),
            Err(error) => {
                let _ = ready.send(Err(error));
                return;
            }
        }
    }
    // SAFETY: GetCurrentThreadId has no preconditions.
    let _ = ready.send(Ok(unsafe { GetCurrentThreadId() }));
    pump();
    drop(hooks);
}

/// The event for `event` on `window`, or `None` when it is not one this hook reports.
///
/// Location changes also fire for carets, cursors and controls, with another object or
/// child id; only the window itself (`OBJID_WINDOW`, `CHILDID_SELF`) counts.
/// Source: <https://learn.microsoft.com/windows/win32/winauto/event-constants>
fn event_for(event: u32, window: HWND, object: i32, child: i32) -> Option<MoveSizeEvent> {
    if window.is_invalid() {
        return None;
    }
    let handle = WindowHandle(window.0 as isize);
    match event {
        EVENT_SYSTEM_MOVESIZESTART => Some(MoveSizeEvent::Start(handle)),
        EVENT_SYSTEM_MOVESIZEEND => Some(MoveSizeEvent::End(handle)),
        EVENT_OBJECT_LOCATIONCHANGE if object == OBJID_WINDOW.0 && child == CHILDID_SELF as i32 => {
            Some(MoveSizeEvent::Moved(handle))
        }
        _ => None,
    }
}

/// # Safety
/// Called by Windows on the hook thread, through its message loop.
unsafe extern "system" fn on_event(
    _: HWINEVENTHOOK,
    event: u32,
    window: HWND,
    object: i32,
    child: i32,
    _: u32,
    _: u32,
) {
    if let Some(event) = event_for(event, window, object, child) {
        CALLBACK.with_borrow(|callback| {
            if let Some(callback) = callback {
                callback(event);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};
    use windows::Win32::UI::WindowsAndMessaging::OBJID_CARET;

    #[test]
    fn hook_starts_and_stops() {
        let started = Instant::now();
        let hook = MoveSizeHook::start(|_: MoveSizeEvent| {}).expect("hook installed");
        drop(hook);
        assert!(started.elapsed() < Duration::from_secs(5));
    }

    #[test]
    fn only_the_window_itself_counts_as_moved() {
        let window = HWND(0x1234 as *mut _);
        let me = CHILDID_SELF as i32;
        let moved = event_for(EVENT_OBJECT_LOCATIONCHANGE, window, OBJID_WINDOW.0, me);
        assert_eq!(moved, Some(MoveSizeEvent::Moved(WindowHandle(0x1234))));
        let caret = event_for(EVENT_OBJECT_LOCATIONCHANGE, window, OBJID_CARET.0, me);
        assert_eq!(caret, None);
        let control = event_for(EVENT_OBJECT_LOCATIONCHANGE, window, OBJID_WINDOW.0, 3);
        assert_eq!(control, None);
        let start = event_for(EVENT_SYSTEM_MOVESIZESTART, window, OBJID_WINDOW.0, me);
        assert_eq!(start, Some(MoveSizeEvent::Start(WindowHandle(0x1234))));
        let end = event_for(EVENT_SYSTEM_MOVESIZEEND, window, OBJID_WINDOW.0, me);
        assert_eq!(end, Some(MoveSizeEvent::End(WindowHandle(0x1234))));
        let none = event_for(EVENT_SYSTEM_MOVESIZEEND, HWND(std::ptr::null_mut()), 0, me);
        assert_eq!(none, None);
    }
}
