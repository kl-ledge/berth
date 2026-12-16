//! Whether the cursor is on a dock's shell, whether it reveals a hidden dock, and the
//! watch that applies both.
//!
//! [`cursor_on_shell`] and [`click_through`] are pure: the shell rectangle each dock view
//! reports under every surface, mapped to the screen. [`apply`] reads the cursor and
//! lets each dock window pass clicks through while the cursor is off its shell; until
//! a first rectangle arrives a window takes every click, so a missing report never
//! leaves a dock that cannot be clicked. [`start`] posts each check to the main thread,
//! where the windows live, only while a dock is shown and the cursor moves
//! ([`worth_a_check`]). One watch serves every dock.
//!
//! The same watch reads the cursor for the reveal (`berth_core::dock::reveal_step`) of
//! each dock the core asks for (`Core::dock_reveal`): the « Masquer le dock » mode hides
//! it (a maximized window, a window on its plate, or always), or it is revealed. Each
//! dock has its own reveal. It posts only a change of a reveal ([`reveal_change`]); the
//! main thread records it in the core, which shows or hides the dock. A dock hidden for a
//! fullscreen window is not watched (`Core::dock_reveal`). An open preview panel
//! ([`held_hover`]) or dock menu ([`hold_for_menu`]) keeps a revealed dock shown.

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
    /// Whether a dock menu is open: the pointer on the menu, above the dock, does not end
    /// the reveal.
    pub held: bool,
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

/// The reveals to post for the cursor at `cursor`, each with the monitor of its dock:
/// those that change, in `watch` order; none while nothing is watched or every reveal
/// stays. A held reveal ([`Reveal::held`]) does not end. A change is kept in `watch` at
/// once, so the same reading is not posted twice while the main thread has not recorded
/// it.
pub fn reveal_change(watch: &mut [Reveal], cursor: (i32, i32)) -> Vec<(MonitorId, bool)> {
    watch
        .iter_mut()
        .filter_map(|watch| {
            let next = reveal_step(watch.revealed, cursor, watch.screen, watch.hover);
            (next != watch.revealed && (next || !watch.held)).then(|| {
                watch.revealed = next;
                (watch.monitor.clone(), next)
            })
        })
        .collect()
}

/// Whether a dock is open and shown, as the main thread found it at the last [`apply`];
/// read by the watch thread, which cannot reach the docks themselves.
static SHOWN: AtomicBool = AtomicBool::new(false);

/// The reveals the watch thread follows, as the main thread found them at the last
/// [`apply`]; empty while the core asks for none or the docks watched are closed.
static REVEAL: Mutex<Vec<Reveal>> = Mutex::new(Vec::new());

/// Whether a dock menu is open, as [`hold_for_menu`] last heard; main thread only.
static MENU: AtomicBool = AtomicBool::new(false);

/// A dock menu opened (`open`) or closed: while it is open, the pointer on it does not
/// end a dock's reveal, so the dock stays under the menu in every « Masquer le dock »
/// mode. Main thread only.
pub(super) fn hold_for_menu(app: &AppHandle, open: bool) {
    if MENU.swap(open, Ordering::SeqCst) != open {
        apply(app);
    }
}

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
    let panels: Vec<Option<Rect>> = asked
        .iter()
        .map(|asked| preview::shown_on(&asked.monitor))
        .collect();
    let held = MENU.load(Ordering::SeqCst);
    let (shown, watch, on_shell) = DOCKS.with_borrow(|docks| {
        let mut on_shell = false;
        for dock in &docks.windows {
            let shell = dock.shell_screen(dock.scale(app));
            berth_shell::set_click_through(dock.handle, click_through(cursor, shell));
            on_shell |=
                hovered.as_ref() == Some(&dock.placement.monitor) && cursor_on_shell(cursor, shell);
        }
        let watch: Vec<Reveal> = asked
            .into_iter()
            .zip(panels)
            .filter_map(|(asked, panel)| {
                let dock = docks.get(&asked.monitor)?;
                Some(Reveal {
                    monitor: asked.monitor,
                    revealed: asked.revealed,
                    screen: dock.placement.reserve,
                    hover: held_hover(dock.placement.hover_rect, panel),
                    held,
                })
            })
            .collect();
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
            'watch: loop {
                thread::sleep(Duration::from_millis(16));
                let shown = SHOWN.load(Ordering::SeqCst);
                if !shown {
                    // Shown again later: the first reading is checked, wherever it is.
                    last = None;
                }
                let cursor = berth_shell::cursor_position();
                let changes = reveal_change(
                    &mut REVEAL.lock().unwrap_or_else(PoisonError::into_inner),
                    cursor,
                );
                for (monitor, on) in changes {
                    let posted = app.clone();
                    if app
                        .run_on_main_thread(move || reveal(&posted, &monitor, on))
                        .is_err()
                    {
                        break 'watch;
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
mod tests;
