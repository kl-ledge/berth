//! The listener's answer to `HSHELL_GETMINRECT`: Windows asks the shell where a window
//! minimizes to and restores from, and the rectangle it gets is where its own minimize
//! animation flies.
//!
//! This module only answers: it reads the query, hands it to the source the app gave
//! [`super::EventListener::spawn`], and writes back what the source says. Which rectangle
//! that is, if any, is the caller's decision. A source that answers nothing leaves the
//! message as it was before Berth answered it (`LRESULT(0)`, `rc` untouched).
//!
//! Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-registershellhookwindow>
//! (`HSHELL_GETMINRECT`: lParam is a pointer to a `SHELLHOOKINFO`).

use windows::Win32::Foundation::{HWND, LRESULT, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::UI::WindowsAndMessaging::{
    InSendMessageEx, ISMEX_REPLIED, ISMEX_SEND, SHELLHOOKINFO,
};

use super::MIN_RECT;
use crate::monitors::rect_tuple;
use crate::WindowHandle;

/// Shell hook code of the question « where does this window minimize to? ».
/// Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-registershellhookwindow>
pub(super) const HSHELL_GETMINRECT: usize = 5;

/// What the window procedure returns once it wrote a rectangle.
///
/// Learn does not say which value Windows expects; TRUE is the lot B plan's assumption.
/// The bench spike of motion lot B (Task 1, `docs/recette/motion-lot-b.md`, runs `write1`
/// and `write0`) checks it, and this constant follows its record.
const ANSWERED: LRESULT = LRESULT(1);

/// A window being minimized or restored, as Windows asks about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MinRectQuery {
    /// The window being minimized or restored; it may be gone by the time a caller looks
    /// at it again.
    pub window: WindowHandle,
    /// Bounds `(x, y, w, h)`, physical pixels, of the monitor `MonitorFromWindow` gives for
    /// the window with `MONITOR_DEFAULTTONEAREST`; for a minimized window that is the
    /// monitor of its restored place.
    /// Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-monitorfromwindow>
    pub monitor: (i32, i32, i32, i32),
}

/// Answers one `HSHELL_GETMINRECT` whose lParam is `lparam`.
///
/// Reads nothing when `lparam` is null or when the message was not sent by another thread
/// that still waits for the answer ([`readable`]); then `LRESULT(0)`, as before Berth
/// answered the message.
pub(super) fn on_get_min_rect(lparam: isize) -> LRESULT {
    if lparam == 0 {
        return LRESULT(0);
    }
    // SAFETY: no pointer is passed; the call only reports how the current message came.
    let flags = unsafe { InSendMessageEx(None) };
    if !readable(lparam, flags) {
        return LRESULT(0);
    }
    // SAFETY: Learn documents lParam of HSHELL_GETMINRECT as a pointer to a SHELLHOOKINFO
    // the shell reads back; `readable` checked it is non-null and that its sender is
    // blocked in SendMessage until this procedure returns, so the struct is alive and no
    // other code touches it meanwhile. Whether Windows' pointer is readable in this
    // process is what the bench spike (motion lot B, Task 1) records.
    let info = unsafe { &mut *(lparam as *mut SHELLHOOKINFO) };
    let Some(monitor) = monitor_bounds(info.hwnd) else {
        return LRESULT(0);
    };
    let query = MinRectQuery {
        window: WindowHandle(info.hwnd.0 as isize),
        monitor,
    };
    let answer = MIN_RECT.with_borrow(|source| source.as_ref().and_then(|ask| ask(query)));
    if fill(info, answer) {
        ANSWERED
    } else {
        LRESULT(0)
    }
}

/// Bounds of the monitor nearest to `window`; `None` when Windows does not describe it.
fn monitor_bounds(window: HWND) -> Option<(i32, i32, i32, i32)> {
    // SAFETY: takes the handle by value; with MONITOR_DEFAULTTONEAREST a stale handle
    // still yields a monitor or null, which GetMonitorInfoW refuses.
    let monitor = unsafe { MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST) };
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: `info` is a MONITORINFO whose cbSize says so.
    // Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-getmonitorinfow>
    unsafe { GetMonitorInfoW(monitor, &mut info) }
        .as_bool()
        .then(|| rect_tuple(&info.rcMonitor))
}

/// Whether lParam may be read: non-null, sent (`SendMessage`, the sender blocked until the
/// answer), and not yet replied to (after `ReplyMessage` the sender runs on and its
/// `SHELLHOOKINFO` may be gone). Posted or notified messages carry a pointer nobody keeps
/// alive for us.
/// Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-insendmessageex>
fn readable(lparam: isize, flags: u32) -> bool {
    lparam != 0 && flags & (ISMEX_SEND | ISMEX_REPLIED) == ISMEX_SEND
}

/// `(x, y, w, h)` as the edges a `RECT` holds.
fn edges((x, y, w, h): (i32, i32, i32, i32)) -> RECT {
    RECT {
        left: x,
        top: y,
        right: x + w,
        bottom: y + h,
    }
}

/// Writes the answer into `info.rc`; true when there was one to write.
fn fill(info: &mut SHELLHOOKINFO, answer: Option<(i32, i32, i32, i32)>) -> bool {
    match answer {
        Some(rect) => {
            info.rc = edges(rect);
            true
        }
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::UI::WindowsAndMessaging::{ISMEX_CALLBACK, ISMEX_NOSEND, ISMEX_NOTIFY};

    #[test]
    fn edges_turn_a_size_into_right_and_bottom() {
        assert_eq!(
            edges((10, 20, 30, 40)),
            RECT {
                left: 10,
                top: 20,
                right: 40,
                bottom: 60
            }
        );
    }

    #[test]
    fn fill_writes_only_an_answer() {
        let before = RECT {
            left: 1,
            top: 2,
            right: 3,
            bottom: 4,
        };
        let mut info = SHELLHOOKINFO {
            hwnd: HWND::default(),
            rc: before,
        };
        assert!(!fill(&mut info, None));
        assert_eq!(info.rc, before);
        assert!(fill(&mut info, Some((10, 20, 30, 40))));
        assert_eq!(info.rc, edges((10, 20, 30, 40)));
    }

    #[test]
    fn only_a_pending_send_is_read() {
        assert!(readable(0x1000, ISMEX_SEND));
        assert!(!readable(0, ISMEX_SEND));
        assert!(!readable(0x1000, ISMEX_NOSEND));
        assert!(!readable(0x1000, ISMEX_NOTIFY));
        assert!(!readable(0x1000, ISMEX_CALLBACK));
        assert!(!readable(0x1000, ISMEX_SEND | ISMEX_REPLIED));
    }

    fn panicking_source() {
        MIN_RECT.set(Some(Box::new(|_| panic!("the source must not be asked"))));
    }

    #[test]
    fn a_null_pointer_is_answered_without_reading() {
        panicking_source();
        assert_eq!(on_get_min_rect(0), LRESULT(0));
    }

    #[test]
    fn a_message_not_sent_is_answered_without_reading() {
        panicking_source();
        // Not inside a sent message on the test thread: `InSendMessageEx` says ISMEX_NOSEND,
        // so this dangling pointer must not be read (reading it would crash the test).
        assert_eq!(on_get_min_rect(0x10), LRESULT(0));
    }

    /// The path Windows takes: `SHELLHOOK` with code 5, sent from another thread with a
    /// pointer to a `SHELLHOOKINFO`.
    #[test]
    fn a_sent_query_gets_the_source_answer() {
        use std::sync::mpsc;
        use windows::core::w;
        use windows::Win32::Foundation::{LPARAM, WPARAM};
        use windows::Win32::UI::WindowsAndMessaging::{
            GetDesktopWindow, RegisterWindowMessageW, SendMessageW,
        };

        use crate::EventListener;

        let (asked, queries) = mpsc::channel();
        let listener = EventListener::spawn(
            |_| {},
            move |query| {
                let _ = asked.send(query);
                Some((10, 20, 30, 40))
            },
        )
        .expect("listener starts");
        // SAFETY: no pointers in, a static string.
        let shell_hook = unsafe { RegisterWindowMessageW(w!("SHELLHOOK")) };
        // SAFETY: no arguments; the desktop window always exists.
        let desktop = unsafe { GetDesktopWindow() };
        let mut info = SHELLHOOKINFO {
            hwnd: desktop,
            rc: RECT::default(),
        };
        // SAFETY: `info` lives on this stack until SendMessageW returns, which it does
        // only once the listener answered.
        let answer = unsafe {
            SendMessageW(
                HWND(listener.window as *mut _),
                shell_hook,
                Some(WPARAM(HSHELL_GETMINRECT)),
                Some(LPARAM(&mut info as *mut SHELLHOOKINFO as isize)),
            )
        };
        assert_eq!(answer, ANSWERED);
        assert_eq!(
            info.rc,
            RECT {
                left: 10,
                top: 20,
                right: 40,
                bottom: 60
            }
        );
        let query = queries.try_recv().expect("the source was asked");
        assert_eq!(query.window, WindowHandle(desktop.0 as isize));
        assert!(query.monitor.2 > 0 && query.monitor.3 > 0);
        drop(listener);
    }
}
