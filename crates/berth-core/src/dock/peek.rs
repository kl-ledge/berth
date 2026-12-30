//! When a window is shown at its real size under the pointer's preview card, and where its
//! picture goes.
//!
//! Pure: callers feed it the window of the card under the pointer and the time (milliseconds
//! from one monotonic clock), and act on the step it returns. A window is its raw handle: the
//! panel's ids change with every new content, under a pointer that did not move.

use crate::layout::Rect;

/// How long the pointer rests on a card before the first window is shown.
pub const PEEK_OPEN_MS: u64 = 250;
/// How long the pointer may be off every card, as between two, before the window goes.
pub const PEEK_LEAVE_MS: u64 = 100;

/// The most a picture may differ from its window's rectangle, in physical pixels, for the
/// difference to be the window's invisible borders: 9 px a side at 125 %, more above.
const BORDERS_PX: i32 = 64;

/// What the caller does next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeekStep {
    /// Nothing changes.
    Keep,
    /// Show this window, in place of the one shown if any.
    Show(isize),
    /// Show none.
    Hide,
}

/// Decides which window is shown.
#[derive(Debug, Default)]
pub struct PeekTracker {
    shown: Option<isize>,
    /// A window waiting to be shown, with the time it is.
    pending: Option<(isize, u64)>,
    /// When the window shown goes if nothing changes.
    hide_at: Option<u64>,
}

impl PeekTracker {
    /// The window of the card under the pointer; `None` off every card.
    pub fn hover(&mut self, now: u64, window: Option<isize>) -> PeekStep {
        let Some(window) = window else {
            self.pending = None;
            if self.shown.is_some() {
                self.hide_at.get_or_insert(now + PEEK_LEAVE_MS);
            }
            return PeekStep::Keep;
        };
        self.hide_at = None;
        if self.shown.is_none() {
            if self.pending.map(|(waiting, _)| waiting) != Some(window) {
                self.pending = Some((window, now + PEEK_OPEN_MS));
            }
            return PeekStep::Keep;
        }
        if self.shown == Some(window) {
            return PeekStep::Keep;
        }
        self.shown = Some(window);
        PeekStep::Show(window)
    }

    /// Shows or hides what is due at `now`.
    pub fn tick(&mut self, now: u64) -> PeekStep {
        if let Some((window, _)) = self.pending.filter(|(_, due)| *due <= now) {
            self.pending = None;
            self.shown = Some(window);
            return PeekStep::Show(window);
        }
        if self.hide_at.is_some_and(|due| due <= now) {
            return self.close();
        }
        PeekStep::Keep
    }

    /// Hides at once, and forgets the card under the pointer.
    pub fn close(&mut self) -> PeekStep {
        self.pending = None;
        self.hide_at = None;
        match self.shown.take() {
            Some(_) => PeekStep::Hide,
            None => PeekStep::Keep,
        }
    }

    /// When `tick` must be called next.
    pub fn deadline(&self) -> Option<u64> {
        self.pending.map(|(_, due)| due).or(self.hide_at)
    }

    /// The window shown.
    pub fn shown(&self) -> Option<isize> {
        self.shown
    }
}

/// Where the picture of a window goes, whose rectangle is `outer` and whose picture DWM
/// measures as `source` (width, height).
///
/// DWM's picture may leave out the invisible borders by which a window is resized. They lie
/// on the left, the right and the bottom, or on every side of a `maximized` one: a picture
/// about as large as `outer` keeps its own size, so that it is not stretched by them. Any
/// other size is another scale, and the picture fills `outer`.
pub fn picture_rect(outer: Rect, source: (i32, i32), maximized: bool) -> Rect {
    let (dw, dh) = (outer.w - source.0, outer.h - source.1);
    if dw.abs() > BORDERS_PX || dh.abs() > BORDERS_PX {
        return outer;
    }
    Rect {
        x: outer.x + dw / 2,
        y: outer.y + if maximized { dh / 2 } else { 0 },
        w: source.0,
        h: source.1,
    }
}

#[cfg(test)]
mod tests {
    use super::PeekStep::{Hide, Keep, Show};
    use super::*;

    /// A tracker that shows window 1 since 250 ms, the pointer on its card.
    fn showing() -> PeekTracker {
        let mut t = PeekTracker::default();
        t.hover(0, Some(1));
        assert_eq!(t.tick(250), Show(1));
        t
    }

    #[test]
    fn it_shows_after_250_ms_on_the_same_card() {
        let mut t = PeekTracker::default();
        assert_eq!(t.hover(0, Some(1)), Keep);
        assert_eq!(t.hover(100, Some(1)), Keep);
        assert_eq!(t.deadline(), Some(250));
        assert_eq!(t.tick(249), Keep);
        assert_eq!(t.tick(250), Show(1));
        assert_eq!((t.shown(), t.deadline()), (Some(1), None));
    }

    #[test]
    fn a_sweep_across_the_cards_shows_nothing() {
        let mut t = PeekTracker::default();
        t.hover(0, Some(1));
        t.hover(200, Some(2));
        assert_eq!(t.tick(250), Keep);
        t.hover(300, None);
        assert_eq!(t.deadline(), None);
        assert_eq!(t.tick(1000), Keep);
    }

    #[test]
    fn the_next_card_is_shown_at_once_across_the_gap() {
        let mut t = showing();
        assert_eq!(t.hover(400, None), Keep);
        assert_eq!(t.deadline(), Some(500));
        assert_eq!(t.hover(450, Some(2)), Show(2));
        assert_eq!(t.deadline(), None);
        assert_eq!(t.hover(460, Some(3)), Show(3));
    }

    #[test]
    fn leaving_the_cards_hides_after_100_ms() {
        let mut t = showing();
        t.hover(400, None);
        // Said again, it does not put the end off.
        t.hover(450, None);
        assert_eq!(t.tick(499), Keep);
        assert_eq!(t.tick(500), Hide);
        assert_eq!((t.shown(), t.deadline()), (None, None));
    }

    #[test]
    fn coming_back_to_the_card_keeps_it() {
        let mut t = showing();
        t.hover(400, None);
        assert_eq!(t.hover(450, Some(1)), Keep);
        assert_eq!(t.deadline(), None);
    }

    #[test]
    fn closing_hides_once_and_forgets_what_waits() {
        let mut t = showing();
        assert_eq!(t.close(), Hide);
        assert_eq!(t.close(), Keep);
        t.hover(500, Some(1));
        assert_eq!(t.close(), Keep);
        assert_eq!(t.tick(2000), Keep);
    }

    const OUTER: Rect = Rect {
        x: 100,
        y: 50,
        w: 816,
        h: 608,
    };

    #[test]
    fn a_picture_of_the_whole_window_covers_it() {
        assert_eq!(picture_rect(OUTER, (816, 608), false), OUTER);
    }

    #[test]
    fn a_picture_without_the_invisible_borders_sits_inside_them() {
        let inside = Rect {
            x: 108,
            y: 50,
            w: 800,
            h: 600,
        };
        assert_eq!(picture_rect(OUTER, (800, 600), false), inside);
    }

    #[test]
    fn a_maximized_picture_is_centred_on_its_place() {
        let work = Rect {
            x: 1920,
            y: 40,
            w: 1920,
            h: 1040,
        };
        let spilling = Rect {
            x: 1912,
            y: 32,
            w: 1936,
            h: 1056,
        };
        assert_eq!(picture_rect(work, (1936, 1056), true), spilling);
        assert_eq!(picture_rect(spilling, (1920, 1040), true), work);
    }

    #[test]
    fn a_picture_at_another_scale_is_stretched_to_the_window() {
        assert_eq!(picture_rect(OUTER, (544, 405), false), OUTER);
    }
}
