//! A rectangle that eases from one place to another along a tween. Pure: the caller passes
//! the elapsed milliseconds, nothing here reads a clock or moves a window.

use super::tween::{lerp_rect, Tween};
use crate::layout::Rect;

/// A rectangle moving from `from` to `to` along a [`Tween`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RectTween {
    from: Rect,
    to: Rect,
    tween: Tween,
}

impl RectTween {
    /// A move from `from` to `to` timed by `tween`.
    pub fn new(from: Rect, to: Rect, tween: Tween) -> RectTween {
        RectTween { from, to, tween }
    }

    /// The rectangle after `elapsed_ms`: `from` before the tween starts, exactly `to` once
    /// done or for a time that is not finite, each field rounded, width and height at
    /// least 1.
    pub fn at(&self, elapsed_ms: f64) -> Rect {
        if self.done(elapsed_ms) {
            return self.to;
        }
        let r = lerp_rect(self.from, self.to, self.tween.at(elapsed_ms));
        Rect {
            w: r.w.max(1),
            h: r.h.max(1),
            ..r
        }
    }

    /// The rectangle the move ends on.
    pub fn to(&self) -> Rect {
        self.to
    }

    /// Whether the move reached its end (a time that is not finite counts as done).
    pub fn done(&self, elapsed_ms: f64) -> bool {
        elapsed_ms.is_nan() || self.tween.done(elapsed_ms)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motion::curve::EASE_POP;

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

    fn tween() -> RectTween {
        RectTween::new(FROM, TO, Tween::new(240, EASE_POP))
    }

    #[test]
    fn a_rect_tween_starts_on_from_and_ends_on_to() {
        let t = tween();
        assert_eq!(t.at(0.0), FROM);
        assert_eq!(t.at(-5.0), FROM);
        assert_eq!(t.at(240.0), TO);
        assert_eq!(t.at(1000.0), TO);
        assert_eq!(t.at(f64::NAN), TO);
        assert_eq!(t.at(f64::INFINITY), TO);
        assert!(!t.done(239.9));
        assert!(t.done(240.0));
        assert!(t.done(f64::NAN));
    }

    #[test]
    fn a_rect_tween_names_where_it_ends() {
        assert_eq!(tween().to(), TO);
    }

    #[test]
    fn a_delayed_rect_tween_waits_on_from() {
        let t = RectTween::new(FROM, TO, Tween::new(240, EASE_POP).delayed(50));
        assert_eq!(t.at(30.0), FROM);
        assert!(!t.done(289.0));
        assert!(t.done(290.0));
        assert_eq!(t.at(290.0), TO);
    }

    #[test]
    fn the_overshoot_stays_within_four_percent() {
        let t = tween();
        let edge = |a: i32, b: i32, v: i32| {
            let slack = (f64::from(b - a).abs() * 0.04).ceil() as i32;
            v >= a.min(b) - slack && v <= a.max(b) + slack
        };
        for ms in 0..=240 {
            let r = t.at(f64::from(ms));
            assert!(edge(FROM.x, TO.x, r.x), "x at {ms} ms: {}", r.x);
            assert!(edge(FROM.y, TO.y, r.y), "y at {ms} ms: {}", r.y);
            assert!(edge(FROM.w, TO.w, r.w), "w at {ms} ms: {}", r.w);
            assert!(edge(FROM.h, TO.h, r.h), "h at {ms} ms: {}", r.h);
        }
    }

    #[test]
    fn the_size_never_reaches_zero() {
        let to = Rect {
            x: 0,
            y: 0,
            w: 10,
            h: 10,
        };
        let t = RectTween::new(FROM, to, Tween::new(240, EASE_POP));
        for ms in 0..=300 {
            let r = t.at(f64::from(ms));
            assert!(r.w >= 1 && r.h >= 1, "{r:?} at {ms} ms");
        }
        let tiny = RectTween::new(
            Rect {
                x: 0,
                y: 0,
                w: 1,
                h: 1,
            },
            Rect {
                x: 0,
                y: 0,
                w: 1,
                h: 1,
            },
            Tween::new(240, EASE_POP),
        );
        assert!((0..=240).all(|ms| {
            let r = tiny.at(f64::from(ms));
            r.w >= 1 && r.h >= 1
        }));
    }
}
