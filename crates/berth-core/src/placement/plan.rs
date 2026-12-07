//! Plans one window move: which screen, which rectangle, whether to restore
//! first. Pure; the caller performs the move.

use super::frame::{fixed_in, outer_for, screen_of};
use super::thirds::Orientation;
use super::zone::{free_zone, margin_px, target_rect, PlaceKey};
use crate::layout::{primary_of, MonitorInfo, Rect};

/// What the caller knows about the window to place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowState {
    /// `GetWindowRect`, invisible borders included.
    pub window: Rect,
    /// Visible frame (DWM extended frame bounds).
    pub frame: Rect,
    /// Whether the window can be resized.
    pub resizable: bool,
    /// Whether the window is currently maximized.
    pub maximized: bool,
}

/// A planned move.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Move {
    /// Restore the window before moving it (a maximized window ignores
    /// `SetWindowPos` sizes).
    pub restore_first: bool,
    /// Rectangle to give `SetWindowPos`.
    pub outer: Rect,
}

/// Plans putting a window in `key`'s place on the screen it mostly sits on,
/// or on the primary screen when it overlaps none.
///
/// `gap` is the margin in logical pixels. Returns `None` when `monitors` is
/// empty.
pub fn plan_move(
    key: PlaceKey,
    state: &WindowState,
    monitors: &[MonitorInfo],
    dock: Option<Rect>,
    gap: u16,
) -> Option<Move> {
    let monitor = screen_of(state.frame, monitors)
        .map(|i| &monitors[i])
        .or_else(|| primary_of(monitors))?;
    let target = place_frame(key, monitor, dock, gap, state.frame, state.resizable);
    Some(Move {
        restore_first: state.maximized,
        outer: outer_for(target, state.window, state.frame),
    })
}

/// The visible frame a window whose frame is `frame` takes in `key`'s place on
/// `monitor`: the place itself, or, for a window that cannot be resized, its own size
/// centred in the place and bounded by the free zone. [`plan_move`] and the drag's
/// preview both use it, so the preview shows where the drop puts the window.
///
/// `gap` is the margin in logical pixels.
pub fn place_frame(
    key: PlaceKey,
    monitor: &MonitorInfo,
    dock: Option<Rect>,
    gap: u16,
    frame: Rect,
    resizable: bool,
) -> Rect {
    let zone = free_zone(monitor, dock);
    let margin = margin_px(gap, monitor.dpi_scale);
    let orientation = Orientation::of(monitor.bounds);
    let target = target_rect(key, zone, margin, orientation, frame);
    if resizable {
        target
    } else {
        fixed_in(target, frame, zone)
    }
}

#[cfg(test)]
mod tests {
    use super::super::fixtures::{portrait, primary, DOCK};
    use super::*;

    fn state(resizable: bool, maximized: bool) -> WindowState {
        WindowState {
            window: Rect {
                x: -7,
                y: 33,
                w: 3854,
                h: 2134,
            },
            frame: Rect {
                x: 0,
                y: 40,
                w: 3840,
                h: 2120,
            },
            resizable,
            maximized,
        }
    }

    #[test]
    fn maximized_window_is_restored_first() {
        let mv = plan_move(
            PlaceKey::LeftHalf,
            &state(true, true),
            &[primary()],
            Some(DOCK),
            10,
        )
        .unwrap();
        assert!(mv.restore_first);
        assert_eq!(
            mv.outer,
            Rect {
                x: 5,
                y: 45,
                w: 1916,
                h: 2025
            }
        );
    }

    #[test]
    fn plan_uses_fixed_size_for_a_window_that_cannot_resize() {
        let s = WindowState {
            window: Rect {
                x: 100,
                y: 100,
                w: 400,
                h: 300,
            },
            frame: Rect {
                x: 100,
                y: 100,
                w: 400,
                h: 300,
            },
            resizable: false,
            maximized: false,
        };
        let mv = plan_move(PlaceKey::LeftHalf, &s, &[primary()], Some(DOCK), 10).unwrap();
        assert!(!mv.restore_first);
        assert_eq!((mv.outer.w, mv.outer.h), (400, 300));
        // Centred in the left half (12, 52, 1902, 2011).
        assert_eq!((mv.outer.x, mv.outer.y), (763, 907));
    }

    #[test]
    fn place_frame_centres_a_fixed_size_window_and_fills_the_place_otherwise() {
        let frame = Rect {
            x: 100,
            y: 100,
            w: 400,
            h: 300,
        };
        let fixed = place_frame(PlaceKey::LeftHalf, &primary(), Some(DOCK), 10, frame, false);
        assert_eq!(
            fixed,
            Rect {
                x: 763,
                y: 907,
                w: 400,
                h: 300
            }
        );
        let free = place_frame(PlaceKey::LeftHalf, &primary(), Some(DOCK), 10, frame, true);
        assert_eq!(
            free,
            Rect {
                x: 12,
                y: 52,
                w: 1902,
                h: 2011
            }
        );
    }

    #[test]
    fn plan_without_any_overlapping_screen_uses_the_primary() {
        let s = WindowState {
            window: Rect {
                x: 9000,
                y: 9000,
                w: 400,
                h: 300,
            },
            frame: Rect {
                x: 9000,
                y: 9000,
                w: 400,
                h: 300,
            },
            resizable: true,
            maximized: false,
        };
        let mv = plan_move(PlaceKey::Fill, &s, &[portrait(), primary()], None, 0).unwrap();
        assert_eq!(
            mv.outer,
            Rect {
                x: 0,
                y: 40,
                w: 3840,
                h: 2120
            }
        );
    }

    #[test]
    fn plan_without_screens_is_none() {
        assert_eq!(
            plan_move(PlaceKey::Fill, &state(true, false), &[], None, 10),
            None
        );
    }

    #[test]
    fn place_frame_reads_the_orientation_of_the_screen() {
        let f = Rect {
            x: -2000,
            y: 500,
            w: 800,
            h: 600,
        };
        assert_eq!(
            place_frame(PlaceKey::FirstThird, &portrait(), Some(DOCK), 10, f, true),
            Rect {
                x: -2145,
                y: 63,
                w: 2130,
                h: 1244
            }
        );
        assert_eq!(
            place_frame(PlaceKey::FirstThird, &primary(), Some(DOCK), 10, f, true),
            Rect {
                x: 12,
                y: 52,
                w: 1264,
                h: 2011
            }
        );
    }

    #[test]
    fn place_frame_gives_the_bottom_half_of_the_portrait_screen() {
        let f = Rect {
            x: -2000,
            y: 500,
            w: 800,
            h: 600,
        };
        assert_eq!(
            place_frame(PlaceKey::BottomHalf, &portrait(), Some(DOCK), 10, f, true),
            Rect {
                x: -2145,
                y: 1951,
                w: 2130,
                h: 1874
            }
        );
    }

    #[test]
    fn a_fixed_size_window_centres_in_the_third() {
        let f = Rect {
            x: -2000,
            y: 500,
            w: 800,
            h: 600,
        };
        assert_eq!(
            place_frame(PlaceKey::FirstThird, &portrait(), Some(DOCK), 10, f, false),
            Rect {
                x: -1480,
                y: 385,
                w: 800,
                h: 600
            }
        );
    }

    #[test]
    fn maximized_window_on_the_portrait_screen_takes_the_top_third() {
        let st = WindowState {
            window: Rect {
                x: -2169,
                y: 39,
                w: 2178,
                h: 3810,
            },
            frame: portrait().work,
            resizable: true,
            maximized: true,
        };
        let ms = [primary(), portrait()];
        let mv = plan_move(PlaceKey::FirstThird, &st, &ms, Some(DOCK), 10).unwrap();
        assert!(mv.restore_first);
        let third = Rect {
            x: -2145,
            y: 63,
            w: 2130,
            h: 1244,
        };
        assert_eq!(mv.outer, outer_for(third, st.window, st.frame));
    }
}
