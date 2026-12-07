//! Where a window dragged by its title bar would land: the screen edges that
//! act as drop zones, and the state that tells a drag from a resize.
//!
//! Pure: the caller feeds cursor positions, frames and a clock; this module
//! never reads the mouse or moves a window.

use super::zone::{free_zone, PlaceKey};
use crate::layout::{MonitorInfo, Rect};

/// How long the pointer must rest in a zone on an edge shared with another
/// screen before it acts, so crossing to the neighbour does not trigger it.
pub const SHARED_EDGE_DWELL_MS: u64 = 400;

/// Width of the active band along a screen edge, in physical pixels.
///
/// 8 logical pixels scaled by `dpi_scale`, rounded.
pub fn edge_px(dpi_scale: f64) -> i32 {
    (8.0 * dpi_scale).round() as i32
}

/// A drop zone under the pointer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DragZone {
    /// Index of the screen in the slice given to [`zone_at`].
    pub monitor: usize,
    /// Place the window would take.
    pub key: PlaceKey,
    /// Another screen touches this edge at the pointer, so the zone waits for
    /// [`SHARED_EDGE_DWELL_MS`] before acting.
    pub shared_edge: bool,
}

fn contains(r: Rect, (x, y): (i32, i32)) -> bool {
    x >= r.x && x < r.x + r.w && y >= r.y && y < r.y + r.h
}

/// The zone under `cursor`, ignoring any dwell.
///
/// Left and right edges give a half, or a quarter when the pointer is in the
/// top or bottom quarter of the free zone (the part above `dock`). The top
/// edge, away from the side edges, gives `Fill`; the bottom edge gives
/// nothing. `None` when the pointer is not in a zone or on any screen.
pub fn zone_at(
    cursor: (i32, i32),
    monitors: &[MonitorInfo],
    dock: Option<Rect>,
) -> Option<DragZone> {
    let (monitor, m) = monitors
        .iter()
        .enumerate()
        .find(|(_, m)| contains(m.bounds, cursor))?;
    let (b, t) = (m.bounds, edge_px(m.dpi_scale));
    let (x, y) = cursor;
    let touches = |other: &MonitorInfo, on_line: bool| on_line && other.id != m.id;
    let shares_column = |o: &MonitorInfo| x >= o.bounds.x && x < o.bounds.x + o.bounds.w;
    let shares_row = |o: &MonitorInfo| y >= o.bounds.y && y < o.bounds.y + o.bounds.h;

    let (key, shared_edge) = if x < b.x + t || x >= b.x + b.w - t {
        let left = x < b.x + t;
        let free = free_zone(m, dock);
        let quarter = free.h / 4;
        let side = if y < free.y + quarter {
            if left {
                PlaceKey::TopLeft
            } else {
                PlaceKey::TopRight
            }
        } else if y >= free.y + free.h - quarter {
            if left {
                PlaceKey::BottomLeft
            } else {
                PlaceKey::BottomRight
            }
        } else if left {
            PlaceKey::LeftHalf
        } else {
            PlaceKey::RightHalf
        };
        let shared = monitors.iter().any(|o| {
            let abuts = if left {
                o.bounds.x + o.bounds.w == b.x
            } else {
                o.bounds.x == b.x + b.w
            };
            touches(o, abuts && shares_row(o))
        });
        (side, shared)
    } else if y < b.y + t {
        let shared = monitors
            .iter()
            .any(|o| touches(o, o.bounds.y + o.bounds.h == b.y && shares_column(o)));
        (PlaceKey::Fill, shared)
    } else {
        return None;
    };
    Some(DragZone {
        monitor,
        key,
        shared_edge,
    })
}

/// Follows one move-or-resize loop of a window.
#[derive(Debug, Clone)]
pub struct DragTracker {
    start: Rect,
    resized: bool,
    candidate: Option<(usize, PlaceKey)>,
    since_ms: u64,
}

impl DragTracker {
    /// Starts tracking a loop whose window begins at `start_frame`.
    pub fn new(start_frame: Rect) -> DragTracker {
        DragTracker {
            start: start_frame,
            resized: false,
            candidate: None,
            since_ms: 0,
        }
    }

    /// True once any frame seen had a different size from the start, for good.
    pub fn resized(&self) -> bool {
        self.resized
    }

    /// The zone that acts at `now_ms`, or `None`.
    ///
    /// Always `None` once the loop is a resize. A zone on a shared edge acts
    /// only after [`SHARED_EDGE_DWELL_MS`] in the same screen and place; leaving
    /// it restarts the wait. A `now_ms` that goes backwards counts as no time passed.
    pub fn update(
        &mut self,
        cursor: (i32, i32),
        frame: Rect,
        monitors: &[MonitorInfo],
        dock: Option<Rect>,
        now_ms: u64,
    ) -> Option<DragZone> {
        if frame.w != self.start.w || frame.h != self.start.h {
            self.resized = true;
        }
        if self.resized {
            return None;
        }
        let zone = zone_at(cursor, monitors, dock);
        let id = zone.map(|z| (z.monitor, z.key));
        if id != self.candidate {
            self.candidate = id;
            self.since_ms = now_ms;
        }
        zone.filter(|z| {
            !z.shared_edge || now_ms.saturating_sub(self.since_ms) >= SHARED_EDGE_DWELL_MS
        })
    }
}

/// True when the loop ended where it began, which is how Escape shows: the
/// window is back at `start`, so nothing must be placed.
pub fn cancelled(start: Rect, end: Rect) -> bool {
    start == end
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::placement::fixtures::{portrait, primary, DOCK};

    const F: Rect = Rect {
        x: 100,
        y: 100,
        w: 800,
        h: 600,
    };
    const F_MOVED: Rect = Rect {
        x: 500,
        y: 300,
        w: 800,
        h: 600,
    };

    fn ms() -> Vec<MonitorInfo> {
        vec![primary(), portrait()]
    }

    fn key(t: &mut DragTracker, c: (i32, i32), now: u64) -> Option<PlaceKey> {
        t.update(c, F_MOVED, &ms(), Some(DOCK), now).map(|z| z.key)
    }

    #[test]
    fn left_edge_middle_is_the_left_half_after_the_dwell_on_a_shared_edge() {
        let mut t = DragTracker::new(F);
        assert_eq!(key(&mut t, (3, 1000), 0), None);
        assert_eq!(key(&mut t, (4, 1000), 399), None);
        assert_eq!(key(&mut t, (4, 1000), 400), Some(PlaceKey::LeftHalf));
    }

    #[test]
    fn outer_edges_act_at_once() {
        let mut t = DragTracker::new(F);
        assert_eq!(key(&mut t, (3836, 1000), 0), Some(PlaceKey::RightHalf));
        assert_eq!(key(&mut t, (2000, 2), 10), Some(PlaceKey::Fill));
        assert_eq!(key(&mut t, (3836, 100), 20), Some(PlaceKey::TopRight));
        assert_eq!(key(&mut t, (3836, 1900), 30), Some(PlaceKey::BottomRight));
        assert_eq!(key(&mut t, (2000, 2158), 40), None);
    }

    #[test]
    fn leaving_a_shared_zone_restarts_its_dwell() {
        let mut t = DragTracker::new(F);
        assert_eq!(key(&mut t, (3, 1000), 0), None);
        assert_eq!(key(&mut t, (1000, 1000), 300), None);
        assert_eq!(key(&mut t, (3, 1000), 350), None);
        assert_eq!(key(&mut t, (3, 1000), 600), None);
        assert_eq!(key(&mut t, (3, 1000), 750), Some(PlaceKey::LeftHalf));
    }

    #[test]
    fn a_size_change_makes_it_a_resize_for_good() {
        let mut t = DragTracker::new(F);
        let bigger = Rect { w: F.w + 10, ..F };
        assert_eq!(t.update((3836, 1000), bigger, &ms(), Some(DOCK), 0), None);
        assert!(t.resized());
        assert_eq!(t.update((3836, 1000), F, &ms(), Some(DOCK), 10), None);
    }

    #[test]
    fn a_clock_that_goes_back_does_not_panic_and_waits() {
        let mut t = DragTracker::new(F);
        assert_eq!(key(&mut t, (3, 1000), 500), None);
        assert_eq!(key(&mut t, (3, 1000), 100), None);
    }

    #[test]
    fn edge_width_follows_the_scale() {
        assert_eq!((edge_px(1.0), edge_px(1.25), edge_px(1.5)), (8, 10, 12));
    }

    #[test]
    fn portrait_left_edge_is_outer() {
        let z = zone_at((-2158, 1500), &ms(), Some(DOCK)).unwrap();
        assert_eq!(
            (z.monitor, z.key, z.shared_edge),
            (1, PlaceKey::LeftHalf, false)
        );
    }

    #[test]
    fn cancelled_is_an_unchanged_frame() {
        assert!(cancelled(F, F));
        assert!(!cancelled(F, F_MOVED));
    }

    #[test]
    fn quarters_are_taken_on_the_free_zone_not_the_screen() {
        let m = ms();
        let free = free_zone(&m[0], Some(DOCK));
        let q = free.h / 4;
        let at = |y| zone_at((3836, y), &m, Some(DOCK)).map(|z| z.key);
        assert_eq!(at(free.y + q - 1), Some(PlaceKey::TopRight));
        assert_eq!(at(free.y + q), Some(PlaceKey::RightHalf));
        assert_eq!(at(free.y + free.h - q - 1), Some(PlaceKey::RightHalf));
        assert_eq!(at(free.y + free.h - q), Some(PlaceKey::BottomRight));
    }

    #[test]
    fn shared_edges_are_those_another_screen_touches_at_the_pointer() {
        let m = ms();
        assert!(zone_at((3, 1000), &m, None).unwrap().shared_edge);
        assert!(zone_at((-3, 1000), &m, None).unwrap().shared_edge);
        assert!(!zone_at((3836, 1000), &m, None).unwrap().shared_edge);
    }

    #[test]
    fn a_pointer_outside_every_screen_has_no_zone() {
        assert_eq!(zone_at((10_000, 10), &ms(), None), None);
    }
}
