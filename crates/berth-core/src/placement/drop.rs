//! Which place a pointer gives while Ctrl is held during a window drag.
//!
//! The zone is cut in bands, tested in a fixed order, so that every point of it
//! belongs to exactly one place. [`drop_zone`] answers for one free zone;
//! [`drop_zone_at`] picks the pointer's screen and cuts its free zone. It does not
//! read the keyboard or draw anything.

use super::edges::DragZone;
use super::thirds::{span, Orientation};
use super::zone::{free_zone, margin_px, PlaceKey};
use crate::layout::{MonitorInfo, Rect};

/// Width of a corner, in logical pixels, from each of its two edges.
const CORNER: i32 = 120;
/// Height of the band along the top that gives `Fill`, in logical pixels.
const TOP: i32 = 48;
/// Half the width of the band around the middle that gives a half.
const HALVES: i32 = 32;
/// Half the width of the band around a gap between thirds that gives two thirds.
const TWO_THIRDS: i32 = 24;

/// The band edges of a zone, in physical pixels.
///
/// `drop_zone` compares the pointer with these; the overlay cuts along the same
/// edges, so what it draws is what the pointer gets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Bands {
    /// Corner width, from each of the two edges.
    pub corner: i32,
    /// Height of the `Fill` band along the top.
    pub top: i32,
    /// Half the width of the halves band.
    pub half: i32,
    /// Half the width of a two-thirds band.
    pub two_thirds: i32,
    /// Middle of the zone along the split axis.
    pub c: i32,
    /// Centre of the margin gap between the first and the middle third.
    pub b0: i32,
    /// Centre of the margin gap between the middle and the last third.
    pub b1: i32,
}

/// Physical pixels of a logical length.
fn px(logical: i32, dpi_scale: f64) -> i32 {
    (f64::from(logical) * dpi_scale).round() as i32
}

/// The edge of third `index` along the split axis, plus half the margin: the middle
/// of the gap that follows it.
fn gap_centre(zone: Rect, margin: i32, orientation: Orientation, index: usize) -> i32 {
    let third = span(zone, margin, orientation, index, 1);
    let end = match orientation {
        Orientation::Landscape => third.x + third.w,
        Orientation::Portrait => third.y + third.h,
    };
    end + margin / 2
}

/// The bands of `zone` at `dpi_scale`, with `margin` between placed windows.
///
/// The split axis is x on a landscape screen and y on a portrait one.
pub(crate) fn bands(zone: Rect, margin: i32, orientation: Orientation, dpi_scale: f64) -> Bands {
    let (start, len) = match orientation {
        Orientation::Landscape => (zone.x, zone.w),
        Orientation::Portrait => (zone.y, zone.h),
    };
    Bands {
        corner: px(CORNER, dpi_scale),
        top: px(TOP, dpi_scale),
        half: px(HALVES, dpi_scale),
        two_thirds: px(TWO_THIRDS, dpi_scale),
        c: start + len / 2,
        b0: gap_centre(zone, margin, orientation, 0),
        b1: gap_centre(zone, margin, orientation, 1),
    }
}

/// The place a pointer at `cursor` gives inside `zone`, or `None` outside it.
///
/// `zone` is the free zone of the pointer's screen. Bands are half-open and the first
/// match wins: a corner quarter, then `Fill` along the top, then the halves band at
/// the middle (left and right on a landscape screen, top and bottom on a portrait
/// one), then the two-thirds bands over the gaps between thirds, then the third
/// holding the pointer. `Center` is never given.
pub fn drop_zone(
    cursor: (i32, i32),
    zone: Rect,
    margin: i32,
    orientation: Orientation,
    dpi_scale: f64,
) -> Option<PlaceKey> {
    let (x, y) = cursor;
    let (right, bottom) = (zone.x + zone.w, zone.y + zone.h);
    if x < zone.x || x >= right || y < zone.y || y >= bottom {
        return None;
    }
    let b = bands(zone, margin, orientation, dpi_scale);
    let side = if x < zone.x + b.corner {
        Some(false)
    } else if x >= right - b.corner {
        Some(true)
    } else {
        None
    };
    let level = if y < zone.y + b.corner {
        Some(false)
    } else if y >= bottom - b.corner {
        Some(true)
    } else {
        None
    };
    match (side, level) {
        (Some(false), Some(false)) => return Some(PlaceKey::TopLeft),
        (Some(true), Some(false)) => return Some(PlaceKey::TopRight),
        (Some(false), Some(true)) => return Some(PlaceKey::BottomLeft),
        (Some(true), Some(true)) => return Some(PlaceKey::BottomRight),
        _ => {}
    }
    if y < zone.y + b.top {
        return Some(PlaceKey::Fill);
    }
    let (u, first_half, second_half) = match orientation {
        Orientation::Landscape => (x, PlaceKey::LeftHalf, PlaceKey::RightHalf),
        Orientation::Portrait => (y, PlaceKey::TopHalf, PlaceKey::BottomHalf),
    };
    let within = |centre: i32, half: i32| (centre - half..centre + half).contains(&u);
    Some(if within(b.c, b.half) {
        if u < b.c {
            first_half
        } else {
            second_half
        }
    } else if within(b.b0, b.two_thirds) {
        PlaceKey::FirstTwoThirds
    } else if within(b.b1, b.two_thirds) {
        PlaceKey::LastTwoThirds
    } else if u < b.b0 {
        PlaceKey::FirstThird
    } else if u < b.b1 {
        PlaceKey::MiddleThird
    } else {
        PlaceKey::LastThird
    })
}

/// The index of the first screen in `monitors` whose bounds hold `cursor`, or `None`.
pub fn screen_at(cursor: (i32, i32), monitors: &[MonitorInfo]) -> Option<usize> {
    let (x, y) = cursor;
    monitors.iter().position(|m| {
        let b = m.bounds;
        x >= b.x && x < b.x + b.w && y >= b.y && y < b.y + b.h
    })
}

/// The drop zone under `cursor` while Ctrl is held: [`drop_zone`] on the free zone of
/// the pointer's screen, with the margin `gap` gives at that screen's scale, along its
/// orientation.
///
/// `None` off every screen, and outside the free zone (on the bar, on the dock strip).
/// `shared_edge` is always false: a drop zone acts at once, with no dwell.
pub fn drop_zone_at(
    cursor: (i32, i32),
    monitors: &[MonitorInfo],
    dock: Option<Rect>,
    gap: u16,
) -> Option<DragZone> {
    let monitor = screen_at(cursor, monitors)?;
    let m = monitors.get(monitor)?;
    let zone = free_zone(m, dock);
    let margin = margin_px(gap, m.dpi_scale);
    let orientation = Orientation::of(m.bounds);
    let key = drop_zone(cursor, zone, margin, orientation, m.dpi_scale)?;
    Some(DragZone {
        monitor,
        key,
        shared_edge: false,
    })
}

#[cfg(test)]
mod tests;
