//! How the placement preview appears at its place, frame by frame: pure, no window.
//!
//! Spec lot A §5: it appears in [`DUR_GHOST_MS`] (a fade, and `scale(.94)` → 1 under
//! `full`), fades only in [`DUR_FADE_MS`] under `reduced`, and is there at once under
//! `none`. [`super::preview`] shows each frame this gives.

use berth_core::layout::Rect;
use berth_core::motion::{scale_about_center, MotionLevel, DUR_FADE_MS, DUR_GHOST_MS, EASE_OUT};

/// One frame of the preview's appearance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GhostFrame {
    /// Where the frame stands now, physical pixels.
    pub rect: Rect,
    /// Its opacity, 0 (clear) to 255.
    pub opacity: u8,
}

/// The preview appearing on `target` at `level`, `elapsed_ms` after it began, and
/// whether more frames follow.
pub fn ghost_frame(level: MotionLevel, target: Rect, elapsed_ms: f64) -> (GhostFrame, bool) {
    let progress = |duration_ms: u32| EASE_OUT.ease((elapsed_ms / f64::from(duration_ms)).min(1.0));
    let opacity = |k: f64| (255.0 * k).round().clamp(0.0, 255.0) as u8;
    match level {
        MotionLevel::Full => {
            let k = progress(DUR_GHOST_MS);
            let frame = GhostFrame {
                rect: scale_about_center(target, 0.94 + 0.06 * k),
                opacity: opacity(k),
            };
            (frame, elapsed_ms < f64::from(DUR_GHOST_MS))
        }
        MotionLevel::Reduced => {
            let frame = GhostFrame {
                rect: target,
                opacity: opacity(progress(DUR_FADE_MS)),
            };
            (frame, elapsed_ms < f64::from(DUR_FADE_MS))
        }
        MotionLevel::None => (
            GhostFrame {
                rect: target,
                opacity: 255,
            },
            false,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TARGET: Rect = Rect {
        x: 100,
        y: 100,
        w: 1000,
        h: 500,
    };

    #[test]
    fn full_starts_small_and_clear() {
        let (frame, more) = ghost_frame(MotionLevel::Full, TARGET, 0.0);
        assert_eq!(
            frame.rect,
            Rect {
                x: 130,
                y: 115,
                w: 940,
                h: 470
            }
        );
        assert_eq!(frame.opacity, 0);
        assert!(more);
    }

    #[test]
    fn full_lands_on_the_place_at_160_ms() {
        let (frame, more) = ghost_frame(MotionLevel::Full, TARGET, 160.0);
        assert_eq!(
            frame,
            GhostFrame {
                rect: TARGET,
                opacity: 255
            }
        );
        assert!(!more);
    }

    #[test]
    fn full_grows_and_brightens_monotonically() {
        let mut last = ghost_frame(MotionLevel::Full, TARGET, 0.0).0;
        for step in 1..=10 {
            let (frame, _) = ghost_frame(MotionLevel::Full, TARGET, f64::from(step * 16));
            assert!(frame.rect.w >= last.rect.w, "width at {} ms", step * 16);
            assert!(frame.rect.h >= last.rect.h, "height at {} ms", step * 16);
            assert!(frame.opacity >= last.opacity, "opacity at {} ms", step * 16);
            last = frame;
        }
    }

    #[test]
    fn reduced_only_fades_in_150_ms() {
        for ms in [0.0, 40.0, 75.0, 149.0, 150.0] {
            assert_eq!(ghost_frame(MotionLevel::Reduced, TARGET, ms).0.rect, TARGET);
        }
        let (start, more) = ghost_frame(MotionLevel::Reduced, TARGET, 0.0);
        assert_eq!(start.opacity, 0);
        assert!(more);
        let (end, more) = ghost_frame(MotionLevel::Reduced, TARGET, 150.0);
        assert_eq!(end.opacity, 255);
        assert!(!more);
    }

    #[test]
    fn none_is_there_at_once() {
        let (frame, more) = ghost_frame(MotionLevel::None, TARGET, 0.0);
        assert_eq!(
            frame,
            GhostFrame {
                rect: TARGET,
                opacity: 255
            }
        );
        assert!(!more);
    }
}
