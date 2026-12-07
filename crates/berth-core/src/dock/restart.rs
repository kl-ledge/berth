//! When tiles may move after the dock's strip was lost.
//!
//! Explorer forgets every app bar when it restarts, so the work area covers the
//! strip until it is reserved again. Tiles placed from that reading stay in the
//! strip: the work-area change the reservation causes may not arrive as another
//! display event. This module decides which readings are safe to place from. It
//! does not reserve the strip or move a window.

use crate::layout::Rect;

/// Whether `work` already ends at or above the dock strip `reserve`.
///
/// The strip sits on the bottom of the monitor's bounds. A work area that still
/// reaches into it is the one reported before the reservation comes back.
pub fn work_area_clears_strip(work: Rect, reserve: Rect) -> bool {
    work.y.saturating_add(work.h) <= reserve.y
}

/// Which monitor readings may move the tiles after the strip was lost.
#[derive(Debug, Default)]
pub struct StripCatchUp {
    waiting: bool,
}

/// What to do with one monitor reading.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reading {
    /// Move the tiles from this reading.
    Place,
    /// Keep the tiles where they are: the strip is not back yet.
    Hold,
}

impl StripCatchUp {
    /// The strip was just lost. Readings that still cover it must not move the tiles.
    pub fn lost(&mut self) {
        self.waiting = true;
    }

    /// Decides this reading. While waiting, a reading that does not clear the strip
    /// holds the tiles; the first one that does, and every reading afterwards, places them.
    pub fn reading(&mut self, clears: bool) -> Reading {
        if self.waiting && !clears {
            return Reading::Hold;
        }
        self.waiting = false;
        Reading::Place
    }

    /// The one late reading taken after the reservation. Once a reading has already
    /// placed the tiles, this one must not move them again: it can still be the work
    /// area from before the strip came back. While still waiting, a clear reading
    /// places the tiles and any other reading gives up, so a restart that never brings
    /// the strip back does not freeze later display changes.
    pub fn retry(&mut self, clears: bool) -> Reading {
        if !self.waiting {
            return Reading::Hold;
        }
        self.waiting = false;
        if clears {
            Reading::Place
        } else {
            Reading::Hold
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bench's primary screen at 125 %: the dock strip starts at y = 2075.
    fn reserve() -> Rect {
        Rect {
            x: 0,
            y: 2075,
            w: 3840,
            h: 85,
        }
    }

    fn work(y: i32, h: i32) -> Rect {
        Rect {
            x: 0,
            y,
            w: 3840,
            h,
        }
    }

    #[test]
    fn the_strip_is_clear_only_once_the_work_area_ends_at_it() {
        // With the dock: work [0, 40, 3840×2035] ends at 2075.
        assert!(work_area_clears_strip(work(40, 2035), reserve()));
        // Without it: the work area runs to the screen bottom, 2160.
        assert!(!work_area_clears_strip(work(40, 2120), reserve()));
        assert!(!work_area_clears_strip(work(0, 2160), reserve()));
    }

    #[test]
    fn tiles_stay_until_the_strip_is_back_then_follow_every_reading() {
        let mut catch_up = StripCatchUp::default();
        // A display change before any restart places the tiles, strip or not.
        assert_eq!(catch_up.reading(false), Reading::Place);

        catch_up.lost();
        // The reading taken while Explorer has forgotten the dock must not move them.
        assert_eq!(catch_up.reading(false), Reading::Hold);
        assert_eq!(catch_up.reading(false), Reading::Hold);
        // The work area ends at the strip: place, and keep placing afterwards.
        assert_eq!(catch_up.reading(true), Reading::Place);
        assert_eq!(catch_up.reading(false), Reading::Place);
    }

    #[test]
    fn a_late_retry_places_only_while_still_waiting_and_only_when_the_strip_is_back() {
        let mut caught_up = StripCatchUp::default();
        caught_up.lost();
        assert_eq!(caught_up.reading(true), Reading::Place);
        // The strip is already back: a late fat reading must not move the tiles.
        assert_eq!(caught_up.retry(false), Reading::Hold);

        let mut still = StripCatchUp::default();
        still.lost();
        assert_eq!(still.retry(true), Reading::Place);

        let mut never = StripCatchUp::default();
        never.lost();
        assert_eq!(never.retry(false), Reading::Hold);
        // Giving up lets the next real display change through.
        assert_eq!(never.reading(false), Reading::Place);
    }
}
