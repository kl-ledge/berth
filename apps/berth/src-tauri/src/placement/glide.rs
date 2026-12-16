//! The glide: a placed window eases from where it was to its place, under full motion only
//! ([`berth_core::placement::glides`] decides). It is the only path that moves a window
//! over time; every other placement moves it at once.
//!
//! The glides run in lot A's frame loop ([`frames::animate`], one key for all of them) on
//! the main thread, which keeps the windows gliding in [`Glides`]. Each frame moves every
//! one of them a step with [`berth_shell::move_window`], which posts the move to the
//! window's thread (`SWP_ASYNCWINDOWPOS`): the main thread never waits on the other
//! application. A glide ends exactly on its place. When the primary button goes down, every
//! glide ends on its place at once, but the one of a window the user is moving or pointing
//! at, which stops where it is (the user took it). A glide whose window closed, was
//! minimized or was maximized is dropped without a move. A new placement of a gliding
//! window replaces its glide, from where the window stands.
//!
//! While a window glides, its place is kept in [`TARGETS`] too, which any thread may read
//! ([`target`]): a placement or a Win+arrow made mid-glide plans from where the window is
//! going, not from the half-way rectangle it stands on. [`start`] writes it before the glide
//! begins, and it is cleared when the glide leaves, whatever the reason.

use std::cell::RefCell;
use std::sync::{Mutex, PoisonError};
use std::time::Instant;

use berth_core::layout::Rect;
use berth_core::placement::Glide;
use berth_shell::WindowHandle;
use tauri::AppHandle;

use crate::{frames, log};

/// The glides' key in the frame loop.
const KEY: &str = "place-glide";

/// One window gliding.
#[derive(Debug, Clone, Copy)]
struct Entry {
    window: WindowHandle,
    glide: Glide,
    /// Its place.
    to: Rect,
    /// Where it was moved last (`from` before the first step).
    now: Rect,
    start: Instant,
    /// The moves made so far.
    frames: u32,
}

/// A glide that reached its place: what the log line tells.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Finished {
    window: WindowHandle,
    frames: u32,
    ms: f64,
}

/// One frame of the glides: the moves to make, and the glides that ended with it.
#[derive(Debug, Default, PartialEq)]
struct Frame {
    moves: Vec<(WindowHandle, Rect)>,
    finished: Vec<Finished>,
    /// The windows the user took: their glides stopped without a move.
    stopped: Vec<WindowHandle>,
    /// The glides a button cut short: their windows moved straight to their place.
    cut: Vec<WindowHandle>,
    /// The windows gone, minimized or maximized: their glides dropped without a move.
    dropped: Vec<WindowHandle>,
    /// Every glide that left with this frame, whatever the reason, with its place: what
    /// [`TARGETS`] forgets.
    left: Vec<(WindowHandle, Rect)>,
}

/// The windows gliding, at most one glide each. Pure: the caller gives the time and moves
/// the windows.
#[derive(Debug, Default)]
struct Glides {
    entries: Vec<Entry>,
}

impl Glides {
    /// Starts `window`'s glide from `from` to `to` at `start`. A glide of the same window
    /// is replaced, and the new one starts where that one moved the window last.
    fn begin(&mut self, window: WindowHandle, from: Rect, to: Rect, start: Instant) {
        let from = match self.entries.iter().position(|e| e.window == window) {
            Some(i) => self.entries.remove(i).now,
            None => from,
        };
        self.entries.push(Entry {
            window,
            glide: Glide::new(from, to),
            to,
            now: from,
            start,
            frames: 0,
        });
    }

    /// One frame at `now`, every window movable and none held: tests only.
    #[cfg(test)]
    fn step(&mut self, now: Instant, held: bool) -> Frame {
        self.step_with(now, held, |_| true, |_| false)
    }

    /// One frame at `now`. A window that is not `movable` (gone, minimized, maximized)
    /// drops its glide without a move. With `held` (the primary button is down), a window
    /// the user holds (`user_has`, asked only then) stops where it is and every other one
    /// moves straight to its place; else each window moves a step, and one whose glide is
    /// done stands exactly on its place and leaves.
    fn step_with(
        &mut self,
        now: Instant,
        held: bool,
        movable: impl Fn(WindowHandle) -> bool,
        user_has: impl Fn(WindowHandle) -> bool,
    ) -> Frame {
        let mut frame = Frame::default();
        self.entries.retain_mut(|e| {
            let leaves = if !movable(e.window) {
                frame.dropped.push(e.window);
                true
            } else if held && user_has(e.window) {
                frame.stopped.push(e.window);
                true
            } else if held {
                frame.moves.push((e.window, e.to));
                frame.cut.push(e.window);
                true
            } else {
                let ms = now.saturating_duration_since(e.start).as_secs_f64() * 1000.0;
                let done = e.glide.done(ms);
                e.now = if done { e.to } else { e.glide.at(ms) };
                e.frames += 1;
                frame.moves.push((e.window, e.now));
                if done {
                    frame.finished.push(Finished {
                        window: e.window,
                        frames: e.frames,
                        ms,
                    });
                }
                done
            };
            if leaves {
                frame.left.push((e.window, e.to));
            }
            !leaves
        });
        frame
    }

    /// Ends `window`'s glide without a move; its place, when it was gliding.
    fn forget(&mut self, window: WindowHandle) -> Option<Rect> {
        let i = self.entries.iter().position(|e| e.window == window)?;
        Some(self.entries.remove(i).to)
    }

    /// Ends every glide: each window's place, for a last move.
    fn finish_all(&mut self) -> Vec<(WindowHandle, Rect)> {
        self.entries.drain(..).map(|e| (e.window, e.to)).collect()
    }

    /// The windows gliding.
    fn windows(&self) -> Vec<WindowHandle> {
        self.entries.iter().map(|e| e.window).collect()
    }

    /// Whether no window glides.
    fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// The place of each gliding window, readable from any thread. The lock guards the list
/// alone: it is never held across a Win32 call, the core lock or a glide's step.
#[derive(Debug, Default)]
struct Targets(Mutex<Vec<(WindowHandle, Rect)>>);

impl Targets {
    /// `window` glides to `to` now, whatever it glided to before.
    fn set(&self, window: WindowHandle, to: Rect) {
        let mut list = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        list.retain(|(w, _)| *w != window);
        list.push((window, to));
    }

    /// Where `window` glides to, when it glides.
    fn get(&self, window: WindowHandle) -> Option<Rect> {
        let list = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        list.iter().find(|(w, _)| *w == window).map(|&(_, to)| to)
    }

    /// The glide of `window` to `to` left. A newer place, set by a placement made since,
    /// stays.
    fn clear(&self, window: WindowHandle, to: Rect) {
        let mut list = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        list.retain(|&(w, t)| w != window || t != to);
    }
}

thread_local! {
    /// The glides running; main thread only.
    static GLIDES: RefCell<Glides> = RefCell::default();
}

/// The places of the gliding windows.
static TARGETS: Targets = Targets(Mutex::new(Vec::new()));

/// Where `window` glides to, when it glides. Any thread.
pub(super) fn target(window: WindowHandle) -> Option<Rect> {
    TARGETS.get(window)
}

/// Glides `window` from `from` to `to`. Any thread: the glide starts on the main thread,
/// and this returns at once. When it cannot get there, the window moves to `to` at once.
pub(super) fn start(app: &AppHandle, window: WindowHandle, from: Rect, to: Rect) {
    TARGETS.set(window, to);
    let posted = app.clone();
    let sent = app.run_on_main_thread(move || run(&posted, window, from, to));
    if let Err(e) = sent {
        log::line(&format!(
            "placement: glide of {:#x} not started: {e}",
            window.0
        ));
        TARGETS.clear(window, to);
        put(window, to);
    }
}

/// Ends `window`'s glide, if any, and moves it to `to` at once (`restore_first` as
/// [`berth_shell::move_window`] takes it). Any thread: the move is made on the main thread,
/// after the glide's last step, so no later step undoes it.
pub(super) fn jump(app: &AppHandle, window: WindowHandle, to: Rect, restore_first: bool) {
    let sent = app.run_on_main_thread(move || {
        if let Some(old) = GLIDES.with_borrow_mut(|g| g.forget(window)) {
            TARGETS.clear(window, old);
        }
        move_to(window, to, restore_first);
    });
    if sent.is_err() {
        move_to(window, to, restore_first);
    }
}

/// Ends every glide on its window's place, at the exit. Main thread only.
pub(super) fn stop() {
    frames::stop(KEY);
    let ends = GLIDES.with_borrow_mut(Glides::finish_all);
    for (window, to) in ends {
        TARGETS.clear(window, to);
        put(window, to);
    }
}

/// Starts the glide in the frame loop. Main thread.
fn run(app: &AppHandle, window: WindowHandle, from: Rect, to: Rect) {
    GLIDES.with_borrow_mut(|g| g.begin(window, from, to, Instant::now()));
    frames::animate(app, KEY, |_, _| tick());
    if !frames::ticking() {
        // The frame loop could not start: every window stands on its place at once.
        stop();
    }
}

/// One frame of every glide; true while a window still glides. No borrow is held over a
/// Win32 call.
fn tick() -> bool {
    let held = berth_shell::primary_button_down();
    // What each window's state is, read before the map is borrowed: (movable, held by the
    // user). The user is asked about only while the button is down.
    let facts: Vec<(WindowHandle, bool, bool)> = GLIDES
        .with_borrow(Glides::windows)
        .into_iter()
        .map(|w| {
            let movable = berth_shell::is_window(w)
                && !berth_shell::is_minimized(w)
                && !berth_shell::is_maximized(w);
            let has = held && (berth_shell::in_move_size(w) || berth_shell::under_pointer(w));
            (w, movable, has)
        })
        .collect();
    let fact = |w: WindowHandle| facts.iter().find(|f| f.0 == w).copied();
    let movable = |w| fact(w).is_none_or(|f| f.1);
    let user_has = |w| fact(w).is_some_and(|f| f.2);
    let frame = GLIDES.with_borrow_mut(|g| g.step_with(Instant::now(), held, movable, user_has));
    for (window, rect) in frame.moves {
        put(window, rect);
    }
    for (window, to) in frame.left {
        TARGETS.clear(window, to);
    }
    for f in frame.finished {
        log::line(&format!(
            "placement: glide of {:#x}: {} frames in {} ms",
            f.window.0,
            f.frames,
            f.ms.round()
        ));
    }
    for window in frame.stopped {
        log::line(&format!(
            "placement: glide of {:#x} stopped, the user took the window",
            window.0
        ));
    }
    for window in frame.cut {
        log::line(&format!(
            "placement: glide of {:#x} cut short by a click, put on its place",
            window.0
        ));
    }
    for window in frame.dropped {
        log::line(&format!(
            "placement: glide of {:#x} dropped, the window closed, minimized or maximized",
            window.0
        ));
    }
    GLIDES.with_borrow(|g| !g.is_empty())
}

/// Moves `window` to `rect` without waiting on its application.
fn put(window: WindowHandle, rect: Rect) {
    move_to(window, rect, false);
}

/// [`berth_shell::move_window`] with a [`Rect`].
fn move_to(window: WindowHandle, rect: Rect, restore_first: bool) {
    let Rect { x, y, w, h } = rect;
    berth_shell::move_window(window, (x, y, w, h), restore_first);
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use berth_core::motion::DUR_PLACE_MS;

    use super::*;

    const A: WindowHandle = WindowHandle(0xA);
    const B: WindowHandle = WindowHandle(0xB);

    fn rect(x: i32) -> Rect {
        Rect {
            x,
            y: 0,
            w: 800,
            h: 600,
        }
    }

    fn ms(t0: Instant, ms: u64) -> Instant {
        t0 + Duration::from_millis(ms)
    }

    const HALF: u64 = DUR_PLACE_MS as u64 / 2;
    const FULL: u64 = DUR_PLACE_MS as u64;

    #[test]
    fn a_window_moves_along_its_glide() {
        let t0 = Instant::now();
        let mut g = Glides::default();
        g.begin(A, rect(0), rect(1000), t0);
        let frame = g.step(ms(t0, HALF), false);
        let glide = Glide::new(rect(0), rect(1000));
        assert_eq!(frame.moves, vec![(A, glide.at(HALF as f64))]);
        assert!(frame.finished.is_empty());
        assert!(!g.is_empty());
    }

    #[test]
    fn a_done_glide_stands_on_its_place_and_leaves() {
        let t0 = Instant::now();
        let mut g = Glides::default();
        g.begin(A, rect(0), rect(1000), t0);
        g.step(ms(t0, HALF), false);
        let frame = g.step(ms(t0, FULL + 5), false);
        assert_eq!(frame.moves, vec![(A, rect(1000))]);
        assert_eq!(frame.finished.len(), 1);
        assert_eq!(frame.finished[0].window, A);
        assert_eq!(frame.finished[0].frames, 2);
        assert!((frame.finished[0].ms - (FULL + 5) as f64).abs() < 1e-6);
        assert!(g.is_empty());
    }

    #[test]
    fn a_new_placement_replaces_the_glide_of_the_same_window() {
        let t0 = Instant::now();
        let mut g = Glides::default();
        g.begin(A, rect(0), rect(1000), t0);
        let first = g.step(ms(t0, HALF), false).moves[0].1;
        g.begin(A, rect(0), rect(-500), ms(t0, HALF));
        assert_eq!(g.entries.len(), 1);
        // The new glide starts where the window stands, not where it was first.
        let frame = g.step(ms(t0, HALF + HALF), false);
        let glide = Glide::new(first, rect(-500));
        assert_eq!(frame.moves, vec![(A, glide.at(HALF as f64))]);
    }

    #[test]
    fn glides_of_two_windows_run_side_by_side() {
        let t0 = Instant::now();
        let mut g = Glides::default();
        g.begin(A, rect(0), rect(1000), t0);
        g.begin(B, rect(0), rect(-1000), t0);
        let frame = g.step(ms(t0, HALF), false);
        assert_eq!(frame.moves.len(), 2);
        assert_eq!(frame.moves[0].0, A);
        assert_eq!(frame.moves[1].0, B);
    }

    #[test]
    fn an_ended_glide_leaves_a_newer_one_alone() {
        let t0 = Instant::now();
        let mut g = Glides::default();
        g.begin(A, rect(0), rect(1000), t0);
        g.begin(A, rect(0), rect(-500), ms(t0, HALF));
        // The first glide would be done now; the newer one is not.
        let frame = g.step(ms(t0, FULL + 1), false);
        assert!(frame.finished.is_empty());
        assert_eq!(frame.moves.len(), 1);
        assert_ne!(frame.moves[0].1, rect(1000));
        assert!(!g.is_empty());
    }

    #[test]
    fn a_held_button_puts_every_glide_on_its_place_but_the_held_window_s() {
        let t0 = Instant::now();
        let mut g = Glides::default();
        g.begin(A, rect(0), rect(1000), t0);
        g.begin(B, rect(0), rect(-1000), t0);
        // The user grabs B; the click does not strand A half-way.
        let frame = g.step_with(ms(t0, HALF), true, |_| true, |w| w == B);
        assert_eq!(frame.moves, vec![(A, rect(1000))]);
        assert_eq!(frame.cut, vec![A]);
        assert_eq!(frame.stopped, vec![B]);
        assert!(frame.finished.is_empty());
        assert_eq!(frame.left, vec![(A, rect(1000)), (B, rect(-1000))]);
        assert!(g.is_empty());
    }

    #[test]
    fn whether_the_user_holds_a_window_is_asked_only_while_a_button_is_down() {
        let t0 = Instant::now();
        let mut g = Glides::default();
        g.begin(A, rect(0), rect(1000), t0);
        let frame = g.step_with(ms(t0, HALF), false, |_| true, |_| panic!("asked"));
        assert_eq!(frame.moves.len(), 1);
    }

    #[test]
    fn a_window_closed_minimized_or_maximized_drops_its_glide_without_a_move() {
        let t0 = Instant::now();
        let mut g = Glides::default();
        g.begin(A, rect(0), rect(1000), t0);
        g.begin(B, rect(0), rect(-1000), t0);
        let frame = g.step_with(ms(t0, HALF), false, |w| w != A, |_| false);
        assert_eq!(frame.dropped, vec![A]);
        assert_eq!(frame.moves.len(), 1);
        assert_eq!(frame.moves[0].0, B);
        assert!(
            frame.finished.is_empty(),
            "a dropped glide is not a finished one"
        );
        assert_eq!(frame.left, vec![(A, rect(1000))]);
        // Also with a button down: a dropped window is neither moved nor cut.
        let frame = g.step_with(ms(t0, HALF), true, |_| false, |_| false);
        assert_eq!(frame.dropped, vec![B]);
        assert!(frame.moves.is_empty() && frame.cut.is_empty());
        assert!(g.is_empty());
    }

    #[test]
    fn a_gliding_window_s_place_is_known_until_its_glide_leaves() {
        let targets = Targets::default();
        assert_eq!(targets.get(A), None);
        targets.set(A, rect(1000));
        targets.set(B, rect(-1000));
        assert_eq!(targets.get(A), Some(rect(1000)));
        targets.clear(A, rect(1000));
        assert_eq!(targets.get(A), None);
        assert_eq!(targets.get(B), Some(rect(-1000)));
    }

    #[test]
    fn a_newer_place_survives_the_end_of_the_older_glide() {
        let targets = Targets::default();
        targets.set(A, rect(1000));
        // A second press aimed the window elsewhere before the first glide's end was seen.
        targets.set(A, rect(-500));
        targets.clear(A, rect(1000));
        assert_eq!(targets.get(A), Some(rect(-500)));
    }

    #[test]
    fn every_glide_that_leaves_names_its_place() {
        let t0 = Instant::now();
        let mut g = Glides::default();
        g.begin(A, rect(0), rect(1000), t0);
        g.begin(B, rect(0), rect(-1000), t0);
        let frame = g.step(ms(t0, FULL + 1), false);
        assert_eq!(frame.left, vec![(A, rect(1000)), (B, rect(-1000))]);
        assert_eq!(g.forget(A), None);
        g.begin(A, rect(0), rect(1000), t0);
        assert_eq!(g.forget(A), Some(rect(1000)));
        assert!(g.is_empty());
    }

    #[test]
    fn finishing_all_puts_every_window_on_its_place() {
        let t0 = Instant::now();
        let mut g = Glides::default();
        g.begin(A, rect(0), rect(1000), t0);
        g.begin(B, rect(0), rect(-1000), t0);
        assert_eq!(g.finish_all(), vec![(A, rect(1000)), (B, rect(-1000))]);
        assert!(g.is_empty());
    }
}
