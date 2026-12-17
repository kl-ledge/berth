//! When and where the bubble under the bar's status pictograms opens.
//!
//! Pure: callers feed it the pictogram under the pointer and the time (milliseconds from one
//! monotonic clock) and act on the step it returns. It draws nothing and reads no pointer.

use serde::{Deserialize, Serialize};

use crate::dock::{PREVIEW_LEAVE_MS, PREVIEW_OPEN_MS};
use crate::layout::Rect;

/// Distance between the bar's strip and the bubble, in logical pixels.
pub const TIP_GAP: f64 = 6.0;
/// Least distance between the bubble and the edge of the screen, in logical pixels.
pub const TIP_EDGE: f64 = 8.0;

/// A status pictogram of the bar.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum StatusItem {
    /// The sound.
    Volume,
    /// The network.
    Network,
    /// The battery.
    Battery,
}

/// What the caller does next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipStep {
    /// Nothing changes.
    Keep,
    /// Show the bubble of this item (or move it there if one is open).
    Open(StatusItem),
    /// Hide the bubble.
    Close,
}

/// Decides when the bubble opens, moves and closes.
#[derive(Debug, Default)]
pub struct StatusTipTracker {
    /// Item whose bubble is shown.
    open: Option<StatusItem>,
    /// An item waiting for its bubble, with the time it opens.
    pending: Option<(StatusItem, u64)>,
    /// When the open bubble closes if nothing changes.
    close_at: Option<u64>,
    /// The bubble was dismissed: no entry counts until the pointer has left the pictograms.
    ended: bool,
    /// A bar panel is open: the pictograms are followed, but nothing opens.
    blocked: bool,
    /// The pictogram under the pointer, followed even while blocked, so that the bubble
    /// can come back when the panel closes over it.
    under: Option<StatusItem>,
}

impl StatusTipTracker {
    /// The pictogram under the pointer; `None` between pictograms or off the bar.
    ///
    /// The bubble opens after [`PREVIEW_OPEN_MS`] of rest; an open one moves to another
    /// pictogram at once and closes [`PREVIEW_LEAVE_MS`] after the pointer left them all.
    ///
    /// While blocked ([`block`](Self::block)) it only follows the pointer: leaving the
    /// pictograms still ends a press.
    pub fn hover(&mut self, now: u64, item: Option<StatusItem>) -> TipStep {
        self.under = item;
        if self.blocked {
            if item.is_none() {
                self.ended = false;
            }
            return TipStep::Keep;
        }
        let Some(item) = item else {
            self.ended = false;
            self.pending = None;
            if self.open.is_some() {
                self.close_at.get_or_insert(now + PREVIEW_LEAVE_MS);
            }
            return TipStep::Keep;
        };
        if self.ended {
            return TipStep::Keep;
        }
        self.close_at = None;
        match self.open {
            Some(open) if open == item => TipStep::Keep,
            Some(_) => {
                self.open = Some(item);
                TipStep::Open(item)
            }
            None => {
                if self.pending.map(|(p, _)| p) != Some(item) {
                    self.pending = Some((item, now + PREVIEW_OPEN_MS));
                }
                TipStep::Keep
            }
        }
    }

    /// Opens or closes what is due at `now`.
    pub fn tick(&mut self, now: u64) -> TipStep {
        if let Some((item, due)) = self.pending {
            if due <= now {
                self.pending = None;
                self.open = Some(item);
                return TipStep::Open(item);
            }
        }
        if self.close_at.is_some_and(|due| due <= now) {
            return self.close();
        }
        TipStep::Keep
    }

    /// Closes at once (a press); the bubble opens again only after the pointer has left
    /// the pictograms and come back.
    pub fn dismiss(&mut self) -> TipStep {
        self.ended = true;
        self.close()
    }

    /// While a bar panel is open (`on`): closes, and opens nothing until it is turned off.
    ///
    /// A panel does not end the hover as a press does: turned off at `now` with the pointer
    /// resting on a pictogram, the bubble opens after the usual [`PREVIEW_OPEN_MS`], unless
    /// a press came and the pointer has not left the pictograms since.
    pub fn block(&mut self, on: bool, now: u64) -> TipStep {
        self.blocked = on;
        if on {
            return self.close();
        }
        if let (false, Some(item)) = (self.ended, self.under) {
            self.pending = Some((item, now + PREVIEW_OPEN_MS));
        }
        TipStep::Keep
    }

    /// When `tick` must be called next.
    pub fn deadline(&self) -> Option<u64> {
        let open = self.pending.map(|(_, due)| due);
        match (open, self.close_at) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }
    }

    /// Item whose bubble is shown.
    pub fn open_item(&self) -> Option<StatusItem> {
        self.open
    }

    fn close(&mut self) -> TipStep {
        self.pending = None;
        self.close_at = None;
        if self.open.take().is_some() {
            TipStep::Close
        } else {
            TipStep::Keep
        }
    }
}

/// The bubble's rectangle in physical pixels: centred under the pictogram, `TIP_GAP`
/// below the bar's strip, and kept `TIP_EDGE` inside the monitor.
///
/// `anchor_x` and `strip_bottom` are physical, `card` is the bubble's physical size,
/// `scale` is the monitor's.
pub fn status_tip_place(
    anchor_x: i32,
    strip_bottom: i32,
    card: (i32, i32),
    monitor: Rect,
    scale: f64,
) -> Rect {
    let edge = (TIP_EDGE * scale).round() as i32;
    let gap = (TIP_GAP * scale).round() as i32;
    let (w, h) = card;
    let left = monitor.x + edge;
    let right = monitor.x + monitor.w - edge - w;
    let x = (anchor_x - w / 2).min(right).max(left);
    Rect {
        x,
        y: strip_bottom + gap,
        w,
        h,
    }
}

#[cfg(test)]
mod tests {
    use super::StatusItem::{Battery, Network, Volume};
    use super::*;

    fn opened() -> StatusTipTracker {
        let mut t = StatusTipTracker::default();
        t.hover(0, Some(Volume));
        assert_eq!(t.tick(400), TipStep::Open(Volume));
        t
    }

    #[test]
    fn opens_after_the_rest() {
        let mut t = StatusTipTracker::default();
        assert_eq!(t.hover(0, Some(Volume)), TipStep::Keep);
        assert_eq!(t.deadline(), Some(400));
        assert_eq!(t.tick(399), TipStep::Keep);
        assert_eq!(t.tick(400), TipStep::Open(Volume));
    }

    #[test]
    fn a_neighbour_switches_at_once() {
        let mut t = opened();
        assert_eq!(t.hover(500, Some(Network)), TipStep::Open(Network));
    }

    #[test]
    fn the_gap_between_pictograms_does_not_close() {
        let mut t = opened();
        t.hover(500, None);
        assert_eq!(t.hover(600, Some(Network)), TipStep::Open(Network));
        assert_eq!(t.tick(760), TipStep::Keep);
    }

    #[test]
    fn leaving_closes_after_the_grace() {
        let mut t = opened();
        assert_eq!(t.hover(500, None), TipStep::Keep);
        assert_eq!(t.deadline(), Some(750));
        assert_eq!(t.tick(750), TipStep::Close);
    }

    #[test]
    fn leaving_before_the_rest_opens_nothing() {
        let mut t = StatusTipTracker::default();
        t.hover(0, Some(Battery));
        t.hover(200, None);
        assert_eq!(t.tick(400), TipStep::Keep);
    }

    #[test]
    fn a_press_closes_and_waits_for_a_new_entry() {
        let mut t = opened();
        assert_eq!(t.dismiss(), TipStep::Close);
        assert_eq!(t.hover(600, Some(Volume)), TipStep::Keep);
        assert_eq!(t.tick(1100), TipStep::Keep);
        t.hover(1200, None);
        t.hover(1300, Some(Volume));
        assert_eq!(t.tick(1700), TipStep::Open(Volume));
    }

    #[test]
    fn a_panel_blocks_even_a_pending_bubble() {
        let mut t = StatusTipTracker::default();
        t.hover(0, Some(Volume));
        assert_eq!(t.block(true, 100), TipStep::Keep);
        assert_eq!(t.tick(500), TipStep::Keep);
        assert_eq!(t.hover(600, Some(Network)), TipStep::Keep);
        assert_eq!(t.deadline(), None);
        // The pointer still rests on Network when the panel closes: no new entry needed.
        assert_eq!(t.block(false, 700), TipStep::Keep);
        assert_eq!(t.tick(1099), TipStep::Keep);
        assert_eq!(t.tick(1100), TipStep::Open(Network));
    }

    #[test]
    fn block_closes_an_open_bubble() {
        let mut t = opened();
        assert_eq!(t.block(true, 500), TipStep::Close);
    }

    #[test]
    fn a_press_then_a_panel_comes_back_after_a_leave() {
        let mut t = opened();
        assert_eq!(t.dismiss(), TipStep::Close);
        t.block(true, 500);
        t.hover(600, None);
        t.block(false, 700);
        assert_eq!(t.deadline(), None);
        t.hover(800, Some(Volume));
        assert_eq!(t.tick(1199), TipStep::Keep);
        assert_eq!(t.tick(1200), TipStep::Open(Volume));
    }

    #[test]
    fn a_panel_closing_under_a_resting_pointer_opens_without_a_new_hover() {
        let mut t = StatusTipTracker::default();
        t.block(true, 0);
        t.hover(100, Some(Volume));
        assert_eq!(t.block(false, 1000), TipStep::Keep);
        assert_eq!(t.deadline(), Some(1400));
        assert_eq!(t.tick(1399), TipStep::Keep);
        assert_eq!(t.tick(1400), TipStep::Open(Volume));
    }

    #[test]
    fn a_panel_closing_with_the_pointer_off_waits_for_an_entry() {
        let mut t = StatusTipTracker::default();
        t.block(true, 0);
        t.hover(100, Some(Volume));
        t.hover(200, None);
        t.block(false, 1000);
        assert_eq!(t.deadline(), None);
        t.hover(1500, Some(Battery));
        assert_eq!(t.tick(1899), TipStep::Keep);
        assert_eq!(t.tick(1900), TipStep::Open(Battery));
    }

    #[test]
    fn a_press_still_holds_after_a_panel_if_the_pointer_never_left() {
        let mut t = opened();
        t.dismiss();
        t.block(true, 500);
        t.block(false, 600);
        assert_eq!(t.deadline(), None);
        assert_eq!(t.tick(100_000), TipStep::Keep);
    }

    #[test]
    fn items_use_their_wire_names() {
        for (item, name) in [
            (Volume, "volume"),
            (Network, "network"),
            (Battery, "battery"),
        ] {
            let json = serde_json::to_value(item).unwrap();
            assert_eq!(json, serde_json::json!(name));
            assert_eq!(serde_json::from_value::<StatusItem>(json).unwrap(), item);
        }
    }

    const FULL_HD: Rect = Rect {
        x: 0,
        y: 0,
        w: 1920,
        h: 1080,
    };

    #[test]
    fn centred_under_the_pictogram() {
        let r = status_tip_place(1000, 32, (120, 40), FULL_HD, 1.0);
        assert_eq!(
            r,
            Rect {
                x: 940,
                y: 38,
                w: 120,
                h: 40
            }
        );
    }

    #[test]
    fn kept_inside_the_right_edge() {
        let r = status_tip_place(1900, 32, (160, 40), FULL_HD, 1.0);
        assert_eq!(r.x, 1920 - 8 - 160);
    }

    #[test]
    fn kept_inside_the_left_edge() {
        let r = status_tip_place(10, 32, (160, 40), FULL_HD, 1.0);
        assert_eq!(r.x, 8);
    }

    #[test]
    fn another_monitor_at_its_own_scale() {
        let monitor = Rect {
            x: 1920,
            y: 0,
            w: 2560,
            h: 1440,
        };
        let r = status_tip_place(4470, 48, (180, 60), monitor, 1.5);
        assert_eq!(r.x, 1920 + 2560 - 12 - 180);
        assert_eq!(r.y, 57);
    }
}
