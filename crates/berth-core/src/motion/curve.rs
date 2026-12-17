//! Cubic Bezier easing curves, the same four-number form CSS `cubic-bezier()` takes, so the
//! views and the Rust frame loop move along one curve. Pure: it reads no clock and moves
//! no window.

/// A CSS-style cubic Bezier from (0, 0) to (1, 1) with two control points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CubicBezier {
    /// First control point, x.
    pub x1: f64,
    /// First control point, y.
    pub y1: f64,
    /// Second control point, x.
    pub x2: f64,
    /// Second control point, y.
    pub y2: f64,
}

/// Soft landing, the default way in: `cubic-bezier(.2, .8, .2, 1)`.
pub const EASE_OUT_SOFT: CubicBezier = CubicBezier::new(0.2, 0.8, 0.2, 1.0);
/// Slow start, the way out: `cubic-bezier(.5, 0, .9, .5)`.
pub const EASE_IN_SOFT: CubicBezier = CubicBezier::new(0.5, 0.0, 0.9, 0.5);
/// Overshoots a little before it settles: `cubic-bezier(.34, 1.3, .64, 1)`.
pub const EASE_POP: CubicBezier = CubicBezier::new(0.34, 1.3, 0.64, 1.0);
/// Overshoots more, for a thing being born: `cubic-bezier(.2, .9, .25, 1.2)`.
pub const EASE_BORN: CubicBezier = CubicBezier::new(0.2, 0.9, 0.25, 1.2);
/// CSS `ease-out`: `cubic-bezier(0, 0, .58, 1)`.
pub const EASE_OUT: CubicBezier = CubicBezier::new(0.0, 0.0, 0.58, 1.0);
/// CSS `ease-in`: `cubic-bezier(.42, 0, 1, 1)`.
pub const EASE_IN: CubicBezier = CubicBezier::new(0.42, 0.0, 1.0, 1.0);

impl CubicBezier {
    /// A curve with control points `(x1, y1)` and `(x2, y2)`.
    pub const fn new(x1: f64, y1: f64, x2: f64, y2: f64) -> Self {
        Self { x1, y1, x2, y2 }
    }

    fn coord(a: f64, b: f64, t: f64) -> f64 {
        let u = 1.0 - t;
        3.0 * u * u * t * a + 3.0 * u * t * t * b + t * t * t
    }

    fn slope(a: f64, b: f64, t: f64) -> f64 {
        let u = 1.0 - t;
        3.0 * u * u * a + 6.0 * u * t * (b - a) + 3.0 * t * t * (1.0 - b)
    }

    /// The curve's value for a progress `x` in time, clamped to `[0, 1]`. The result may
    /// leave `[0, 1]` for the overshooting curves.
    pub fn ease(&self, x: f64) -> f64 {
        if x <= 0.0 {
            return 0.0;
        }
        if x >= 1.0 {
            return 1.0;
        }
        let mut t = x;
        let mut solved = false;
        for _ in 0..8 {
            let err = Self::coord(self.x1, self.x2, t) - x;
            if err.abs() < 1e-6 {
                solved = true;
                break;
            }
            let d = Self::slope(self.x1, self.x2, t);
            if d.abs() < 1e-6 {
                break;
            }
            t -= err / d;
        }
        if !solved {
            let (mut lo, mut hi) = (0.0, 1.0);
            t = x;
            while hi - lo > 1e-6 {
                if Self::coord(self.x1, self.x2, t) < x {
                    lo = t;
                } else {
                    hi = t;
                }
                t = (lo + hi) / 2.0;
            }
        }
        Self::coord(self.y1, self.y2, t.clamp(0.0, 1.0))
    }

    /// The CSS form, without leading zeros: `cubic-bezier(.34, 1.3, .64, 1)`.
    pub fn css(&self) -> String {
        let n = |v: f64| {
            let s = format!("{v}");
            s.strip_prefix("0.")
                .map_or(s.clone(), |rest| format!(".{rest}"))
        };
        format!(
            "cubic-bezier({}, {}, {}, {})",
            n(self.x1),
            n(self.y1),
            n(self.x2),
            n(self.y2)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn css_drops_the_leading_zero() {
        assert_eq!(EASE_POP.css(), "cubic-bezier(.34, 1.3, .64, 1)");
        assert_eq!(EASE_IN_SOFT.css(), "cubic-bezier(.5, 0, .9, .5)");
    }

    #[test]
    fn the_ends_are_fixed() {
        for c in [
            EASE_OUT_SOFT,
            EASE_IN_SOFT,
            EASE_POP,
            EASE_BORN,
            EASE_OUT,
            EASE_IN,
        ] {
            assert!(c.ease(0.0).abs() < 1e-9);
            assert!((c.ease(1.0) - 1.0).abs() < 1e-9);
        }
    }

    #[test]
    fn a_straight_curve_is_the_identity() {
        assert!((CubicBezier::new(0.0, 0.0, 1.0, 1.0).ease(0.3) - 0.3).abs() < 1e-6);
    }

    #[test]
    fn pop_overshoots() {
        assert!(EASE_POP.ease(0.6) > 1.0);
    }

    #[test]
    fn ease_in_soft_starts_slow() {
        assert!(EASE_IN_SOFT.ease(0.5) < 0.25);
    }

    #[test]
    fn ease_out_soft_is_monotonic() {
        let mut prev = 0.0;
        for i in 0..=100 {
            let y = EASE_OUT_SOFT.ease(f64::from(i) / 100.0);
            assert!(y >= prev, "dropped at {i}");
            prev = y;
        }
    }

    #[test]
    fn input_outside_is_clamped() {
        assert_eq!(EASE_POP.ease(-1.0), 0.0);
        assert_eq!(EASE_POP.ease(2.0), 1.0);
    }
}
