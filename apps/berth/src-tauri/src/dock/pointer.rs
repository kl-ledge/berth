//! Whether the cursor is on the dock's shell, whether it reveals the dock before a
//! maximized window, and the watch that applies both.
//!
//! [`cursor_on_shell`] and [`click_through`] are pure: the shell rectangle the view
//! reports under every surface, mapped to the screen. [`apply`] reads the cursor and
//! lets the dock window pass clicks through while the cursor is off that rectangle; until
//! a first rectangle arrives the window takes every click, so a missing report never
//! leaves a dock that cannot be clicked. [`start`] posts each check to the main thread,
//! where the window lives, only while the dock is shown and the cursor moves
//! ([`worth_a_check`]).
//!
//! The same watch reads the cursor for the reveal (`berth_core::dock::reveal_step`)
//! while the core asks for it (`Core::dock_reveal`): the window in front is maximized on
//! the dock's screen, or the dock is revealed. It posts only a change of the reveal
//! ([`reveal_change`]); the main thread records it in the core, which shows or hides the
//! dock. A dock hidden for a fullscreen window is not watched, even when that window is
//! also maximized (`Core::dock_reveal`).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use berth_core::dock::reveal_step;
use berth_core::layout::Rect;
use tauri::{AppHandle, Manager};

use super::DOCK;
use crate::app::{self, Shared};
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

/// What the watch thread needs to decide the reveal on its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reveal {
    /// The reveal as last recorded, or as last posted.
    pub revealed: bool,
    /// The dock's strip, which spans its screen's width and ends at its bottom edge: all
    /// that `reveal_step` reads of the screen.
    pub screen: Rect,
    /// The dock window's hover rectangle.
    pub hover: Rect,
}

/// The reveal to post for the cursor at `cursor`, if it changes: `None` while nothing is
/// watched (`watch` is `None`) or the reveal stays. A change is kept in `watch` at once,
/// so the same reading is not posted twice while the main thread has not recorded it.
pub fn reveal_change(watch: &mut Option<Reveal>, cursor: (i32, i32)) -> Option<bool> {
    let watch = watch.as_mut()?;
    let next = reveal_step(watch.revealed, cursor, watch.screen, watch.hover);
    (next != watch.revealed).then(|| {
        watch.revealed = next;
        next
    })
}

/// Whether the dock is open and shown, as the main thread found it at the last [`apply`];
/// read by the watch thread, which cannot reach the dock itself.
static SHOWN: AtomicBool = AtomicBool::new(false);

/// The reveal the watch thread follows, as the main thread found it at the last
/// [`apply`]; `None` while the core does not ask for it or the dock is closed.
static REVEAL: Mutex<Option<Reveal>> = Mutex::new(None);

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
    let revealed = app.state::<Shared>().lock().dock_reveal();
    let (shown, watch) = DOCK.with_borrow(|dock| {
        let Some(dock) = dock else {
            return (false, None);
        };
        berth_shell::set_click_through(
            dock.handle,
            click_through(cursor, dock.shell_screen(scale)),
        );
        let watch = revealed.map(|revealed| Reveal {
            revealed,
            screen: dock.placement.reserve,
            hover: dock.placement.hover_rect,
        });
        (dock.placement.visible, watch)
    });
    SHOWN.store(shown, Ordering::SeqCst);
    *REVEAL.lock().unwrap_or_else(PoisonError::into_inner) = watch;
}

/// Records the reveal `on` in the core and, when it changes, syncs the windows. Main
/// thread only, posted by the watch.
fn reveal(app: &AppHandle, on: bool) {
    if app.state::<Shared>().lock().set_dock_revealed(on) {
        app::sync_and_publish_later(app);
    }
}

/// Watches the cursor for the life of the process and applies [`apply`] on the main
/// thread, at most one check in flight. The thread wakes every 16 ms but posts only
/// what [`worth_a_check`] allows, so a hidden dock or a still cursor costs the main
/// thread nothing, and a reveal only when it changes ([`reveal_change`]). A second call
/// does nothing: one dock, one watch.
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
                let change = reveal_change(
                    &mut REVEAL.lock().unwrap_or_else(PoisonError::into_inner),
                    cursor,
                );
                if let Some(on) = change {
                    let posted = app.clone();
                    if app.run_on_main_thread(move || reveal(&posted, on)).is_err() {
                        break;
                    }
                }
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

    #[test]
    fn the_reveal_is_watched_only_while_asked_and_changes_once() {
        let screen = Rect {
            x: 0,
            y: 2075,
            w: 3840,
            h: 85,
        };
        let hover = Rect {
            x: 1768,
            y: 1995,
            w: 304,
            h: 165,
        };
        let mut watch = None;
        assert_eq!(reveal_change(&mut watch, (1900, 2159)), None);
        watch = Some(Reveal {
            revealed: false,
            screen,
            hover,
        });
        assert_eq!(reveal_change(&mut watch, (1900, 2100)), None);
        assert_eq!(reveal_change(&mut watch, (1900, 2159)), Some(true));
        // Already posted: the same reading does not post again.
        assert_eq!(reveal_change(&mut watch, (1900, 2159)), None);
        assert_eq!(reveal_change(&mut watch, (1900, 2000)), None);
        assert_eq!(reveal_change(&mut watch, (1900, 1994)), Some(false));
    }
}
