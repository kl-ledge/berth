//! The motion contract: the durations, curves and frame values the views and the Rust
//! frame loop share, and how much motion the user wants. Pure: it reads no clock and moves
//! no window.
//!
//! `curve` holds the cubic-bezier curves, `tween` a timed move along one (with the
//! interpolation helpers), and `rect_tween` a rectangle easing between two places.

pub mod curve;
pub mod rect_tween;
pub mod tween;

use crate::settings::Motion;
pub use curve::{CubicBezier, EASE_BORN, EASE_IN, EASE_IN_SOFT, EASE_OUT, EASE_OUT_SOFT, EASE_POP};
pub use rect_tween::RectTween;
pub use tween::{cascade_delay_ms, lerp, lerp_rect, scale_about_center, Tween};

/// How much a surface moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotionLevel {
    /// Everything moves.
    Full,
    /// No movement; the short fades stay.
    Reduced,
    /// Everything is instant.
    None,
}

/// The level the setting and Windows' « Animation effects » give. `None` for
/// `system_animations` (unknown) counts as on, as Windows' default is.
pub fn motion_level(choice: Motion, system_animations: Option<bool>) -> MotionLevel {
    match choice {
        Motion::System if system_animations.unwrap_or(true) => MotionLevel::Full,
        Motion::System | Motion::Reduced => MotionLevel::Reduced,
        Motion::None => MotionLevel::None,
    }
}

/// A popup scales in.
pub const DUR_POP_MS: u32 = 200;
/// A popup leaves.
pub const DUR_OUT_MS: u32 = 120;
/// A dragged ghost settles.
pub const DUR_GHOST_MS: u32 = 160;
/// A card rises in.
pub const DUR_RISE_MS: u32 = 260;
/// A window resizes.
pub const DUR_RESIZE_MS: u32 = 260;
/// A new thing is born.
pub const DUR_BORN_MS: u32 = 420;
/// A halo pulses.
pub const DUR_HALO_MS: u32 = 700;
/// A tile moves to its place.
pub const DUR_PLACE_MS: u32 = 240;
/// A fade.
pub const DUR_FADE_MS: u32 = 150;
/// A day of the forecast comes in.
pub const DUR_DAY_MS: u32 = 220;
/// Gap between two days of a cascade.
pub const CASCADE_DAY_MS: u32 = 12;
/// Gap between two cards of a cascade.
pub const CASCADE_CARD_MS: u32 = 50;
/// The longest a leaving popup may take before it is hidden anyway.
pub const OUT_DEADLINE_MS: u32 = 160;
/// Stroke of the accent frame, in logical px.
pub const FRAME_STROKE_PX: f64 = 2.0;
/// Corner radius of the accent frame, in logical px.
pub const FRAME_RADIUS_PX: f64 = 14.0;
/// Fill of the accent frame, in percent.
pub const FRAME_FILL_PCT: u8 = 12;

/// The CSS custom properties the views read, name then value, in a fixed order. The
/// fixture `tests/fixtures/motion-tokens.json` is this list.
pub fn tokens() -> Vec<(&'static str, String)> {
    let ms = |v: u32| format!("{v}ms");
    vec![
        ("--ease-out-soft", EASE_OUT_SOFT.css()),
        ("--ease-in-soft", EASE_IN_SOFT.css()),
        ("--ease-pop", EASE_POP.css()),
        ("--ease-born", EASE_BORN.css()),
        ("--dur-pop", ms(DUR_POP_MS)),
        ("--dur-out", ms(DUR_OUT_MS)),
        ("--dur-ghost", ms(DUR_GHOST_MS)),
        ("--dur-rise", ms(DUR_RISE_MS)),
        ("--dur-resize", ms(DUR_RESIZE_MS)),
        ("--dur-born", ms(DUR_BORN_MS)),
        ("--dur-halo", ms(DUR_HALO_MS)),
        ("--dur-place", ms(DUR_PLACE_MS)),
        ("--dur-fade", ms(DUR_FADE_MS)),
        ("--dur-day", ms(DUR_DAY_MS)),
        ("--cascade-day", ms(CASCADE_DAY_MS)),
        ("--cascade-card", ms(CASCADE_CARD_MS)),
        ("--frame-stroke", format!("{FRAME_STROKE_PX}px")),
        ("--frame-radius", format!("{FRAME_RADIUS_PX}px")),
        ("--frame-fill", format!("{FRAME_FILL_PCT}%")),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Motion;

    #[test]
    fn motion_level_follows_the_table() {
        assert_eq!(motion_level(Motion::System, Some(true)), MotionLevel::Full);
        assert_eq!(motion_level(Motion::System, None), MotionLevel::Full);
        assert_eq!(
            motion_level(Motion::System, Some(false)),
            MotionLevel::Reduced
        );
        assert_eq!(
            motion_level(Motion::Reduced, Some(true)),
            MotionLevel::Reduced
        );
        assert_eq!(motion_level(Motion::None, Some(true)), MotionLevel::None);
    }

    #[test]
    fn tokens_are_the_spec_values() {
        let t = tokens();
        let has = |k: &str, v: &str| t.iter().any(|(a, b)| *a == k && b == v);
        assert!(has("--dur-pop", "200ms"));
        assert!(has("--dur-out", "120ms"));
        assert!(has("--frame-fill", "12%"));
        assert!(has("--ease-born", "cubic-bezier(.2, .9, .25, 1.2)"));
        assert_eq!(t.len(), 19);
    }
}
