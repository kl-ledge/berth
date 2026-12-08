//! When tiles may move while Berth's strips are being reserved.
//!
//! Berth reserves a strip at the top of every monitor (its bar); the dock reserves none,
//! the tile grids stop above it instead. Berth reads the monitors it starts from before
//! reserving the strips, and a restarted Explorer forgets every reservation, so for a
//! while the work area covers them. The tile grid hangs from the top of the work area:
//! tiles placed from such a reading sit as high as the missing bar strip (bench, widgets
//! at 125 %: y = 1555 instead of 1595), and stay there, since the reservation is not
//! followed by a display event that Berth can rely on. This module decides which readings
//! are safe to place from. It does not reserve a strip or move a window.

use crate::bar::bar_rect;
use crate::layout::MonitorInfo;

/// Whether every work area in `monitors` already leaves out the strips Berth reserves:
/// the bar strip at the top of each monitor (`bar_pct`). The strips come from the
/// monitors' bounds, like the reservations themselves.
///
/// The dock reserves nothing: the tile grids stop above its strip by themselves (see
/// [`crate::placement::free_zone`]), so a work area reaching the bottom of the screen is clear.
pub fn strips_clear(monitors: &[MonitorInfo], bar_pct: u16) -> bool {
    monitors.iter().all(|m| {
        let bar = bar_rect(m, bar_pct);
        m.work.y >= bar.y.saturating_add(bar.h)
    })
}

/// Which monitor readings may move the tiles while the strips are being reserved.
///
/// A new value waits, as Berth starts by reserving its strips.
#[derive(Debug)]
pub struct StripCatchUp {
    waiting: bool,
    /// Whether the tiles stand on a reading that clears the strips. At the start they
    /// stand on the one taken before any reservation.
    on_clear: bool,
}

impl Default for StripCatchUp {
    fn default() -> Self {
        StripCatchUp {
            waiting: true,
            on_clear: false,
        }
    }
}

/// What to do with one monitor reading.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reading {
    /// Move the tiles from this reading.
    Place,
    /// Keep the tiles where they are: the strips are not all reserved yet.
    Hold,
}

impl StripCatchUp {
    /// The strips are being reserved again (Explorer restarted and forgot them). Readings
    /// that still cover one must not move the tiles.
    pub fn reserving(&mut self) {
        self.waiting = true;
    }

    /// Decides this reading. While waiting, a reading that does not clear the strips
    /// holds the tiles; the first one that does, and every reading afterwards, places them.
    pub fn reading(&mut self, clears: bool) -> Reading {
        if self.waiting && !clears {
            return Reading::Hold;
        }
        self.waiting = false;
        self.on_clear = clears;
        Reading::Place
    }

    /// The one late reading taken after the reservations. Once a reading has already
    /// placed the tiles, this one must not move them again: it can still be the work
    /// area from before the strips came back. While still waiting, a clear reading places
    /// the tiles, and any other reading gives up, so strips that never come back do not
    /// freeze later display changes. On giving up, the reading is placed only when the
    /// tiles do not stand on a clear one (at the start, when they stand on the reading
    /// taken before any reservation): it cannot be worse.
    pub fn retry(&mut self, clears: bool) -> Reading {
        if !self.waiting {
            return Reading::Hold;
        }
        self.waiting = false;
        if clears || !self.on_clear {
            self.on_clear = clears;
            Reading::Place
        } else {
            Reading::Hold
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dock::dock_reserve;
    use crate::layout::{grid_of, Cell, MonitorId, Rect, Size};

    fn r(x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect { x, y, w, h }
    }

    /// The bench's screens: the primary at 125 % and the portrait at 150 %, with the
    /// primary's work area `work`.
    fn bench(work: Rect) -> Vec<MonitorInfo> {
        vec![
            MonitorInfo {
                id: MonitorId("primary".into()),
                bounds: r(0, 0, 3840, 2160),
                work,
                dpi_scale: 1.25,
                primary: true,
            },
            MonitorInfo {
                id: MonitorId("portrait".into()),
                bounds: r(-2160, 0, 2160, 3840),
                work: r(-2160, 48, 2160, 3792),
                dpi_scale: 1.5,
                primary: false,
            },
        ]
    }

    #[test]
    fn the_bench_tiles_sit_at_1555_without_the_bar_strip_and_1595_with_it() {
        // The owner's tiles: row 6 at widgets 125 %. The grid hangs from the work area's
        // top, so the dock strip at the bottom never moves them; the bar strip does.
        let y = |work: Rect| {
            let monitor = &bench(work)[0];
            grid_of(monitor, 125, Some(dock_reserve(monitor, 100)))
                .tile_rect(Cell { col: 5, row: 6 }, Size::Small)
                .y
        };
        assert_eq!(y(r(0, 40, 3840, 2035)), 1595);
        assert_eq!(y(r(0, 40, 3840, 2120)), 1595);
        assert_eq!(y(r(0, 0, 3840, 2075)), 1555);
        assert_eq!(y(r(0, 0, 3840, 2160)), 1555);
    }

    #[test]
    fn the_strips_are_clear_only_once_every_work_area_leaves_the_bars_out() {
        // The bar strip out on both screens, with or without a strip at the bottom.
        assert!(strips_clear(&bench(r(0, 40, 3840, 2035)), 100));
        // The bar strip still in: tiles placed from it sit 40 px too high (1555).
        assert!(!strips_clear(&bench(r(0, 0, 3840, 2075)), 100));
        assert!(!strips_clear(&bench(r(0, 0, 3840, 2160)), 100));
        // The portrait's bar strip still in.
        let mut portrait_bare = bench(r(0, 40, 3840, 2035));
        portrait_bare[1].work = r(-2160, 0, 2160, 3840);
        assert!(!strips_clear(&portrait_bare, 100));
    }

    #[test]
    fn strips_clear_only_checks_the_bars() {
        // The dock reserves nothing: a work area reaching the bottom is clear.
        assert!(strips_clear(&bench(r(0, 40, 3840, 2120)), 100));
    }

    #[test]
    fn a_start_holds_the_tiles_until_the_strips_are_reserved() {
        // Berth reserves its strips after reading the monitors it starts from.
        let mut start = StripCatchUp::default();
        assert_eq!(start.reading(false), Reading::Hold);
        assert_eq!(start.reading(true), Reading::Place);
        assert_eq!(start.reading(false), Reading::Place);
    }

    #[test]
    fn tiles_stay_until_the_strips_are_back_then_follow_every_reading() {
        let mut catch_up = StripCatchUp::default();
        assert_eq!(catch_up.reading(true), Reading::Place);
        // A display change afterwards places the tiles, strips or not.
        assert_eq!(catch_up.reading(false), Reading::Place);

        catch_up.reserving();
        // The reading taken while Explorer has forgotten the strips must not move them.
        assert_eq!(catch_up.reading(false), Reading::Hold);
        assert_eq!(catch_up.reading(false), Reading::Hold);
        // The work area leaves the strips out: place, and keep placing afterwards.
        assert_eq!(catch_up.reading(true), Reading::Place);
        assert_eq!(catch_up.reading(false), Reading::Place);
    }

    #[test]
    fn a_late_retry_places_only_while_still_waiting_and_only_when_the_strips_are_back() {
        let mut caught_up = StripCatchUp::default();
        caught_up.reserving();
        assert_eq!(caught_up.reading(true), Reading::Place);
        // The strips are already back: a late fat reading must not move the tiles.
        assert_eq!(caught_up.retry(false), Reading::Hold);

        let mut still = StripCatchUp::default();
        still.reserving();
        assert_eq!(still.retry(true), Reading::Place);

        let mut never = StripCatchUp::default();
        assert_eq!(never.reading(true), Reading::Place);
        never.reserving();
        // The core still holds the clear reading from before the restart: keep it.
        assert_eq!(never.retry(false), Reading::Hold);
        // Giving up lets the next real display change through.
        assert_eq!(never.reading(false), Reading::Place);
    }

    #[test]
    fn a_start_that_gives_up_places_the_latest_reading() {
        // At the start the core holds the reading taken before any reservation: a late
        // reading that still covers a strip cannot be worse, so it is placed.
        let mut start = StripCatchUp::default();
        assert_eq!(start.reading(false), Reading::Hold);
        assert_eq!(start.retry(false), Reading::Place);
        // A restart after a start that never saw the strips: the same holds.
        start.reserving();
        assert_eq!(start.retry(false), Reading::Place);
    }
}
