//! The dock's slide: how far below its place the dock stands while it hides or comes
//! back, frame after frame.
//!
//! The dock glides down out of the screen as it hides and rises back as it returns, in
//! [`SLIDE_MS`] (issue #29). This module only says where it stands; it reads no clock,
//! moves no window and does not know whether Windows' animations are on.

use crate::layout::Rect;

/// Length of a whole slide, from shown to hidden or back, in milliseconds.
pub const SLIDE_MS: f64 = 200.0;

/// Where the dock stands between shown and hidden.
///
/// `progress` runs from 0 (shown, on its place) to 1 (hidden, out of the screen) at a
/// steady pace; the position eases it ([`Slide::offset`]). A slide turned back halfway
/// keeps its progress, so the dock reverses from where it is, without a jump.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slide {
    progress: f64,
}

impl Slide {
    /// A dock on its place.
    pub fn shown() -> Slide {
        Slide { progress: 0.0 }
    }

    /// A dock out of the screen.
    pub fn hidden() -> Slide {
        Slide { progress: 1.0 }
    }

    /// A dock that stands at once where `hidden` says, with no slide: Windows'
    /// animations are off, or the dock is new.
    pub fn settled(hidden: bool) -> Slide {
        if hidden {
            Slide::hidden()
        } else {
            Slide::shown()
        }
    }

    /// Whether the dock stands out of the screen, at the end of a hide.
    pub fn is_hidden(&self) -> bool {
        self.progress >= 1.0
    }

    /// Whether the dock has reached the end that `hidden` asks for.
    pub fn arrived(&self, hidden: bool) -> bool {
        *self == Slide::settled(hidden)
    }

    /// Moves the slide `elapsed_ms` towards `hidden` (`true`) or shown (`false`), unless
    /// it is `held` ([`slide_held`]): then nothing moves. Returns whether it is still on
    /// its way.
    pub fn step(&mut self, hidden: bool, elapsed_ms: f64, held: bool) -> bool {
        if !held && elapsed_ms.is_finite() && elapsed_ms > 0.0 {
            let travel = elapsed_ms / SLIDE_MS;
            self.progress = if hidden {
                (self.progress + travel).min(1.0)
            } else {
                (self.progress - travel).max(0.0)
            };
        }
        !self.arrived(hidden)
    }

    /// How far below its place the dock stands, in physical pixels, for a whole slide of
    /// `distance` ([`slide_distance`]).
    ///
    /// Eased in and out (a cubic), as macOS's dock: it leaves slowly, speeds up, then
    /// settles. The curve is symmetric, so a slide turned back retraces it.
    pub fn offset(&self, distance: i32) -> i32 {
        (ease(self.progress) * f64::from(distance)).round() as i32
    }
}

/// Cubic ease-in-out of `t` in [0, 1].
fn ease(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

/// How far the dock goes down to leave the screen: the height of its strip (`reserve`),
/// which runs from the top of the shell to the screen's bottom edge. At that offset the
/// shell's top meets the bottom edge; only the empty margin above it is still on the
/// screen.
pub fn slide_distance(reserve: Rect) -> i32 {
    reserve.h
}

/// Whether the dock must keep still for now, wherever its slide stands: the primary
/// button is down (`button_down`, a window or an icon being dragged), or the dock is
/// `hiding` with the cursor on the shell (`on_shell`, the magnifier at work). The slide
/// goes on once that ends.
///
/// The cursor never holds a return: the pointer at the bottom edge brings the dock back,
/// and the rising shell passes under it (bench, 2026-12-08: held, the dock stopped one
/// pixel up).
pub fn slide_held(button_down: bool, on_shell: bool, hiding: bool) -> bool {
    button_down || (hiding && on_shell)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hide_takes_slide_ms_then_stops() {
        let mut slide = Slide::shown();
        assert!(slide.step(true, 100.0, false));
        assert!(!slide.is_hidden());
        assert!(!slide.step(true, 100.0, false));
        assert!(slide.is_hidden());
        assert!(slide.arrived(true));
        // Past the end it stays there.
        assert!(!slide.step(true, 50.0, false));
        assert_eq!(slide, Slide::hidden());
    }

    #[test]
    fn a_return_rises_back_to_the_place() {
        let mut slide = Slide::hidden();
        assert!(slide.step(false, 150.0, false));
        assert!(!slide.step(false, 60.0, false));
        assert_eq!(slide, Slide::shown());
        assert_eq!(slide.offset(85), 0);
    }

    #[test]
    fn the_offset_eases_in_and_out_over_the_distance() {
        let at = |ms: f64| {
            let mut slide = Slide::shown();
            slide.step(true, ms, false);
            slide.offset(85)
        };
        assert_eq!(at(0.0), 0);
        assert_eq!(at(100.0), 43);
        assert_eq!(at(200.0), 85);
        // Slow at both ends, fast in the middle.
        assert!(at(20.0) < 2);
        assert!(at(110.0) - at(90.0) > 15);
        assert!(at(200.0) - at(180.0) < 2);
        // Never backwards.
        let steps: Vec<i32> = (0..=20).map(|i| at(f64::from(i) * 10.0)).collect();
        assert!(steps.windows(2).all(|w| w[0] <= w[1]));
    }

    #[test]
    fn a_slide_turned_back_halfway_reverses_from_where_it_stands() {
        let mut slide = Slide::shown();
        slide.step(true, 60.0, false);
        let reached = slide.offset(85);
        assert!(reached > 0 && reached < 85);
        // The pointer comes back: the same frame keeps the same place.
        assert!(slide.step(false, 0.0, false));
        assert_eq!(slide.offset(85), reached);
        // And it needs only the way it went down to get back.
        assert!(!slide.step(false, 60.0, false));
        assert_eq!(slide, Slide::shown());
    }

    #[test]
    fn a_held_slide_does_not_move() {
        let mut slide = Slide::shown();
        assert!(slide.step(true, 100.0, true));
        assert_eq!(slide, Slide::shown());
        slide.step(true, 50.0, false);
        let before = slide;
        assert!(slide.step(true, 100.0, true));
        assert_eq!(slide, before);
    }

    #[test]
    fn a_bad_clock_moves_nothing() {
        let mut slide = Slide::shown();
        slide.step(true, f64::NAN, false);
        slide.step(true, -40.0, false);
        assert_eq!(slide, Slide::shown());
    }

    #[test]
    fn settled_stands_at_once_at_the_asked_end() {
        assert_eq!(Slide::settled(true), Slide::hidden());
        assert_eq!(Slide::settled(false), Slide::shown());
        assert_eq!(Slide::settled(true).offset(85), 85);
    }

    #[test]
    fn the_distance_is_the_strip_height() {
        // The bench's primary screen at 125 %: an 85 px strip.
        let reserve = Rect {
            x: 0,
            y: 2075,
            w: 3840,
            h: 85,
        };
        assert_eq!(slide_distance(reserve), 85);
    }

    #[test]
    fn a_drag_or_the_magnifier_holds_the_dock() {
        assert!(!slide_held(false, false, true));
        assert!(slide_held(true, false, true));
        assert!(slide_held(false, true, true));
        assert!(slide_held(true, true, true));
        // A drag holds a return too.
        assert!(slide_held(true, false, false));
    }

    #[test]
    fn the_cursor_on_the_shell_never_holds_a_return() {
        // The pointer at the bottom edge brings the dock back, and the rising shell passes
        // under it: holding then would stop the return one pixel up (bench, 2026-12-08).
        assert!(!slide_held(false, true, false));
    }
}
