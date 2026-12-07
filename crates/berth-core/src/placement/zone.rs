//! Places a window can take on a screen and the rectangle each one covers.
//!
//! Rectangles here are *visible frames*; converting to what `SetWindowPos`
//! expects is `frame::outer_for`'s job. All values are physical pixels.

use serde::{Deserialize, Serialize};

use crate::layout::{MonitorInfo, Rect};

/// A named place on a screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PlaceKey {
    /// Left half of the zone.
    LeftHalf,
    /// Right half of the zone.
    RightHalf,
    /// The whole zone.
    Fill,
    /// Window's own size, centred.
    Center,
    /// Top-left quarter.
    TopLeft,
    /// Top-right quarter.
    TopRight,
    /// Bottom-left quarter.
    BottomLeft,
    /// Bottom-right quarter.
    BottomRight,
}

impl PlaceKey {
    /// Every place, in display order.
    pub const ALL: [PlaceKey; 8] = [
        PlaceKey::LeftHalf,
        PlaceKey::RightHalf,
        PlaceKey::Fill,
        PlaceKey::Center,
        PlaceKey::TopLeft,
        PlaceKey::TopRight,
        PlaceKey::BottomLeft,
        PlaceKey::BottomRight,
    ];
}

/// Gap between a placed window and its neighbours, in physical pixels.
///
/// `gap` is in logical pixels; the result is floored, never negative.
pub fn margin_px(gap: u16, dpi_scale: f64) -> i32 {
    ((f64::from(gap) * dpi_scale).floor() as i32).max(0)
}

/// The part of a monitor's work area a window may be placed in.
///
/// Stops above `dock` when the dock sits on this monitor and overlaps the
/// bottom of the work area; a dock on another screen changes nothing.
pub fn free_zone(monitor: &MonitorInfo, dock: Option<Rect>) -> Rect {
    let work = monitor.work;
    let Some(dock) = dock else { return work };
    let on_screen = dock.x < monitor.bounds.x + monitor.bounds.w
        && dock.x + dock.w > monitor.bounds.x
        && dock.y < monitor.bounds.y + monitor.bounds.h
        && dock.y + dock.h > monitor.bounds.y;
    let bottom = work.y + work.h;
    if on_screen && dock.y < bottom && dock.y > work.y {
        Rect {
            h: dock.y - work.y,
            ..work
        }
    } else {
        work
    }
}

/// Visible frame wanted for `key` in `zone` with `margin` around each window.
///
/// `frame` is the window's current visible frame; only `Center` reads it.
/// Width and height never drop below 1.
pub fn target_rect(key: PlaceKey, zone: Rect, margin: i32, frame: Rect) -> Rect {
    let m = margin;
    let half_w = ((zone.w - 3 * m) / 2).max(1);
    let half_h = ((zone.h - 3 * m) / 2).max(1);
    let left_x = zone.x + m;
    let right_x = left_x + half_w + m;
    let right_w = (zone.x + zone.w - m - right_x).max(1);
    let top_y = zone.y + m;
    let bottom_y = top_y + half_h + m;
    let bottom_h = (zone.y + zone.h - m - bottom_y).max(1);
    let full_w = (zone.w - 2 * m).max(1);
    let full_h = (zone.h - 2 * m).max(1);
    let rect = |x, y, w, h| Rect { x, y, w, h };
    match key {
        PlaceKey::Fill => rect(left_x, top_y, full_w, full_h),
        PlaceKey::LeftHalf => rect(left_x, top_y, half_w, full_h),
        PlaceKey::RightHalf => rect(right_x, top_y, right_w, full_h),
        PlaceKey::TopLeft => rect(left_x, top_y, half_w, half_h),
        PlaceKey::TopRight => rect(right_x, top_y, right_w, half_h),
        PlaceKey::BottomLeft => rect(left_x, bottom_y, half_w, bottom_h),
        PlaceKey::BottomRight => rect(right_x, bottom_y, right_w, bottom_h),
        PlaceKey::Center => {
            let w = frame.w.clamp(1, full_w);
            let h = frame.h.clamp(1, full_h);
            rect(zone.x + (zone.w - w) / 2, zone.y + (zone.h - h) / 2, w, h)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::fixtures::{portrait, primary, DOCK};
    use super::*;

    const Z: Rect = Rect {
        x: 0,
        y: 40,
        w: 3840,
        h: 2035,
    };
    const F: Rect = Rect {
        x: 500,
        y: 500,
        w: 800,
        h: 600,
    };

    #[test]
    fn margin_matches_the_trial() {
        assert_eq!(
            (
                margin_px(10, 1.25),
                margin_px(10, 1.5),
                margin_px(0, 1.25),
                margin_px(24, 1.0)
            ),
            (12, 15, 0, 24)
        );
    }

    #[test]
    fn free_zone_stops_above_the_dock_on_its_screen_only() {
        assert_eq!(free_zone(&primary(), Some(DOCK)), Z);
        assert_eq!(free_zone(&portrait(), Some(DOCK)), portrait().work);
        assert_eq!(free_zone(&primary(), None), primary().work);
    }

    #[test]
    fn halves_fill_and_quarters_on_the_primary() {
        let r = |x, y, w, h| Rect { x, y, w, h };
        assert_eq!(
            target_rect(PlaceKey::LeftHalf, Z, 12, F),
            r(12, 52, 1902, 2011)
        );
        assert_eq!(
            target_rect(PlaceKey::RightHalf, Z, 12, F),
            r(1926, 52, 1902, 2011)
        );
        assert_eq!(target_rect(PlaceKey::Fill, Z, 12, F), r(12, 52, 3816, 2011));
        assert_eq!(
            target_rect(PlaceKey::TopLeft, Z, 12, F),
            r(12, 52, 1902, 999)
        );
        assert_eq!(
            target_rect(PlaceKey::BottomRight, Z, 12, F),
            r(1926, 1063, 1902, 1000)
        );
        assert_eq!(
            target_rect(PlaceKey::Center, Z, 12, F),
            r(1520, 757, 800, 600)
        );
    }

    #[test]
    fn margin_zero_halves_touch() {
        let l = target_rect(PlaceKey::LeftHalf, Z, 0, Z);
        let r = target_rect(PlaceKey::RightHalf, Z, 0, Z);
        assert_eq!((l.x + l.w, r.x, r.x + r.w), (1920, 1920, 3840));
    }

    #[test]
    fn left_half_on_the_portrait_screen_at_150() {
        let z = portrait().work;
        assert_eq!(
            target_rect(PlaceKey::LeftHalf, z, margin_px(10, 1.5), z),
            Rect {
                x: -2145,
                y: 63,
                w: 1057,
                h: 3762
            }
        );
    }

    #[test]
    fn center_shrinks_a_window_larger_than_the_zone() {
        let z = Rect {
            x: 0,
            y: 0,
            w: 1000,
            h: 800,
        };
        assert_eq!(
            target_rect(
                PlaceKey::Center,
                z,
                10,
                Rect {
                    x: 0,
                    y: 0,
                    w: 3000,
                    h: 3000
                }
            ),
            Rect {
                x: 10,
                y: 10,
                w: 980,
                h: 780
            }
        );
    }

    #[test]
    fn tiny_zone_never_gives_an_empty_rect() {
        let z = Rect {
            x: 0,
            y: 0,
            w: 40,
            h: 30,
        };
        for key in PlaceKey::ALL {
            let r = target_rect(key, z, 30, z);
            assert!(r.w >= 1 && r.h >= 1, "{key:?}");
        }
    }

    #[test]
    fn place_keys_serialize_in_camel_case() {
        assert_eq!(
            serde_json::to_string(&PlaceKey::TopLeft).unwrap(),
            "\"topLeft\""
        );
    }
}
