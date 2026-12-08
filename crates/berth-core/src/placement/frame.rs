//! Conversions between a window's visible frame and the rectangle handed to
//! `SetWindowPos`, plus screen lookup. Physical pixels throughout.

use crate::layout::{MonitorInfo, Rect};

/// Rectangle to give `SetWindowPos` so the *visible* frame lands on `target`.
///
/// Windows 10/11 top-level windows carry invisible resize borders; they are
/// `frame - window` on each side (`window` is `GetWindowRect`, `frame` is the
/// DWM extended frame bounds), and are added back around `target`.
pub fn outer_for(target: Rect, window: Rect, frame: Rect) -> Rect {
    let left = frame.x - window.x;
    let top = frame.y - window.y;
    let right = (window.x + window.w) - (frame.x + frame.w);
    let bottom = (window.y + window.h) - (frame.y + frame.h);
    Rect {
        x: target.x - left,
        y: target.y - top,
        w: target.w + left + right,
        h: target.h + top + bottom,
    }
}

/// Visible frame for a window that cannot resize: its own size, centred in
/// `target`, then kept inside `zone`.
pub fn fixed_in(target: Rect, frame: Rect, zone: Rect) -> Rect {
    let w = frame.w.min(zone.w).max(1);
    let h = frame.h.min(zone.h).max(1);
    let x = (target.x + (target.w - w) / 2).clamp(zone.x, (zone.x + zone.w - w).max(zone.x));
    let y = (target.y + (target.h - h) / 2).clamp(zone.y, (zone.y + zone.h - h).max(zone.y));
    Rect { x, y, w, h }
}

/// Index of the monitor whose bounds overlap `frame` the most, `None` when
/// no monitor overlaps it.
pub fn screen_of(frame: Rect, monitors: &[MonitorInfo]) -> Option<usize> {
    let overlap = |m: &MonitorInfo| {
        let b = m.bounds;
        let w = (frame.x + frame.w).min(b.x + b.w) - frame.x.max(b.x);
        let h = (frame.y + frame.h).min(b.y + b.h) - frame.y.max(b.y);
        if w > 0 && h > 0 {
            i64::from(w) * i64::from(h)
        } else {
            0
        }
    };
    monitors
        .iter()
        .enumerate()
        .map(|(i, m)| (i, overlap(m)))
        .filter(|&(_, area)| area > 0)
        .max_by_key(|&(i, area)| (area, std::cmp::Reverse(i)))
        .map(|(i, _)| i)
}

#[cfg(test)]
mod tests {
    use super::super::fixtures::{portrait, primary};
    use super::*;

    #[test]
    fn outer_adds_the_invisible_borders() {
        let window = Rect {
            x: 100,
            y: 100,
            w: 1000,
            h: 800,
        };
        let frame = Rect {
            x: 107,
            y: 100,
            w: 986,
            h: 793,
        };
        assert_eq!(
            outer_for(
                Rect {
                    x: 12,
                    y: 52,
                    w: 1902,
                    h: 999
                },
                window,
                frame
            ),
            Rect {
                x: 5,
                y: 52,
                w: 1916,
                h: 1006
            }
        );
    }

    #[test]
    fn fixed_size_window_is_centred_in_the_target() {
        assert_eq!(
            fixed_in(
                Rect {
                    x: 12,
                    y: 52,
                    w: 1902,
                    h: 999
                },
                Rect {
                    x: 0,
                    y: 0,
                    w: 400,
                    h: 300
                },
                Rect {
                    x: 0,
                    y: 40,
                    w: 3840,
                    h: 2035
                }
            ),
            Rect {
                x: 763,
                y: 401,
                w: 400,
                h: 300
            }
        );
    }

    #[test]
    fn fixed_size_window_larger_than_the_zone_is_bounded() {
        let zone = Rect {
            x: 0,
            y: 40,
            w: 1000,
            h: 500,
        };
        let r = fixed_in(
            zone,
            Rect {
                x: 0,
                y: 0,
                w: 2000,
                h: 900,
            },
            zone,
        );
        assert_eq!(
            r,
            Rect {
                x: 0,
                y: 40,
                w: 1000,
                h: 500
            }
        );
    }

    #[test]
    fn screen_is_the_largest_overlap_else_none() {
        let ms = [primary(), portrait()];
        assert_eq!(
            screen_of(
                Rect {
                    x: -300,
                    y: 100,
                    w: 1000,
                    h: 500
                },
                &ms
            ),
            Some(0)
        );
        assert_eq!(
            screen_of(
                Rect {
                    x: -900,
                    y: 100,
                    w: 1000,
                    h: 500
                },
                &ms
            ),
            Some(1)
        );
        assert_eq!(
            screen_of(
                Rect {
                    x: 9000,
                    y: 9000,
                    w: 10,
                    h: 10
                },
                &ms
            ),
            None
        );
    }
}
