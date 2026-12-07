//! The state of one drag by the title bar: it tells a drag from a resize,
//! waits on edges shared with another screen and spots a cancelled drag.
//!
//! Pure: the caller feeds cursor positions, frames and a clock. Which place an
//! edge gives is `edges`' job; this module never reads the mouse or moves a
//! window.

use super::edges::{zone_at, DragZone};
use super::zone::PlaceKey;
use crate::layout::{MonitorInfo, Rect};

/// How long the pointer must rest in a zone on an edge shared with another
/// screen before it acts, so crossing to the neighbour does not trigger it.
pub const SHARED_EDGE_DWELL_MS: u64 = 400;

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
    fn cancelled_is_an_unchanged_frame() {
        assert!(cancelled(F, F));
        assert!(!cancelled(F, F_MOVED));
    }

    #[test]
    fn portrait_shared_edge_waits_again_for_a_new_third() {
        let mut t = DragTracker::new(F);
        assert_eq!(key(&mut t, (-3, 1900), 0), None);
        assert_eq!(key(&mut t, (-3, 1900), 400), Some(PlaceKey::MiddleThird));
        assert_eq!(key(&mut t, (-3, 1000), 450), None);
        assert_eq!(key(&mut t, (-3, 1000), 850), Some(PlaceKey::FirstThird));
    }
}
