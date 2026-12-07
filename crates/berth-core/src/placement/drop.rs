//! Which place a pointer gives while Ctrl is held during a window drag.
//!
//! The set is the owner's reduced one: the two halves on a landscape screen; on a
//! portrait screen, the top and bottom halves around the middle and the three thirds
//! elsewhere. Corners, `Fill`, the two-thirds and `Center` stay keyboard-only.
//! [`drop_zone`] answers for one free zone; [`drop_zone_at`] picks the pointer's
//! screen and cuts its free zone. It does not read the keyboard or draw anything.

use super::edges::DragZone;
use super::thirds::{span, Orientation};
use super::zone::{free_zone, margin_px, PlaceKey};
use crate::layout::{MonitorInfo, Rect};

/// Half the height of the portrait halves band, in logical pixels: the band runs
/// from 120 above the zone's middle to 120 below it, 240 in all.
///
/// The owner's choice, and theirs to tune; it lives only here.
pub(crate) const HALVES_BAND_HALF: i32 = 120;

/// The band edges of a zone along its split axis, in physical pixels.
///
/// `drop_zone` compares the pointer with these; the overlay cuts along the same
/// edges, so what it draws is what the pointer gets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Bands {
    /// Middle of the zone along the split axis: the line between the two halves.
    pub c: i32,
    /// Half the height of the portrait halves band, [`HALVES_BAND_HALF`] at the
    /// screen's scale. Landscape ignores it.
    pub half: i32,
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
        c: start + len / 2,
        half: px(HALVES_BAND_HALF, dpi_scale),
        b0: gap_centre(zone, margin, orientation, 0),
        b1: gap_centre(zone, margin, orientation, 1),
    }
}

/// The place a pointer at `cursor` gives inside `zone`, or `None` outside it.
///
/// `zone` is the free zone of the pointer's screen; it is half-open on every side.
/// On a landscape screen the middle `c` splits it into `LeftHalf` and `RightHalf`.
/// On a portrait screen, `c - half <= y < c + half` gives `TopHalf` above `c` and
/// `BottomHalf` from it; anywhere else, the third holding `y` (before `b0`, before
/// `b1`, after). The halves band is tested first, so on a small zone it may cover
/// the middle third entirely.
pub fn drop_zone(
    cursor: (i32, i32),
    zone: Rect,
    margin: i32,
    orientation: Orientation,
    dpi_scale: f64,
) -> Option<PlaceKey> {
    let (x, y) = cursor;
    if x < zone.x || x >= zone.x + zone.w || y < zone.y || y >= zone.y + zone.h {
        return None;
    }
    let b = bands(zone, margin, orientation, dpi_scale);
    Some(match orientation {
        Orientation::Landscape if x < b.c => PlaceKey::LeftHalf,
        Orientation::Landscape => PlaceKey::RightHalf,
        Orientation::Portrait if (b.c - b.half..b.c + b.half).contains(&y) => {
            if y < b.c {
                PlaceKey::TopHalf
            } else {
                PlaceKey::BottomHalf
            }
        }
        Orientation::Portrait if y < b.b0 => PlaceKey::FirstThird,
        Orientation::Portrait if y < b.b1 => PlaceKey::MiddleThird,
        Orientation::Portrait => PlaceKey::LastThird,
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
