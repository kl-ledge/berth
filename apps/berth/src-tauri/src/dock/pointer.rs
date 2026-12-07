//! Whether the cursor is on the dock's shell, and the watch that applies it.
//!
//! [`cursor_on_shell`] and [`click_through`] are pure: the shell rectangle the view
//! reports under every surface, mapped to the screen. [`apply`] reads the cursor and
//! lets the dock window pass clicks through while the cursor is off that rectangle; until
//! a first rectangle arrives the window takes every click, so a missing report never
//! leaves a dock that cannot be clicked. [`start`] posts each check to the main thread,
//! where the window lives, only while the dock is shown and the cursor moves
//! ([`worth_a_check`]).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use berth_core::layout::Rect;
use tauri::AppHandle;

use super::DOCK;
use crate::dock::glass;

/// Whether `cursor` (physical screen pixels) lies on `shell`.
///
/// `None` (no report yet) is off the shell. The right and bottom edges are outside, as
/// for a window rectangle.
pub fn cursor_on_shell(cursor: (i32, i32), shell: Option<Rect>) -> bool {
    let Some(shell) = shell else {
        return false;
    };
    let (x, y) = cursor;
    x >= shell.x
        && y >= shell.y
        && x < shell.x.saturating_add(shell.w)
        && y < shell.y.saturating_add(shell.h)
}

/// Whether the dock window lets clicks through with the cursor at `cursor`: only off a
/// shell already reported. With no report yet (`None`) the window takes the clicks, as a
/// dock that cannot be clicked is worse than a margin that blocks the desktop for a moment.
pub fn click_through(cursor: (i32, i32), shell: Option<Rect>) -> bool {
    shell.is_some() && !cursor_on_shell(cursor, shell)
}

/// Whether the watch thread posts a check to the main thread: only while the dock is
/// `shown`, and only once the cursor moved from where the last check read it (`last`).
/// A shell or placement change while the cursor is still is checked by its own caller
/// ([`super::sync_dock`], [`super::set_shell`]).
pub fn worth_a_check(shown: bool, last: Option<(i32, i32)>, cursor: (i32, i32)) -> bool {
    shown && last != Some(cursor)
}

/// Whether the dock is open and shown, as the main thread found it at the last [`apply`];
/// read by the watch thread, which cannot reach the dock itself.
static SHOWN: AtomicBool = AtomicBool::new(false);

/// Reads the cursor against the shell and lets the dock window pass clicks through
/// while the cursor is off it. Main thread only; also called after the dock closes, to
/// stop the watch from posting.
///
/// The style is set each time rather than compared to a cached flag:
/// [`berth_shell::set_click_through`] reads the live extended style and writes only on
/// a difference, so a style rewritten by the window library is put right at the next check.
pub(super) fn apply(app: &AppHandle) {
    let cursor = berth_shell::cursor_position();
    let scale = glass::scale(app);
    let shown = DOCK.with_borrow(|dock| {
        let Some(dock) = dock else {
            return false;
        };
        berth_shell::set_click_through(
            dock.handle,
            click_through(cursor, dock.shell_screen(scale)),
        );
        dock.placement.visible
    });
    SHOWN.store(shown, Ordering::SeqCst);
}

/// Watches the cursor for the life of the process and applies [`apply`] on the main
/// thread, at most one check in flight. The thread wakes every 16 ms but posts only
/// what [`worth_a_check`] allows, so a hidden dock or a still cursor costs the main
/// thread nothing. A second call does nothing: one dock, one watch.
pub(super) fn start(app: AppHandle) {
    static STARTED: AtomicBool = AtomicBool::new(false);
    if STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    let pending = Arc::new(AtomicBool::new(false));
    let spawned = thread::Builder::new()
        .name("dock-cursor".into())
        .spawn(move || {
            let mut last = None;
            loop {
                thread::sleep(Duration::from_millis(16));
                let shown = SHOWN.load(Ordering::SeqCst);
                if !shown {
                    // Shown again later: the first reading is checked, wherever it is.
                    last = None;
                }
                let cursor = berth_shell::cursor_position();
                // A check still in flight leaves `last` alone, so this move is read again.
                if !worth_a_check(shown, last, cursor) || pending.swap(true, Ordering::SeqCst) {
                    continue;
                }
                last = Some(cursor);
                let posted = app.clone();
                let pending = Arc::clone(&pending);
                if app
                    .run_on_main_thread(move || {
                        pending.store(false, Ordering::SeqCst);
                        apply(&posted);
                    })
                    .is_err()
                {
                    break;
                }
            }
        });
    if let Err(e) = spawned {
        STARTED.store(false, Ordering::SeqCst);
        crate::log::line(&format!("dock cursor: {e}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cursor_is_on_the_shell_only_inside_its_rectangle() {
        // The shell the view reports, mapped at 125 %: x 35 → 1812, 173.2 × 58 → 216 × 73,
        // top on the window's bottom edge (2075). The hover window starts 80 px higher.
        let shell = Rect {
            x: 1812,
            y: 2075,
            w: 216,
            h: 73,
        };
        assert!(cursor_on_shell((1812, 2075), Some(shell)));
        assert!(cursor_on_shell((2027, 2147), Some(shell)));
        assert!(!cursor_on_shell((1811, 2075), Some(shell)));
        assert!(!cursor_on_shell((2028, 2075), Some(shell)));
        assert!(!cursor_on_shell((1812, 2148), Some(shell)));
        // Above the pill, still inside the hover window: clicks pass through.
        assert!(!cursor_on_shell((1900, 2074), Some(shell)));
        assert!(!cursor_on_shell((1900, 2000), Some(shell)));
        assert!(!cursor_on_shell((1900, 2075), None));
    }

    #[test]
    fn the_window_lets_clicks_through_only_off_a_reported_shell() {
        let shell = Rect {
            x: 1812,
            y: 2075,
            w: 216,
            h: 73,
        };
        assert!(!click_through((1900, 2100), Some(shell)));
        assert!(click_through((1900, 2000), Some(shell)));
        // No report yet: the dock stays clickable, so a missing report never kills it.
        assert!(!click_through((1900, 2000), None));
        assert!(!click_through((1900, 2100), None));
    }

    #[test]
    fn the_watch_checks_only_a_shown_dock_under_a_moved_cursor() {
        assert!(worth_a_check(true, None, (10, 10)));
        assert!(worth_a_check(true, Some((10, 10)), (11, 10)));
        assert!(!worth_a_check(true, Some((10, 10)), (10, 10)));
        // Hidden for a fullscreen app, or closed: nothing is posted, however the cursor moves.
        assert!(!worth_a_check(false, Some((10, 10)), (500, 10)));
        assert!(!worth_a_check(false, None, (10, 10)));
    }
}
