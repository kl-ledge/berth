//! Places a window can take on a screen and the rectangle each one covers.
//!
//! Rectangles here are *visible frames*; converting to what `SetWindowPos`
//! expects is `frame::outer_for`'s job. All values are physical pixels.

use serde::{Deserialize, Serialize};

use super::thirds::{span, Orientation};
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
    /// Top third on a portrait screen, left third otherwise.
    FirstThird,
    /// Middle third.
    MiddleThird,
    /// Bottom third on a portrait screen, right third otherwise.
    LastThird,
    /// Top two thirds on a portrait screen, left two thirds otherwise.
    FirstTwoThirds,
    /// Bottom two thirds on a portrait screen, right two thirds otherwise.
    LastTwoThirds,
    /// Top half of the zone, given by a Ctrl drag on a portrait screen; no chord.
    TopHalf,
    /// Bottom half of the zone, given by a Ctrl drag on a portrait screen; no chord.
    BottomHalf,
}

impl PlaceKey {
    /// Every place, in display order.
    pub const ALL: [PlaceKey; 15] = [
        PlaceKey::LeftHalf,
        PlaceKey::RightHalf,
        PlaceKey::Fill,
        PlaceKey::Center,
        PlaceKey::TopLeft,
        PlaceKey::TopRight,
        PlaceKey::BottomLeft,
        PlaceKey::BottomRight,
        PlaceKey::FirstThird,
        PlaceKey::MiddleThird,
        PlaceKey::LastThird,
        PlaceKey::FirstTwoThirds,
        PlaceKey::LastTwoThirds,
        PlaceKey::TopHalf,
        PlaceKey::BottomHalf,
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
/// Stops above the dock strip of `docks` that sits on this monitor and overlaps the
/// bottom of the work area; a dock on another screen changes nothing. With a dock on
/// every screen, each screen has its own strip, and the highest one on it wins.
pub fn free_zone(monitor: &MonitorInfo, docks: &[Rect]) -> Rect {
    let work = monitor.work;
    let bottom = work.y + work.h;
    let on_screen = |dock: &&Rect| {
        dock.x < monitor.bounds.x + monitor.bounds.w
            && dock.x + dock.w > monitor.bounds.x
            && dock.y < monitor.bounds.y + monitor.bounds.h
            && dock.y + dock.h > monitor.bounds.y
    };
    docks
        .iter()
        .filter(on_screen)
        .filter(|dock| dock.y < bottom && dock.y > work.y)
        .map(|dock| dock.y)
        .min()
        .map_or(work, |top| Rect {
            h: top - work.y,
            ..work
        })
}

/// Visible frame wanted for `key` in `zone` with `margin` around each window.
///
/// `orientation` is the screen's; only the thirds read it, splitting along
/// its long side. `frame` is the window's current visible frame; only
/// `Center` reads it. Width and height never drop below 1.
pub fn target_rect(
    key: PlaceKey,
    zone: Rect,
    margin: i32,
    orientation: Orientation,
    frame: Rect,
) -> Rect {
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
        PlaceKey::TopHalf => rect(left_x, top_y, full_w, half_h),
        PlaceKey::BottomHalf => rect(left_x, bottom_y, full_w, bottom_h),
        PlaceKey::TopLeft => rect(left_x, top_y, half_w, half_h),
        PlaceKey::TopRight => rect(right_x, top_y, right_w, half_h),
        PlaceKey::BottomLeft => rect(left_x, bottom_y, half_w, bottom_h),
        PlaceKey::BottomRight => rect(right_x, bottom_y, right_w, bottom_h),
        PlaceKey::FirstThird => span(zone, m, orientation, 0, 1),
        PlaceKey::MiddleThird => span(zone, m, orientation, 1, 1),
        PlaceKey::LastThird => span(zone, m, orientation, 2, 1),
        PlaceKey::FirstTwoThirds => span(zone, m, orientation, 0, 2),
        PlaceKey::LastTwoThirds => span(zone, m, orientation, 1, 2),
        PlaceKey::Center => {
            let w = frame.w.clamp(1, full_w);
            let h = frame.h.clamp(1, full_h);
            rect(zone.x + (zone.w - w) / 2, zone.y + (zone.h - h) / 2, w, h)
        }
    }
}

#[cfg(test)]
mod tests;
