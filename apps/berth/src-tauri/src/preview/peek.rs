//! The window of the card under the pointer, shown at its real size and place (ADR 0023).
//!
//! `berth_core::dock::PeekTracker` decides when; this module feeds it the card the view
//! reports ([`hover`]) and the time, and holds the [`Peek`] on the screen. The panel's
//! closing takes it away ([`close`]). After a click it stays until the real window is in
//! front ([`commit`], then [`settle`] and its release), so that nothing blinks between the
//! two. The state is a thread-local of the main thread, never borrowed across a call on a
//! window.

use std::cell::RefCell;
use std::rc::Rc;
use std::thread;
use std::time::{Duration, Instant};

use berth_core::dock::{PeekStep, PeekTracker};
use berth_core::motion::MotionLevel;
use berth_shell::{Peek, WindowHandle};
use tauri::AppHandle;

use super::later;
use crate::log;

/// How long the first window takes to appear; the next ones replace it at once.
const FADE: Duration = Duration::from_millis(120);
/// Between two steps of the fade: one frame at 60 Hz.
const FRAME: Duration = Duration::from_millis(16);
/// The longest a picture waits for its window to come in front after a click.
const SETTLE: Duration = Duration::from_millis(600);
/// What a window restored from minimized takes to unfold once it is in front.
const UNFOLD: Duration = Duration::from_millis(250);
/// How often [`settle`] looks at the window in front.
const POLL: Duration = Duration::from_millis(15);

thread_local! {
    static PEEK: RefCell<State> = RefCell::new(State {
        origin: Instant::now(),
        tracker: PeekTracker::default(),
        armed: None,
        open: None,
        kept: None,
        number: 0,
    });
}

struct State {
    /// Start of the clock the tracker reads.
    origin: Instant,
    tracker: PeekTracker,
    /// The deadline a timer already waits for.
    armed: Option<u64>,
    /// The picture on the screen.
    open: Option<Rc<Peek>>,
    /// The picture of a clicked window, until that window is in front, with its number.
    kept: Option<(u32, Rc<Peek>)>,
    /// Counts the pictures, so that a fade or a release is for its own only.
    number: u32,
}

impl State {
    fn now(&self) -> u64 {
        u64::try_from(self.origin.elapsed().as_millis()).unwrap_or(u64::MAX)
    }

    fn next_number(&mut self) -> u32 {
        self.number = self.number.wrapping_add(1);
        self.number
    }
}

/// The panel is shown: its cards count until [`close`]. Main thread only.
pub fn open() {
    PEEK.with_borrow_mut(|p| p.tracker.open());
}

/// The window of the card under the pointer, `None` off every card. Main thread only.
pub fn hover(app: &AppHandle, window: Option<WindowHandle>) {
    let step = PEEK.with_borrow_mut(|p| p.tracker.hover(p.now(), window.map(|w| w.0)));
    run(app, step);
}

/// Takes the window shown away when it is no longer among the panel's `windows`: its card
/// went from under the pointer without a word from the view. Main thread only.
pub fn listed(app: &AppHandle, windows: &[WindowHandle]) {
    let shown = PEEK.with_borrow(|p| p.tracker.shown());
    if shown.is_some_and(|shown| !windows.contains(&WindowHandle(shown))) {
        hide(app);
    }
}

/// Shows no window until the pointer enters a card again, the panel still open: its cross
/// was pressed, and the application may ask to save under the picture. Main thread only.
pub fn hide(app: &AppHandle) {
    let step = PEEK.with_borrow_mut(|p| p.tracker.hide());
    run(app, step);
}

/// Shows no window any more: the panel closes. Main thread only.
pub fn close(app: &AppHandle) {
    let step = PEEK.with_borrow_mut(|p| p.tracker.close());
    run(app, step);
}

/// `window` was picked: its picture, if it is the one shown, outlives the panel's closing.
/// Returns the number to give [`settle`]; `None` when there is nothing to keep. Main
/// thread only.
pub fn commit(window: WindowHandle) -> Option<u32> {
    let (picture, number, before) = PEEK.with_borrow_mut(|p| {
        if p.tracker.shown() != Some(window.0) {
            return None;
        }
        p.tracker.close();
        let picture = p.open.take()?;
        let number = p.next_number();
        let before = p.kept.replace((number, Rc::clone(&picture)));
        Some((picture, number, before))
    })?;
    drop(before);
    // The click may come during the fade, which stops with the number.
    draw(&picture, 255);
    Some(number)
}

/// Waits until `window`, just activated, is in front, then releases the picture `number`
/// kept by [`commit`]. A window that was `minimized` also gets the time to unfold. Blocks
/// up to [`SETTLE`]: never on the main thread.
pub fn settle(app: &AppHandle, window: WindowHandle, number: u32, minimized: bool) {
    let end = Instant::now() + SETTLE;
    while Instant::now() < end && berth_shell::foreground_window() != Some(window) {
        thread::sleep(POLL);
    }
    if minimized {
        thread::sleep(UNFOLD);
    }
    later(app, move |_| {
        // A later click has its own picture, and its own release.
        let kept = PEEK.with_borrow_mut(|p| p.kept.take_if(|(kept, _)| *kept == number));
        drop(kept);
    });
}

/// Carries out the tracker's `step`, then waits for its next deadline.
fn run(app: &AppHandle, step: PeekStep) {
    match step {
        PeekStep::Keep => {}
        PeekStep::Show(window) => show(app, WindowHandle(window)),
        PeekStep::Hide => {
            let gone = PEEK.with_borrow_mut(|p| {
                p.next_number();
                p.open.take()
            });
            drop(gone);
        }
    }
    arm(app);
}

/// Puts the picture of `window` on the screen in place of the one there. A window DWM
/// refuses a picture of (one run as administrator) shows nothing.
fn show(app: &AppHandle, window: WindowHandle) {
    let next = Peek::open(window)
        .map(Rc::new)
        .map_err(|e| log::line(&format!("peek: {e}")))
        .ok();
    let first = PEEK.with_borrow(|p| p.open.is_none());
    let fades = first && crate::motion::level(app) != MotionLevel::None;
    if let Some(next) = next.as_ref().filter(|_| !fades) {
        draw(next, 255);
    }
    let shown = next.is_some();
    // The one before goes once the new one covers it.
    let (number, before) =
        PEEK.with_borrow_mut(|p| (p.next_number(), std::mem::replace(&mut p.open, next)));
    drop(before);
    if fades && shown {
        fade(app, number, Instant::now());
    }
}

/// Draws the picture `number` as far as its fade begun at `start` is, until it is opaque.
fn fade(app: &AppHandle, number: u32, start: Instant) {
    let picture = PEEK.with_borrow(|p| p.open.clone().filter(|_| p.number == number));
    let Some(picture) = picture else {
        return;
    };
    let opacity = opacity(start.elapsed());
    draw(&picture, opacity);
    if opacity < 255 {
        let app = app.clone();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(FRAME).await;
            later(&app, move |app| fade(app, number, start));
        });
    }
}

/// The opacity of a picture `elapsed` after its fade began.
fn opacity(elapsed: Duration) -> u8 {
    let part = elapsed.as_secs_f64() / FADE.as_secs_f64();
    (part.min(1.0) * 255.0).round() as u8
}

fn draw(picture: &Peek, opacity: u8) {
    if let Err(e) = picture.draw(opacity) {
        log::line(&format!("peek: not drawn: {e}"));
    }
}

/// Starts a timer for the tracker's deadline unless one already waits for it.
fn arm(app: &AppHandle) {
    let wait = PEEK.with_borrow_mut(|p| {
        let due = p.tracker.deadline();
        if due == p.armed {
            return None;
        }
        p.armed = due;
        due.map(|due| (due, Duration::from_millis(due.saturating_sub(p.now()))))
    });
    if let Some((due, wait)) = wait {
        let app = app.clone();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(wait).await;
            later(&app, move |app| {
                let step = PEEK.with_borrow_mut(|p| {
                    if p.armed == Some(due) {
                        p.armed = None;
                    }
                    p.tracker.tick(p.now())
                });
                run(app, step);
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fade_ends_opaque() {
        assert_eq!(opacity(Duration::ZERO), 0);
        assert_eq!(opacity(FADE / 2), 128);
        assert_eq!(opacity(FADE), 255);
        assert_eq!(opacity(FADE * 3), 255);
    }
}
