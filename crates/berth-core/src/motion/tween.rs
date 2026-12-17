//! A tween is a duration, a delay and a curve, asked for its progress at an elapsed time.
//! It reads no clock and moves no window: the caller passes the elapsed milliseconds.

use super::curve::CubicBezier;
use super::MotionLevel;
use crate::layout::Rect;

/// A timed move along a curve.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tween {
    /// How long the move lasts once it starts.
    pub duration_ms: u32,
    /// How long it waits before starting.
    pub delay_ms: u32,
    /// The curve of the move.
    pub curve: CubicBezier,
}

impl Tween {
    /// A tween with no delay.
    pub const fn new(duration_ms: u32, curve: CubicBezier) -> Tween {
        Tween {
            duration_ms,
            delay_ms: 0,
            curve,
        }
    }

    /// The same tween, starting `delay_ms` later.
    pub const fn delayed(self, delay_ms: u32) -> Tween {
        Tween { delay_ms, ..self }
    }

    /// Progress after `elapsed_ms`: 0 before the delay, along the curve after it, exactly 1
    /// once done.
    pub fn at(&self, elapsed_ms: f64) -> f64 {
        if self.done(elapsed_ms) {
            return 1.0;
        }
        let local = elapsed_ms - f64::from(self.delay_ms);
        if local <= 0.0 {
            return 0.0;
        }
        self.curve.ease(local / f64::from(self.duration_ms))
    }

    /// Whether `elapsed_ms` reached the delay plus the duration.
    pub fn done(&self, elapsed_ms: f64) -> bool {
        elapsed_ms >= f64::from(self.delay_ms) + f64::from(self.duration_ms)
    }
}

/// Linear interpolation; `k` may leave `[0, 1]`.
pub fn lerp(from: f64, to: f64, k: f64) -> f64 {
    from + (to - from) * k
}

/// Interpolates every field of a rectangle, rounding each to a whole pixel.
pub fn lerp_rect(from: Rect, to: Rect, k: f64) -> Rect {
    let f = |a: i32, b: i32| lerp(f64::from(a), f64::from(b), k).round() as i32;
    Rect {
        x: f(from.x, to.x),
        y: f(from.y, to.y),
        w: f(from.w, to.w),
        h: f(from.h, to.h),
    }
}

/// The rectangle scaled by `scale` about its centre: `w' = round(w * s)`, and the origin
/// shifts by `round((w - w') / 2)`.
pub fn scale_about_center(rect: Rect, scale: f64) -> Rect {
    let w = (f64::from(rect.w) * scale).round() as i32;
    let h = (f64::from(rect.h) * scale).round() as i32;
    Rect {
        x: rect.x + (f64::from(rect.w - w) / 2.0).round() as i32,
        y: rect.y + (f64::from(rect.h - h) / 2.0).round() as i32,
        w,
        h,
    }
}

/// The delay of the `index`th item of a cascade: `index * step_ms` under `Full`, none
/// otherwise.
pub fn cascade_delay_ms(index: u32, step_ms: u32, level: MotionLevel) -> u32 {
    if level == MotionLevel::Full {
        index.saturating_mul(step_ms)
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::Rect;
    use crate::motion::curve::EASE_POP;
    use crate::motion::MotionLevel;

    #[test]
    fn a_tween_waits_for_its_delay() {
        let t = Tween::new(200, EASE_POP).delayed(50);
        assert_eq!(t.at(40.0), 0.0);
        assert!(!t.done(249.0));
        assert!(t.done(250.0));
        assert_eq!(t.at(250.0), 1.0);
    }

    #[test]
    fn lerp_rect_rounds_each_field() {
        let from = Rect {
            x: 0,
            y: 0,
            w: 100,
            h: 100,
        };
        let to = Rect {
            x: 10,
            y: 20,
            w: 200,
            h: 300,
        };
        assert_eq!(
            lerp_rect(from, to, 0.5),
            Rect {
                x: 5,
                y: 10,
                w: 150,
                h: 200
            }
        );
    }

    #[test]
    fn scale_about_center_keeps_the_center() {
        let r = Rect {
            x: 100,
            y: 100,
            w: 1000,
            h: 500,
        };
        assert_eq!(
            scale_about_center(r, 0.94),
            Rect {
                x: 130,
                y: 115,
                w: 940,
                h: 470
            }
        );
    }

    #[test]
    fn cascade_only_under_full() {
        assert_eq!(cascade_delay_ms(3, 50, MotionLevel::Full), 150);
        assert_eq!(cascade_delay_ms(3, 50, MotionLevel::Reduced), 0);
        assert_eq!(cascade_delay_ms(3, 50, MotionLevel::None), 0);
    }
}
