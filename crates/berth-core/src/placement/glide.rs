//! The glide of a placed window: its rectangle eases from where it was to its zone along
//! `EASE_POP` over `DUR_PLACE_MS`. Pure: the caller passes the elapsed milliseconds and
//! moves the window itself.

use crate::layout::Rect;
use crate::motion::{MotionLevel, RectTween, Tween, DUR_PLACE_MS, EASE_POP};

/// A window's rectangle moving to its place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Glide {
    rect: RectTween,
}

impl Glide {
    /// A glide from the window's rectangle `from` to its place `to`.
    pub fn new(from: Rect, to: Rect) -> Glide {
        Glide {
            rect: RectTween::new(from, to, Tween::new(DUR_PLACE_MS, EASE_POP)),
        }
    }

    /// The rectangle after `elapsed_ms`: see [`RectTween::at`].
    pub fn at(&self, elapsed_ms: f64) -> Rect {
        self.rect.at(elapsed_ms)
    }

    /// Whether the glide reached its place.
    pub fn done(&self, elapsed_ms: f64) -> bool {
        self.rect.done(elapsed_ms)
    }
}

/// Whether a move glides: only under full motion, never when the window must be restored
/// first, and never when it does not move.
pub fn glides(level: MotionLevel, restore_first: bool, from: Rect, to: Rect) -> bool {
    level == MotionLevel::Full && !restore_first && from != to
}

#[cfg(test)]
mod tests {
    use super::*;

    const FROM: Rect = Rect {
        x: 100,
        y: 100,
        w: 800,
        h: 600,
    };
    const TO: Rect = Rect {
        x: 12,
        y: 52,
        w: 1908,
        h: 2011,
    };

    #[test]
    fn a_glide_follows_ease_pop() {
        let r = Glide::new(FROM, TO).at(120.0);
        let k = EASE_POP.ease(0.5);
        let at = |a: i32, b: i32| a + (f64::from(b - a) * k).round() as i32;
        assert_eq!(r.x, at(FROM.x, TO.x));
        assert_eq!(r.y, at(FROM.y, TO.y));
        assert_eq!(r.w, at(FROM.w, TO.w));
        assert_eq!(r.h, at(FROM.h, TO.h));
    }

    #[test]
    fn a_glide_lasts_the_place_duration() {
        let g = Glide::new(FROM, TO);
        assert!(!g.done(f64::from(DUR_PLACE_MS) - 0.1));
        assert!(g.done(f64::from(DUR_PLACE_MS)));
        assert_eq!(g.at(f64::from(DUR_PLACE_MS)), TO);
    }

    #[test]
    fn only_full_motion_glides() {
        assert!(glides(MotionLevel::Full, false, FROM, TO));
        assert!(!glides(MotionLevel::Reduced, false, FROM, TO));
        assert!(!glides(MotionLevel::None, false, FROM, TO));
        assert!(!glides(MotionLevel::Full, true, FROM, TO));
        assert!(!glides(MotionLevel::Full, false, FROM, FROM));
    }
}
