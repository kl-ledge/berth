//! The state of one drag by the title bar: it tells a drag from a resize,
//! waits on edges shared with another screen and spots a cancelled drag.
//!
//! Ctrl held turns the edges off and the drop zones on (`update_zones`); its
//! release gives the edges back, with the dwell starting from zero.
//!
//! Pure: the caller feeds cursor positions, frames, a clock and the state of
//! Ctrl. Which place an edge gives is `edges`' job, which place a pointer gives
//! under Ctrl is `drop`'s; this module never reads the mouse or the keyboard,
//! and never moves a window.

use super::drop::drop_zone_at;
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
    /// Whether the window was maximized when the loop began.
    maximized: bool,
    resized: bool,
    candidate: Option<(usize, PlaceKey)>,
    since_ms: u64,
}

impl DragTracker {
    /// Starts tracking a loop whose window begins at `start_frame`.
    pub fn new(start_frame: Rect) -> DragTracker {
        DragTracker {
            start: start_frame,
            maximized: false,
            resized: false,
            candidate: None,
            since_ms: 0,
        }
    }

    /// Starts tracking a loop whose window begins maximized, at `start_frame`.
    ///
    /// Such a loop is always a move: a maximized window has no border to size it by, and
    /// Windows restores it, so changes its size, once its title bar is dragged. Until
    /// then no zone acts.
    pub fn from_maximized(start_frame: Rect) -> DragTracker {
        DragTracker {
            maximized: true,
            ..DragTracker::new(start_frame)
        }
    }

    /// True once any frame seen had a different size from the start, for good; never for
    /// a loop begun maximized ([`DragTracker::from_maximized`]).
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
        docks: &[Rect],
        now_ms: u64,
    ) -> Option<DragZone> {
        if self.note_size(frame, monitors) || self.still_maximized(frame) {
            return None;
        }
        let zone = zone_at(cursor, monitors, docks);
        let id = zone.map(|z| (z.monitor, z.key));
        if id != self.candidate {
            self.candidate = id;
            self.since_ms = now_ms;
        }
        zone.filter(|z| {
            !z.shared_edge || now_ms.saturating_sub(self.since_ms) >= SHARED_EDGE_DWELL_MS
        })
    }

    /// The drop zone under the pointer while Ctrl is held, or `None`.
    ///
    /// Always `None` once the loop is a resize, as in [`DragTracker::update`].
    /// Otherwise it acts at once, on a shared edge too, and forgets the edge
    /// waiting: the next [`DragTracker::update`], once Ctrl is up, starts the dwell
    /// from zero. `gap` is the margin setting, in logical pixels.
    pub fn update_zones(
        &mut self,
        cursor: (i32, i32),
        frame: Rect,
        monitors: &[MonitorInfo],
        docks: &[Rect],
        gap: u16,
    ) -> Option<DragZone> {
        if self.note_size(frame, monitors) || self.still_maximized(frame) {
            return None;
        }
        self.candidate = None;
        drop_zone_at(cursor, monitors, docks, gap)
    }

    /// Marks the loop a resize for good when `frame` differs in size from the
    /// start, and says whether it is one. A size that is the start's scaled from
    /// one screen's scale to another's is a move across screens, not a resize:
    /// Windows rescales a window that changes screen (`WM_DPICHANGED`).
    fn note_size(&mut self, frame: Rect, monitors: &[MonitorInfo]) -> bool {
        let same = frame.w == self.start.w && frame.h == self.start.h;
        if !self.maximized && !same && !rescaled(self.start, frame, monitors) {
            self.resized = true;
        }
        self.resized
    }

    /// Whether the window began maximized and has not left that frame yet.
    fn still_maximized(&self, frame: Rect) -> bool {
        self.maximized && frame == self.start
    }
}

/// How far a rescaled side may be from the exact scaled length, in physical
/// pixels: the visible frame leaves out borders that Windows rounds on their own.
const RESCALE_SLACK: f64 = 3.0;

/// True when `frame`'s size is `start`'s scaled by the ratio of two of the
/// screens' scales, on both sides at once.
fn rescaled(start: Rect, frame: Rect, monitors: &[MonitorInfo]) -> bool {
    let near = |from: i32, to: i32, ratio: f64| {
        (f64::from(from) * ratio - f64::from(to)).abs() <= RESCALE_SLACK
    };
    monitors.iter().any(|a| {
        monitors.iter().any(|b| {
            let ratio = b.dpi_scale / a.dpi_scale;
            a.dpi_scale > 0.0
                && (ratio - 1.0).abs() > f64::EPSILON
                && near(start.w, frame.w, ratio)
                && near(start.h, frame.h, ratio)
        })
    })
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
        t.update(c, F_MOVED, &ms(), &[DOCK], now).map(|z| z.key)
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
        assert_eq!(t.update((3836, 1000), bigger, &ms(), &[DOCK], 0), None);
        assert!(t.resized());
        assert_eq!(t.update((3836, 1000), F, &ms(), &[DOCK], 10), None);
    }

    /// #27: a window dragged from the 125 % screen to the 150 % one is rescaled
    /// by Windows (1484 x 1117 to 1782 x 1341 at the bench); still a move.
    #[test]
    fn a_window_rescaled_by_a_screen_change_is_still_a_move() {
        let start = Rect {
            x: 600,
            y: 988,
            w: 1484,
            h: 1117,
        };
        let mut t = DragTracker::new(start);
        let rescaled = Rect {
            x: -1361,
            y: 786,
            w: 1782,
            h: 1341,
        };
        let z = t
            .update_zones((-1000, 800), rescaled, &ms(), &[DOCK], 10)
            .unwrap();
        assert_eq!((z.monitor, z.key), (1, PlaceKey::FirstThird));
        assert!(!t.resized());
        assert!(t.update((2000, 1000), start, &ms(), &[DOCK], 20).is_none());
        assert!(!t.resized());
    }

    #[test]
    fn a_proportional_size_off_every_scale_ratio_is_a_resize() {
        let mut t = DragTracker::new(F);
        let grown = Rect {
            w: F.w * 11 / 10,
            h: F.h * 11 / 10,
            ..F
        };
        assert_eq!(t.update((2000, 1000), grown, &ms(), &[DOCK], 0), None);
        assert!(t.resized());
    }

    /// Windows restores a maximized window once its title bar is dragged, inside the same
    /// loop: its size changes, and it is still a move.
    #[test]
    fn a_maximized_window_restored_by_its_drag_is_a_move() {
        let maximized = primary().work;
        let mut t = DragTracker::from_maximized(maximized);
        let edge = (3836, 1000);
        let zone = t.update(edge, F_MOVED, &ms(), &[DOCK], 10).map(|z| z.key);
        assert_eq!(zone, Some(PlaceKey::RightHalf));
        let drop = t.update_zones((1000, 1000), F_MOVED, &ms(), &[DOCK], 10);
        assert_eq!(drop.map(|z| z.key), Some(PlaceKey::LeftHalf));
        assert!(!t.resized());
    }

    #[test]
    fn a_maximized_window_not_restored_yet_has_no_zone() {
        let maximized = primary().work;
        let mut t = DragTracker::from_maximized(maximized);
        let edge = (3836, 1000);
        assert_eq!(t.update(edge, maximized, &ms(), &[DOCK], 0), None);
        let drop = t.update_zones((1000, 1000), maximized, &ms(), &[DOCK], 10);
        assert_eq!(drop, None);
        let zone = t.update(edge, F_MOVED, &ms(), &[DOCK], 20).map(|z| z.key);
        assert_eq!(zone, Some(PlaceKey::RightHalf));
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
    fn ctrl_zones_act_at_once_on_a_shared_edge() {
        let mut t = DragTracker::new(F);
        let z = t
            .update_zones((-3, 1900), F_MOVED, &ms(), &[DOCK], 10)
            .unwrap();
        assert_eq!(
            (z.monitor, z.key, z.shared_edge),
            (1, PlaceKey::TopHalf, false)
        );
    }

    #[test]
    fn releasing_ctrl_restarts_the_dwell() {
        let mut t = DragTracker::new(F);
        assert_eq!(key(&mut t, (-3, 1900), 0), None); // edge, waiting
        let ctrl = t.update_zones((-3, 1900), F_MOVED, &ms(), &[DOCK], 10);
        assert!(ctrl.is_some()); // Ctrl down
        assert_eq!(key(&mut t, (-3, 1900), 450), None); // Ctrl up: the wait starts again
        assert_eq!(key(&mut t, (-3, 1900), 850), Some(PlaceKey::MiddleThird));
    }

    #[test]
    fn a_resize_offers_no_drop_zone() {
        let mut t = DragTracker::new(F);
        let wider = Rect { w: 900, ..F };
        let zones =
            |t: &mut DragTracker, frame| t.update_zones((1000, 1000), frame, &ms(), &[DOCK], 10);
        assert_eq!(zones(&mut t, wider), None);
        assert_eq!(zones(&mut t, F_MOVED), None); // for good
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
