//! Cursor-following drag of a desktop tile, and where the cursor is.
//!
//! [`follow_cursor`] moves a window with the cursor while the primary mouse button is held,
//! then reports where the window landed. [`track_cursor`] moves nothing: it reports the cursor
//! during a gesture that Escape or its caller may cancel. Snapping to the grid, refusing an occupied cell
//! and restoring the layer belong to the caller.

use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{POINT, RECT};
use windows::Win32::Graphics::Gdi::{MonitorFromPoint, MONITOR_DEFAULTTONULL};
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, GetWindowRect, IsWindow, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOOWNERZORDER,
    SWP_NOSIZE,
};

use crate::desktop_layer::{restack, set_window_pos, WindowHandle};
use crate::key_state::escape_held;
use crate::monitors::monitor_for;
use crate::pointer::{button_down, Button};

const POLL: Duration = Duration::from_millis(8);

/// The longest a tracked gesture goes without a report, its cursor still: what it aims at may
/// change under it (the layout locked, the tile removed).
const REPORT_EVERY: Duration = Duration::from_millis(100);

/// Whether a drag is running; Windows has one cursor, so one drag at a time.
static DRAGGING: AtomicBool = AtomicBool::new(false);

/// Moves `window` with the cursor, on a thread of its own, until the primary mouse button
/// is released; then calls `on_drop` on that thread with the window's final top-left
/// corner, in physical pixels.
///
/// The window keeps the offset it had from the cursor when this was called, and is put
/// above every other window for the drag, again at every move. It stays there: the caller puts it back in its
/// layer with [`crate::set_layer`] once `on_drop` has run.
///
/// `on_drop` is not called once the drag notices the window is gone, nor when the thread
/// cannot start. Only one drag runs at a time in the process: a call made while another
/// drag is running is ignored and its `on_drop` never called. Call this right after the
/// button went down (on `WM_LBUTTONDOWN` or a pointer-down event): a button already up
/// ends the drag at once.
///
/// The window may belong to another thread (a Tauri window): every move is posted to its
/// owner, so the drag never waits on it; the owner applies the moves as it handles its
/// messages.
pub fn follow_cursor(window: WindowHandle, on_drop: impl FnOnce((i32, i32)) + Send + 'static) {
    let Some(guard) = DragGuard::take() else {
        return;
    };
    let Some(origin) = window_origin(window) else {
        return;
    };
    let cursor = cursor_position();
    let grab = (cursor.0 - origin.0, cursor.1 - origin.1);
    let _ = thread::Builder::new()
        .name("berth-shell-drag".into())
        .spawn(move || {
            restack(window, HWND_TOPMOST);
            let mut last = origin;
            loop {
                if !is_window(window) {
                    return;
                }
                if !primary_button_down() {
                    break;
                }
                let next = dragged_origin(cursor_position(), grab);
                if next != last {
                    move_to(window, next);
                    last = next;
                }
                thread::sleep(POLL);
            }
            // Freed before `on_drop`, so that `on_drop` may start the next drag.
            drop(guard);
            on_drop(last);
        });
}

/// How a gesture followed by [`track_cursor`] ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackEnd {
    /// The primary button was released.
    Released,
    /// Escape was pressed, the caller stopped the gesture, or Windows no longer gave the
    /// cursor (the secure desktop of an elevation prompt).
    Cancelled,
}

/// Follows the cursor, on a thread of its own, until the primary mouse button is released,
/// Escape is pressed or `on_move` answers `false`; then calls `on_end`, on that thread too.
///
/// `on_move` gets the cursor in physical pixels at every move, and every 100 ms at least.
/// A button already up ends the gesture at once, without a move. Escape is only read: the
/// window in front gets it too.
///
/// Returns `false`, calling neither, when a drag already runs in the process (this one or
/// [`follow_cursor`]'s) or when the thread cannot start.
pub fn track_cursor(
    on_move: impl FnMut((i32, i32)) -> bool + Send + 'static,
    on_end: impl FnOnce(TrackEnd) + Send + 'static,
) -> bool {
    let Some(guard) = DragGuard::take() else {
        return false;
    };
    thread::Builder::new()
        .name("berth-shell-track".into())
        .spawn(move || {
            let read = || Input {
                button: primary_button_down(),
                escape: escape_held(),
                cursor: read_cursor(),
                at: Instant::now(),
            };
            let end = track(read, on_move, || thread::sleep(POLL));
            // Freed before `on_end`, so that `on_end` may start the next drag.
            drop(guard);
            on_end(end);
        })
        .is_ok()
}

/// What a tracked gesture reads at each step.
#[derive(Debug, Clone, Copy)]
struct Input {
    button: bool,
    escape: bool,
    /// `None` when Windows does not give it.
    cursor: Option<(i32, i32)>,
    at: Instant,
}

/// The loop of [`track_cursor`], over what `read` gives at each step.
fn track(
    mut read: impl FnMut() -> Input,
    mut on_move: impl FnMut((i32, i32)) -> bool,
    mut pause: impl FnMut(),
) -> TrackEnd {
    let mut last: Option<Input> = None;
    loop {
        let now = read();
        if now.escape {
            return TrackEnd::Cancelled;
        }
        // Before the button, which reads as up on a secure desktop: that is not a release.
        let Some(cursor) = now.cursor else {
            return TrackEnd::Cancelled;
        };
        if !now.button {
            return TrackEnd::Released;
        }
        let due = last.is_none_or(|l| l.cursor != now.cursor || now.at - l.at >= REPORT_EVERY);
        if due {
            if !on_move(cursor) {
                return TrackEnd::Cancelled;
            }
            last = Some(now);
        }
        pause();
    }
}

/// The right to run the process's one drag; released when dropped.
struct DragGuard;

impl DragGuard {
    fn take() -> Option<DragGuard> {
        DRAGGING
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .ok()
            .map(|_| DragGuard)
    }
}

impl Drop for DragGuard {
    fn drop(&mut self) {
        DRAGGING.store(false, Ordering::SeqCst);
    }
}

/// Where the window goes when the cursor is at `cursor` and was `grab` pixels from the
/// window's top-left corner when the drag began.
fn dragged_origin(cursor: (i32, i32), grab: (i32, i32)) -> (i32, i32) {
    (cursor.0 - grab.0, cursor.1 - grab.1)
}

/// The cursor's position in physical pixels; (0, 0) when Windows cannot tell, as on a
/// secure desktop.
pub fn cursor_position() -> (i32, i32) {
    read_cursor().unwrap_or((0, 0))
}

/// The cursor's position in physical pixels; `None` when Windows cannot tell, where (0, 0)
/// would pass for a place the user chose.
/// Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-getcursorpos>
fn read_cursor() -> Option<(i32, i32)> {
    let mut point = POINT::default();
    // SAFETY: `point` is a valid out-pointer owned by this frame.
    unsafe { GetCursorPos(&mut point) }.ok()?;
    Some((point.x, point.y))
}

/// Identifier of the monitor under `point` (physical pixels), the same as
/// [`crate::Monitor::id`]; `None` when the point is on no monitor.
pub fn monitor_at(point: (i32, i32)) -> Option<String> {
    let point = POINT {
        x: point.0,
        y: point.1,
    };
    // SAFETY: no pointer arguments; a point outside every monitor yields a null handle.
    let handle = unsafe { MonitorFromPoint(point, MONITOR_DEFAULTTONULL) };
    if handle.is_invalid() {
        return None;
    }
    monitor_for(handle).map(|monitor| monitor.id)
}

/// Whether the primary mouse button is held now, swapped buttons honoured: the left one,
/// or the right one when the user swapped them.
pub fn primary_button_down() -> bool {
    button_down(Button::Primary)
}

/// Whether the secondary mouse button (the one that opens context menus) is held now.
pub fn secondary_button_down() -> bool {
    button_down(Button::Secondary)
}

fn window_origin(window: WindowHandle) -> Option<(i32, i32)> {
    let mut rect = RECT::default();
    // SAFETY: `rect` is a valid out-pointer; a stale handle fails, or reads whatever window
    // now has this value.
    unsafe { GetWindowRect(window.hwnd(), &mut rect) }.ok()?;
    Some((rect.left, rect.top))
}

/// Whether `window` still exists, shown or not; `true` too when Windows gave its handle to
/// another window since.
/// Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-iswindow>
pub fn is_window(window: WindowHandle) -> bool {
    // SAFETY: IsWindow accepts any value, including a destroyed window's.
    unsafe { IsWindow(Some(window.hwnd())) }.as_bool()
}

/// Moves the window and keeps it above every other window: a tile pressed for a drag hands
/// the foreground back to the window that had it, and the app then sends the tiles down.
fn move_to(window: WindowHandle, origin: (i32, i32)) {
    set_window_pos(
        window,
        Some(HWND_TOPMOST),
        (origin.0, origin.1, 0, 0),
        SWP_NOACTIVATE | SWP_NOSIZE | SWP_NOOWNERZORDER,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desktop_layer::tests::{destroy, test_window};
    use std::sync::{mpsc, Mutex};
    use std::time::Instant;
    use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, PeekMessageW, MSG, PM_REMOVE};

    /// Serializes the tests that start a drag: they share [`DRAGGING`].
    static SERIAL: Mutex<()> = Mutex::new(());

    /// Waits for the drag's result while serving this thread's windows, which the drag
    /// thread restacks through posted requests.
    fn wait_pumping<T>(rx: &mpsc::Receiver<T>) -> Result<T, mpsc::TryRecvError> {
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            let mut msg = MSG::default();
            // SAFETY: `msg` is a valid MSG owned by this frame.
            while unsafe { PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE) }.as_bool() {
                // SAFETY: `msg` was just filled by PeekMessageW.
                unsafe { DispatchMessageW(&msg) };
            }
            match rx.try_recv() {
                Err(mpsc::TryRecvError::Empty) if Instant::now() < deadline => {
                    thread::sleep(Duration::from_millis(5))
                }
                other => return other,
            }
        }
    }

    #[test]
    fn window_keeps_its_offset_from_the_cursor() {
        assert_eq!(dragged_origin((500, 400), (20, 30)), (480, 370));
        assert_eq!(dragged_origin((-2000, 100), (50, 60)), (-2050, 40));
    }

    #[test]
    fn monitor_at_names_the_monitor_under_the_point() {
        crate::init_dpi_awareness();
        let primary = crate::monitors().into_iter().find(|m| m.primary).unwrap();
        let (x, y, width, height) = primary.bounds;
        assert_eq!(
            monitor_at((x + width / 2, y + height / 2)),
            Some(primary.id)
        );
        assert_eq!(monitor_at((-1_000_000, -1_000_000)), None);
    }

    #[test]
    fn cursor_is_on_a_monitor() {
        crate::init_dpi_awareness();
        assert!(monitor_at(cursor_position()).is_some());
    }

    #[test]
    fn released_button_drops_where_the_window_is_and_frees_the_next_drag() {
        let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let window = test_window(0, (130, 170, 20, 20));
        let mut dropped = Vec::new();
        for _ in 0..2 {
            let (tx, rx) = mpsc::channel();
            follow_cursor(window, move |origin| {
                let _ = tx.send(origin);
            });
            dropped.push(wait_pumping(&rx));
        }
        destroy(window);
        assert_eq!(dropped, vec![Ok((130, 170)), Ok((130, 170))]);
    }

    #[test]
    fn a_second_drag_while_one_runs_is_ignored() {
        let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let window = test_window(0, (0, 0, 20, 20));
        DRAGGING.store(true, Ordering::SeqCst);
        let (tx, rx) = mpsc::channel::<(i32, i32)>();
        follow_cursor(window, move |origin| {
            let _ = tx.send(origin);
        });
        let result = wait_pumping(&rx);
        DRAGGING.store(false, Ordering::SeqCst);
        destroy(window);
        assert_eq!(result, Err(mpsc::TryRecvError::Disconnected));
    }

    #[test]
    fn destroyed_window_is_never_dropped() {
        let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let window = test_window(0, (0, 0, 20, 20));
        destroy(window);
        let (tx, rx) = mpsc::channel::<(i32, i32)>();
        follow_cursor(window, move |origin| {
            let _ = tx.send(origin);
        });
        assert_eq!(wait_pumping(&rx), Err(mpsc::TryRecvError::Disconnected));
    }

    /// A step whose cursor Windows does not give.
    const UNREAD: (i32, i32) = (i32::MIN, i32::MIN);

    /// Runs [`track`] over `steps`: button, escape, cursor and milliseconds. Returns the
    /// end and the cursors reported; `on_move` answers `false` at the report `stop_at`.
    fn tracked(
        steps: &[(bool, bool, (i32, i32), u64)],
        stop_at: Option<usize>,
    ) -> (TrackEnd, Vec<(i32, i32)>) {
        let start = Instant::now();
        let mut steps = steps.iter();
        let mut seen = Vec::new();
        let read = || {
            let &(button, escape, cursor, ms) = steps.next().expect("the gesture has ended");
            let at = start + Duration::from_millis(ms);
            Input {
                button,
                escape,
                cursor: (cursor != UNREAD).then_some(cursor),
                at,
            }
        };
        let on_move = |cursor| {
            seen.push(cursor);
            stop_at != Some(seen.len())
        };
        let end = track(read, on_move, || {});
        (end, seen)
    }

    #[test]
    fn a_tracked_gesture_reports_each_move_and_a_still_cursor_every_100_ms() {
        let steps = [
            (true, false, (1, 1), 0),
            (true, false, (1, 1), 8),
            (true, false, (2, 1), 16),
            (true, false, (2, 1), 115),
            (true, false, (2, 1), 116),
            (false, false, (3, 1), 124),
        ];
        let seen = vec![(1, 1), (2, 1), (2, 1)];
        assert_eq!(tracked(&steps, None), (TrackEnd::Released, seen));
    }

    #[test]
    fn escape_and_the_caller_cancel_a_tracked_gesture() {
        let escape = [(true, false, (1, 1), 0), (true, true, (2, 1), 8)];
        assert_eq!(tracked(&escape, None), (TrackEnd::Cancelled, vec![(1, 1)]));
        // Escape and the release seen together: the gesture was given up.
        assert_eq!(
            tracked(&[(false, true, (1, 1), 0)], None),
            (TrackEnd::Cancelled, vec![])
        );
        let steps = [(true, false, (1, 1), 0), (true, false, (2, 1), 8)];
        assert_eq!(
            tracked(&steps, Some(2)),
            (TrackEnd::Cancelled, vec![(1, 1), (2, 1)])
        );
    }

    #[test]
    fn a_cursor_windows_does_not_give_cancels_without_a_move() {
        let steps = [(true, false, (5, 5), 0), (true, false, UNREAD, 8)];
        assert_eq!(tracked(&steps, None), (TrackEnd::Cancelled, vec![(5, 5)]));
        // The secure desktop hides the button too, which then reads as up: not a release.
        let steps = [(true, false, (5, 5), 0), (false, false, UNREAD, 8)];
        assert_eq!(tracked(&steps, None), (TrackEnd::Cancelled, vec![(5, 5)]));
    }

    #[test]
    fn a_button_already_up_ends_the_tracking_at_once_and_frees_the_next_drag() {
        let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        for _ in 0..2 {
            let (tx, rx) = mpsc::channel();
            let moved = tx.clone();
            let started = track_cursor(
                move |_| moved.send(None).is_ok(),
                move |end| {
                    let _ = tx.send(Some(end));
                },
            );
            assert!(started);
            let first = rx.recv_timeout(Duration::from_secs(2));
            assert_eq!(first, Ok(Some(TrackEnd::Released)));
        }
    }

    #[test]
    fn a_tracking_while_a_drag_runs_calls_nothing() {
        let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        DRAGGING.store(true, Ordering::SeqCst);
        let (tx, rx) = mpsc::channel::<()>();
        let moved = tx.clone();
        let started = track_cursor(
            move |_| moved.send(()).is_ok(),
            move |_| {
                let _ = tx.send(());
            },
        );
        DRAGGING.store(false, Ordering::SeqCst);
        assert!(!started);
        assert_eq!(rx.try_recv(), Err(mpsc::TryRecvError::Disconnected));
    }
}
