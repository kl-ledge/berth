//! When the size pill and the resize handle beside it show and hide, as a pure state machine over the pointer reports
//! and a clock in milliseconds (spec lot C § 1): it shows [`SHOW_DELAY_MS`] after the
//! pointer enters a tile, and hides [`LEAVE_GRACE_MS`] after the pointer has left both
//! that tile, the pill and the handle. A locked layout or an open tile menu never shows it; a
//! dismissal needs a new entry.

use berth_core::layout::InstanceId;

/// How long the pointer rests on a tile before its pill shows.
pub const SHOW_DELAY_MS: u64 = 300;

/// How long the pill stays once the pointer has left its tile and itself.
pub const LEAVE_GRACE_MS: u64 = 250;

/// What the pointer did, and the pill shown.
#[derive(Debug, Default)]
pub struct Hover {
    /// The tile under the pointer.
    over: Option<InstanceId>,
    /// When the pointer entered `over`, while that entry may still show a pill.
    entered: Option<u64>,
    /// The pointer is on the pill.
    on_pill: bool,
    /// The pointer is on the resize handle.
    on_grip: bool,
    /// The tile whose pill is shown.
    shown: Option<InstanceId>,
    /// When the shown pill lost both its tile and the pointer on itself.
    left: Option<u64>,
}

/// What [`Hover::tick`] asks of the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    /// Show the pill of this tile.
    Show(InstanceId),
    /// Hide the pill.
    Hide,
    /// Leave the window as it is.
    Nothing,
}

impl Hover {
    /// The pointer entered (`over`) or left tile `id` at `now_ms`. A leave for a tile the
    /// pointer is not over is ignored: the reports of two tiles may cross.
    pub fn tile(&mut self, id: InstanceId, over: bool, now_ms: u64) {
        if over {
            self.over = Some(id);
            self.entered = Some(now_ms);
        } else if self.over == Some(id) {
            self.over = None;
            self.entered = None;
        }
        self.settle(now_ms);
    }

    /// The pointer entered (`over`) or left the pill at `now_ms`.
    pub fn pill(&mut self, over: bool, now_ms: u64) {
        self.on_pill = over;
        self.settle(now_ms);
    }

    /// The pointer entered (`over`) or left the resize handle at `now_ms`. Apart from the
    /// pill's: going from one to the other, the leave may come after the entry.
    pub fn grip(&mut self, over: bool, now_ms: u64) {
        self.on_grip = over;
        self.settle(now_ms);
    }

    /// Forgets the hover: the pill is hidden, and only a new entry on a tile shows it
    /// again. True when the pill was shown.
    pub fn dismiss(&mut self) -> bool {
        let was = self.shown.is_some();
        self.entered = None;
        self.on_pill = false;
        self.on_grip = false;
        self.shown = None;
        self.left = None;
        was
    }

    /// Forgets tile `id`, which is gone: its pending entry, and its pill (see
    /// [`Hover::dismiss`]). True when its pill was shown.
    pub fn forget(&mut self, id: InstanceId) -> bool {
        if self.over == Some(id) {
            self.over = None;
            self.entered = None;
        }
        if self.shown == Some(id) {
            self.dismiss()
        } else {
            false
        }
    }

    /// When [`Hover::tick`] has something to do next, if anything.
    pub fn deadline(&self) -> Option<u64> {
        match (self.shown, self.left, self.entered) {
            (Some(_), Some(left), _) => Some(left + LEAVE_GRACE_MS),
            (None, _, Some(entered)) => Some(entered + SHOW_DELAY_MS),
            _ => None,
        }
    }

    /// Acts on the deadline passed by `now_ms`: hides a pill left long enough, else shows
    /// the pill of a tile rested on long enough, unless the tiles are `held` (a locked
    /// layout, an open tile menu): that entry is then spent.
    pub fn tick(&mut self, now_ms: u64, held: bool) -> Act {
        if let (Some(_), Some(left)) = (self.shown, self.left) {
            if now_ms >= left + LEAVE_GRACE_MS {
                self.shown = None;
                self.left = None;
                return Act::Hide;
            }
            return Act::Nothing;
        }
        match (self.shown, self.over, self.entered) {
            (None, Some(id), Some(entered)) if now_ms >= entered + SHOW_DELAY_MS => {
                self.entered = None;
                if held {
                    return Act::Nothing;
                }
                self.shown = Some(id);
                // The pointer is on the tile. The handle's window, once a gesture's label,
                // may never have said that it left.
                self.on_grip = false;
                Act::Show(id)
            }
            _ => Act::Nothing,
        }
    }

    /// The tile whose pill is shown.
    pub fn shown(&self) -> Option<InstanceId> {
        self.shown
    }

    /// Starts or stops the grace of a shown pill: it runs while neither its tile, the
    /// pill nor the handle has the pointer.
    fn settle(&mut self, now_ms: u64) {
        let held = self.on_pill || self.on_grip || (self.over.is_some() && self.over == self.shown);
        if self.shown.is_none() || held {
            self.left = None;
        } else if self.left.is_none() {
            self.left = Some(now_ms);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE: InstanceId = InstanceId(1);
    const TWO: InstanceId = InstanceId(2);

    /// A hover whose pill is shown on tile 1.
    fn shown_on_one() -> Hover {
        let mut h = Hover::default();
        h.tile(ONE, true, 0);
        assert_eq!(h.tick(SHOW_DELAY_MS, false), Act::Show(ONE));
        h
    }

    #[test]
    fn the_pill_shows_300_ms_after_the_pointer_enters_a_tile() {
        let mut h = Hover::default();
        h.tile(ONE, true, 1000);
        assert_eq!(h.deadline(), Some(1300));
        assert_eq!(h.tick(1299, false), Act::Nothing);
        assert_eq!(h.tick(1300, false), Act::Show(ONE));
        assert_eq!(h.shown(), Some(ONE));
    }

    #[test]
    fn leaving_before_300_ms_shows_nothing() {
        let mut h = Hover::default();
        h.tile(ONE, true, 0);
        h.tile(ONE, false, 200);
        assert_eq!(h.deadline(), None);
        assert_eq!(h.tick(300, false), Act::Nothing);
    }

    #[test]
    fn the_pill_hides_250_ms_after_leaving_tile_and_pill() {
        let mut h = shown_on_one();
        h.tile(ONE, false, 2000);
        assert_eq!(h.deadline(), Some(2250));
        assert_eq!(h.tick(2249, false), Act::Nothing);
        assert_eq!(h.tick(2250, false), Act::Hide);
    }

    #[test]
    fn moving_from_the_tile_onto_the_pill_keeps_it() {
        let mut h = shown_on_one();
        h.tile(ONE, false, 2000);
        h.pill(true, 2100);
        assert_eq!(h.tick(2250, false), Act::Nothing);
        h.pill(false, 2400);
        assert_eq!(h.tick(2650, false), Act::Hide);
    }

    #[test]
    fn the_handle_keeps_the_pill_whatever_the_order_of_the_reports() {
        let mut h = shown_on_one();
        h.tile(ONE, false, 2000);
        h.pill(true, 2010);
        h.grip(true, 2020);
        h.pill(false, 2030);
        assert_eq!(h.deadline(), None);
        h.grip(false, 3000);
        assert_eq!(h.tick(3250, false), Act::Hide);
        // A dismissal forgets the pointer on the handle.
        let mut h = shown_on_one();
        h.grip(true, 0);
        h.dismiss();
        h.tile(ONE, true, 1000);
        assert_eq!(h.tick(1300, false), Act::Show(ONE));
        h.tile(ONE, false, 2000);
        assert_eq!(h.tick(2250, false), Act::Hide);
    }

    #[test]
    fn an_opening_forgets_a_pointer_the_handle_never_said_had_left() {
        let mut h = Hover::default();
        h.grip(true, 0);
        h.tile(ONE, true, 1000);
        assert_eq!(h.tick(1300, false), Act::Show(ONE));
        h.tile(ONE, false, 2000);
        assert_eq!(h.tick(2250, false), Act::Hide);
    }

    #[test]
    fn moving_to_another_tile_hides_then_shows_there() {
        let mut h = shown_on_one();
        h.tile(ONE, false, 0);
        h.tile(TWO, true, 50);
        assert_eq!(h.tick(250, false), Act::Hide);
        assert_eq!(h.tick(350, false), Act::Show(TWO));
    }

    #[test]
    fn a_locked_layout_never_shows_the_pill() {
        let mut h = Hover::default();
        h.tile(ONE, true, 0);
        assert_eq!(h.tick(300, true), Act::Nothing);
        assert_eq!(h.shown(), None);
    }

    #[test]
    fn dismiss_hides_and_needs_a_new_entry() {
        let mut h = shown_on_one();
        assert!(h.dismiss());
        assert_eq!(h.tick(10_000, false), Act::Nothing);
        h.tile(ONE, true, 20_000);
        assert_eq!(h.tick(20_300, false), Act::Show(ONE));
    }

    #[test]
    fn a_late_leave_from_another_tile_is_ignored() {
        let mut h = Hover::default();
        h.tile(TWO, true, 0);
        h.tile(ONE, false, 10);
        assert_eq!(h.tick(300, false), Act::Show(TWO));
    }

    #[test]
    fn a_spent_entry_leaves_no_deadline_behind() {
        let mut h = Hover::default();
        h.tile(ONE, true, 0);
        h.tick(300, true);
        assert_eq!(h.deadline(), None);
        let mut h = shown_on_one();
        assert_eq!(h.deadline(), None);
        h.dismiss();
        assert_eq!(h.deadline(), None);
    }

    #[test]
    fn a_gone_tile_takes_its_pill_and_its_entry_away() {
        let mut h = shown_on_one();
        assert!(h.forget(ONE));
        assert_eq!(h.shown(), None);
        let mut h = Hover::default();
        h.tile(TWO, true, 0);
        assert!(!h.forget(TWO));
        assert_eq!(h.deadline(), None);
        let mut h = shown_on_one();
        assert!(!h.forget(TWO));
        assert_eq!(h.shown(), Some(ONE));
    }
}
