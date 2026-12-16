//! The dock's slide as it hides and comes back (issue #29, ADR 0012): the window glides
//! down out of the screen, then rises back, with its glass plate in the same move.
//!
//! The position is `berth_core::dock::Slide`'s; this module only runs it. A `dock-slide`
//! thread waits for each DWM frame ([`berth_shell::wait_for_frame`]) and posts one step
//! to the main thread, which owns the windows; it ends once the dock has arrived. The
//! slide keeps still while the primary button is down, or while it hides with the cursor
//! on the shell (`slide_held`), and Windows' « Animation effects » off makes the dock stand at once
//! where it must ([`animate`]).

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use berth_core::dock::{slide_distance, slide_held, Slide};
use berth_core::layout::Rect;
use berth_core::motion::{motion_level, MotionLevel};
use berth_core::settings::Motion;
use tauri::AppHandle;

use super::{pointer, tuple, DockWindow, DOCKS};
use crate::log;

thread_local! {
    /// The running ticker's life flag; main thread only. `None` while the dock stands
    /// still.
    static TICKER: RefCell<Option<Arc<AtomicBool>>> = const { RefCell::new(None) };
}

/// Whether a hide or a return slides: only at the `Full` level, which is « Comme Windows »
/// with Windows' « Animation effects » on (or unreadable, as Windows' default is on); under
/// « Réduites » or « Aucune » it never does. Read at each change so the switch acts at once.
pub(super) fn animate(motion: Motion) -> bool {
    motion_level(motion, berth_shell::animations_enabled()) == MotionLevel::Full
}

/// The rectangle `hover` moved down by `offset` physical pixels.
pub fn lowered(hover: Rect, offset: i32) -> Rect {
    Rect {
        y: hover.y.saturating_add(offset),
        ..hover
    }
}

impl DockWindow {
    /// Where the window stands now: its hover rectangle, lowered as far as the slide says.
    pub(super) fn at(&self) -> Rect {
        lowered(
            self.placement.hover_rect,
            self.slide.offset(slide_distance(self.placement.reserve)),
        )
    }

    /// Brings the hidden dock back: from below the screen, sliding up when `slides`, or
    /// at once on its place.
    pub(super) fn show(&mut self, app: &AppHandle, slides: bool) {
        if !slides {
            self.slide = Slide::shown();
            self.clock = None;
        }
        crate::windows::place(self.handle, tuple(self.at()));
        berth_shell::show(self.handle);
        if slides && !self.slide.arrived(false) && !begin(app) {
            self.settle(app);
        }
    }

    /// Takes the dock away: sliding down when `slides`, then hidden at the end
    /// ([`DockWindow::advance`]), or hidden at once.
    pub(super) fn hide(&mut self, app: &AppHandle, slides: bool) {
        if !slides || self.slide.arrived(true) || !begin(app) {
            self.settle(app);
        }
    }

    /// Stands the dock at once where its placement says, with no slide: Windows'
    /// animations are off, or no ticker could start.
    fn settle(&mut self, app: &AppHandle) {
        let hidden = !self.placement.visible;
        self.slide = Slide::settled(hidden);
        self.clock = None;
        if hidden {
            berth_shell::hide(self.handle);
        } else {
            crate::windows::place(self.handle, tuple(self.at()));
        }
        self.fit(app);
    }

    /// One frame of the slide, the cursor at `cursor` and the primary button `button`.
    /// Moves the window and its plate, hides both at the end of a hide, and returns
    /// whether the slide goes on.
    fn advance(&mut self, app: &AppHandle, cursor: (i32, i32), button: bool) -> bool {
        let hidden = !self.placement.visible;
        let now = Instant::now();
        let elapsed = self
            .clock
            .replace(now)
            .map_or(0.0, |last| (now - last).as_secs_f64() * 1000.0);
        let on_shell = pointer::cursor_on_shell(cursor, self.shell_screen(self.scale(app)));
        let before = self.slide;
        let moving = self
            .slide
            .step(hidden, elapsed, slide_held(button, on_shell, hidden));
        if self.slide != before {
            self.slide_glass(app);
        }
        if !moving {
            self.clock = None;
            if self.slide.is_hidden() {
                berth_shell::hide(self.handle);
                self.fit(app);
            }
        }
        moving
    }
}

/// Starts the ticker unless one runs; false when no thread could start. Main thread
/// only.
fn begin(app: &AppHandle) -> bool {
    if TICKER.with_borrow(Option::is_some) {
        return true;
    }
    let alive = Arc::new(AtomicBool::new(true));
    let pending = Arc::new(AtomicBool::new(false));
    let (ticking, app_handle) = (Arc::clone(&alive), app.clone());
    let spawned = thread::Builder::new()
        .name("dock-slide".into())
        .spawn(move || {
            while ticking.load(Ordering::SeqCst) {
                if !berth_shell::wait_for_frame() {
                    thread::sleep(Duration::from_millis(16));
                }
                // One step in flight at most: a busy main thread skips frames, the
                // clock keeps the pace.
                if pending.swap(true, Ordering::SeqCst) {
                    continue;
                }
                let (posted, pending) = (app_handle.clone(), Arc::clone(&pending));
                let sent = app_handle.run_on_main_thread(move || {
                    pending.store(false, Ordering::SeqCst);
                    frame(&posted);
                });
                if sent.is_err() {
                    break;
                }
            }
        });
    match spawned {
        Ok(_) => {
            TICKER.with_borrow_mut(|ticker| *ticker = Some(alive));
            true
        }
        Err(e) => {
            log::line(&format!("dock slide: {e}"));
            false
        }
    }
}

/// One step of every dock still on its way, on the main thread; stops the ticker once
/// they have all arrived. One ticker serves every dock: a maximized window hides only its
/// own screen's dock, but a fullscreen setting or a reveal may move several at once.
fn frame(app: &AppHandle) {
    let cursor = berth_shell::cursor_position();
    let button = berth_shell::primary_button_down();
    let moving = DOCKS.with_borrow_mut(|docks| {
        let mut moving = false;
        for dock in &mut docks.windows {
            if !dock.slide.arrived(!dock.placement.visible) {
                moving |= dock.advance(app, cursor, button);
            }
        }
        moving
    });
    if !moving {
        stop();
        pointer::apply(app);
    }
}

/// Ends the ticker, if one runs. Main thread only; also called when the docks close.
pub(super) fn stop() {
    if let Some(alive) = TICKER.with_borrow_mut(Option::take) {
        alive.store(false, Ordering::SeqCst);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_comme_windows_can_slide_and_it_follows_windows() {
        assert!(!animate(Motion::Reduced));
        assert!(!animate(Motion::None));
        assert_eq!(
            animate(Motion::System),
            berth_shell::animations_enabled().unwrap_or(true)
        );
    }

    #[test]
    fn the_window_is_lowered_by_the_slide_offset_only() {
        let hover = Rect {
            x: 1768,
            y: 1995,
            w: 304,
            h: 165,
        };
        assert_eq!(lowered(hover, 0), hover);
        assert_eq!(lowered(hover, 85), Rect { y: 2080, ..hover });
    }
}
