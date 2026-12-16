//! Whether the cursor is on a dock's shell, whether it reveals a dock before a
//! maximized window, and the watch that applies both.
//!
//! [`cursor_on_shell`] and [`click_through`] are pure: the shell rectangle each dock view
//! reports under every surface, mapped to the screen. [`apply`] reads the cursor and
//! lets each dock window pass clicks through while the cursor is off its shell; until
//! a first rectangle arrives a window takes every click, so a missing report never
//! leaves a dock that cannot be clicked. [`start`] posts each check to the main thread,
//! where the windows live, only while a dock is shown and the cursor moves
//! ([`worth_a_check`]). One watch serves every dock.
//!
//! The same watch reads the cursor for the reveal (`berth_core::dock::reveal_step`)
//! while the core asks for it (`Core::dock_reveal`): the window in front is maximized on
//! a screen that has a dock, or that dock is revealed. Only that one dock is watched,
//! since one window leads at a time. It posts only a change of the reveal
//! ([`reveal_change`]); the main thread records it in the core, which shows or hides the
//! dock. A dock hidden for a fullscreen window is not watched, even when that window is
//! also maximized (`Core::dock_reveal`).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use berth_core::dock::reveal_step;
use berth_core::layout::{MonitorId, Rect};
use tauri::{AppHandle, Manager};

use super::DOCKS;
use crate::app::{self, Shared};
use crate::preview;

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

/// Whether the watch thread posts a check to the main thread: only while a dock is
/// `shown`, and only once the cursor moved from where the last check read it (`last`).
/// A shell or placement change while the cursor is still is checked by its own caller
/// ([`super::sync_docks`], [`super::set_shell`]).
pub fn worth_a_check(shown: bool, last: Option<(i32, i32)>, cursor: (i32, i32)) -> bool {
    shown && last != Some(cursor)
}

/// What the watch thread needs to decide the reveal on its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reveal {
    /// The monitor of the dock watched.
    pub monitor: MonitorId,
    /// The reveal as last recorded, or as last posted.
    pub revealed: bool,
    /// The dock's strip, which spans its screen's width and ends at its bottom edge: all
    /// that `reveal_step` reads of the screen.
    pub screen: Rect,
    /// The dock window's hover rectangle, from the top of a preview panel open over it
    /// ([`held_hover`]).
    pub hover: Rect,
}

/// Where the dock's `hover` rectangle starts for the reveal while the preview `panel` is
/// open on its screen: at the panel's top, so that the pointer on the panel does not
/// hide the dock under it.
pub fn held_hover(hover: Rect, panel: Option<Rect>) -> Rect {
    let top = panel.map_or(hover.y, |panel| panel.y.min(hover.y));
    Rect {
        y: top,
        h: hover.y + hover.h - top,
        ..hover
    }
}

/// The reveal to post for the cursor at `cursor`, with the monitor of its dock, if it
/// changes: `None` while nothing is
/// watched (`watch` is `None`) or the reveal stays. A change is kept in `watch` at once,
/// so the same reading is not posted twice while the main thread has not recorded it.
pub fn reveal_change(watch: &mut Option<Reveal>, cursor: (i32, i32)) -> Option<(MonitorId, bool)> {
    let watch = watch.as_mut()?;
    let next = reveal_step(watch.revealed, cursor, watch.screen, watch.hover);
    (next != watch.revealed).then(|| {
        watch.revealed = next;
        (watch.monitor.clone(), next)
    })
}

/// Whether a dock is open and shown, as the main thread found it at the last [`apply`];
/// read by the watch thread, which cannot reach the docks themselves.
static SHOWN: AtomicBool = AtomicBool::new(false);

/// The reveal the watch thread follows, as the main thread found it at the last
/// [`apply`]; `None` while the core does not ask for it or the dock watched is closed.
static REVEAL: Mutex<Option<Reveal>> = Mutex::new(None);

/// Reads the cursor against each dock's shell and lets each dock window pass clicks
/// through while the cursor is off its shell, then tells the preview panel where the
/// cursor is. Main thread only; also called after the docks close, to stop the watch from
/// posting.
///
/// The style is set each time rather than compared to a cached flag:
/// [`berth_shell::set_click_through`] reads the live extended style and writes only on
/// a difference, so a style rewritten by the window library is put right at the next check.
pub(super) fn apply(app: &AppHandle) {
    let cursor = berth_shell::cursor_position();
    let asked = app.state::<Shared>().lock().dock_reveal();
    // Read first: the docks and the panel are never borrowed together.
    let hovered = preview::hovered_on();
    let panel = asked
        .as_ref()
        .and_then(|asked| preview::shown_on(&asked.monitor));
    let (shown, watch, on_shell) = DOCKS.with_borrow(|docks| {
        let mut on_shell = false;
        for dock in &docks.windows {
            let shell = dock.shell_screen(dock.scale(app));
            berth_shell::set_click_through(dock.handle, click_through(cursor, shell));
            on_shell |=
                hovered.as_ref() == Some(&dock.placement.monitor) && cursor_on_shell(cursor, shell);
        }
        let watch = asked.and_then(|asked| {
            let dock = docks.get(&asked.monitor)?;
            Some(Reveal {
                monitor: asked.monitor,
                revealed: asked.revealed,
                screen: dock.placement.reserve,
                hover: held_hover(dock.placement.hover_rect, panel),
            })
        });
        let shown = docks.windows.iter().any(|dock| dock.placement.visible);
        (shown, watch, on_shell)
    });
    SHOWN.store(shown, Ordering::SeqCst);
    *REVEAL.lock().unwrap_or_else(PoisonError::into_inner) = watch;
    preview::cursor(app, cursor, on_shell);
}

/// Records the reveal `on` of `monitor`'s dock in the core and, when it changes, syncs
/// the windows. Main thread only, posted by the watch.
fn reveal(app: &AppHandle, monitor: &MonitorId, on: bool) {
    if app.state::<Shared>().lock().set_dock_revealed(monitor, on) {
        app::sync_and_publish_later(app);
    }
}

/// Watches the cursor for the life of the process and applies [`apply`] on the main
/// thread, at most one check in flight. The thread wakes every 16 ms but posts only
/// what [`worth_a_check`] allows, so hidden docks or a still cursor cost the main
/// thread nothing, and a reveal only when it changes ([`reveal_change`]). A second call
/// does nothing: one watch for every dock.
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
                if let Some((monitor, on)) = change {
                    let posted = app.clone();
                    if app
                        .run_on_main_thread(move || reveal(&posted, &monitor, on))
                        .is_err()
                    {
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
            monitor: MonitorId("a".into()),
            revealed: false,
            screen,
            hover,
        });
        assert_eq!(reveal_change(&mut watch, (1900, 2100)), None);
        let a = || MonitorId("a".into());
        assert_eq!(reveal_change(&mut watch, (1900, 2159)), Some((a(), true)));
        // Already posted: the same reading does not post again.
        assert_eq!(reveal_change(&mut watch, (1900, 2159)), None);
        assert_eq!(reveal_change(&mut watch, (1900, 2000)), None);
        assert_eq!(reveal_change(&mut watch, (1900, 1994)), Some((a(), false)));
    }

    #[test]
    fn an_open_panel_holds_the_reveal() {
        let hover = Rect {
            x: 1768,
            y: 1995,
            w: 304,
            h: 165,
        };
        let panel = Rect {
            x: 1635,
            y: 1820,
            w: 570,
            h: 230,
        };
        let watched = |panel| {
            Some(Reveal {
                monitor: MonitorId("a".into()),
                revealed: true,
                screen: Rect {
                    x: 0,
                    y: 2075,
                    w: 3840,
                    h: 85,
                },
                hover: held_hover(hover, panel),
            })
        };
        let ended = Some((MonitorId("a".into()), false));
        assert_eq!(reveal_change(&mut watched(Some(panel)), (1900, 1900)), None);
        assert_eq!(
            reveal_change(&mut watched(Some(panel)), (1900, 1819)),
            ended
        );
        assert_eq!(reveal_change(&mut watched(None), (1900, 1900)), ended);
    }
}
