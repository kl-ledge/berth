//! When the hidden window of the bar is made and removed. Nothing here is Windows' or Tauri's.

use std::time::{Duration, Instant};

/// The wait before a second try; each failure that follows doubles it.
const FIRST_WAIT: Duration = Duration::from_secs(1);

/// The longest wait between two tries.
const LONGEST_WAIT: Duration = Duration::from_secs(64);

/// A window that held this long did not fail because of how it was made.
const STEADY: Duration = Duration::from_secs(60);

/// How long a window that was removed may take to say that it is gone. Then another is tried
/// all the same: the bar must not wait for ever.
pub const CLOSING_LIMIT: Duration = Duration::from_secs(5);

/// What the end of a window calls for.
#[derive(Debug, PartialEq, Eq)]
pub enum End {
    /// It was asked for: another may be made.
    Asked,
    /// Nobody asked for it: that window failed.
    Lost,
    /// Nothing: a former window, or Berth is quitting.
    Nothing,
}

/// The life of the window, one at a time. Each has its number: what is said of a former one
/// changes nothing.
#[derive(Debug, Default)]
pub struct Life {
    /// The one that is there, or being made, and since when.
    open: Option<(u32, Instant)>,
    /// The one being removed, and since when: Tauri refuses another of the same label meanwhile.
    closing: Option<(u32, Instant)>,
    last: u32,
    /// How many failed in a row.
    failures: u32,
    /// Not to be made again before that.
    shut_until: Option<Instant>,
}

impl Life {
    /// The number of the window to make at `now`, if one is `needed` and missing. It counts as
    /// there from then on: making it lets other work of the same thread run meanwhile.
    pub fn open(&mut self, needed: bool, now: Instant) -> Option<u32> {
        let waits = self.shut_until.is_some_and(|until| now < until);
        let closing = self.closing;
        let closing = closing.is_some_and(|(_, since)| now < since + CLOSING_LIMIT);
        if !needed || self.open.is_some() || waits || closing {
            return None;
        }
        self.closing = None;
        self.last = self.last.wrapping_add(1);
        self.open = Some((self.last, now));
        Some(self.last)
    }

    /// The window `number` could not be made, or its page died: it is to be removed. Returns how long to wait before
    /// [`Life::open`] gives another; `None` when it was already gone.
    pub fn failed(&mut self, number: u32, now: Instant) -> Option<Duration> {
        let (_, since) = self.open.take_if(|(open, _)| *open == number)?;
        self.closing = Some((number, now));
        if now.saturating_duration_since(since) >= STEADY {
            self.failures = 0;
        }
        let wait = FIRST_WAIT * 2_u32.saturating_pow(self.failures);
        let wait = wait.min(LONGEST_WAIT);
        self.failures = (self.failures + 1).min(10);
        self.shut_until = Some(now + wait);
        Some(wait)
    }

    /// The page has no frame left. Returns the number of the window to remove, if any: not when
    /// a widget came in the bar meanwhile, whose frame the page is about to make.
    pub fn idle(&mut self, needed: bool, now: Instant) -> Option<u32> {
        if needed {
            return None;
        }
        let (number, _) = self.open.take()?;
        self.closing = Some((number, now));
        Some(number)
    }

    /// Windows says that the window `number` is gone, while Berth is `quitting` or not.
    pub fn destroyed(&mut self, number: u32, quitting: bool) -> End {
        if self.gone(number) {
            return End::Asked;
        }
        let open = self.open.is_some_and(|(open, _)| open == number);
        if open && !quitting {
            End::Lost
        } else {
            End::Nothing
        }
    }

    /// The window `number` is gone, or will never say so. Returns whether another may be made.
    pub fn gone(&mut self, number: u32) -> bool {
        self.closing.take_if(|(one, _)| *one == number).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(start: Instant, seconds: u64) -> Instant {
        start + Duration::from_secs(seconds)
    }

    #[test]
    fn there_is_one_window_and_only_while_a_widget_needs_it() {
        let (mut life, now) = (Life::default(), Instant::now());
        assert_eq!(life.open(false, now), None);
        assert_eq!(life.open(true, now), Some(1));
        assert_eq!(life.open(true, now), None, "one for all the widgets");
        assert_eq!(life.open(false, now), None);
        assert_eq!(life.idle(false, now), Some(1));
        assert_eq!(life.idle(false, now), None, "already removed");
    }

    #[test]
    fn a_widget_put_back_waits_for_the_former_window_to_be_gone() {
        let (mut life, now) = (Life::default(), Instant::now());
        life.open(true, now);
        life.idle(false, now);
        assert_eq!(life.open(true, now), None, "its label is still taken");
        assert!(!life.gone(7), "not that one");
        assert_eq!(life.open(true, now), None);
        assert!(life.gone(1));
        assert_eq!(life.open(true, now), Some(2), "at once then");
        assert!(!life.gone(1) && !life.gone(2), "nothing is being removed");
        assert_eq!(life.open(true, now), None);
    }

    #[test]
    fn a_window_that_never_says_it_is_gone_does_not_block_the_bar() {
        let (mut life, now) = (Life::default(), Instant::now());
        life.open(true, now);
        life.idle(false, now);
        assert_eq!(life.open(true, after(now, 4)), None);
        assert_eq!(life.open(true, now + CLOSING_LIMIT), Some(2));
        assert!(!life.gone(1), "too late to matter");
    }

    #[test]
    fn a_widget_added_before_the_page_is_idle_keeps_the_window() {
        let (mut life, now) = (Life::default(), Instant::now());
        life.open(true, now);
        // Said at each snapshot, for a widget that stopped too.
        assert_eq!([(); 3].map(|()| life.idle(true, now)), [None; 3]);
        assert_eq!(life.open(true, now), None, "still there");
        assert_eq!(life.idle(false, now), Some(1), "once that one left too");
    }

    #[test]
    fn it_is_made_again_later_and_later_when_it_keeps_failing() {
        let (mut life, mut now) = (Life::default(), Instant::now());
        for wait in [1, 2, 4, 8, 16, 32, 64, 64] {
            let number = life.open(true, now).expect("a window");
            assert_eq!(life.failed(number, now), Some(Duration::from_secs(wait)));
            assert_eq!(life.failed(number, now), None, "said twice");
            assert!(life.gone(number));
            assert_eq!(life.open(true, after(now, wait - 1)), None, "too soon");
            now = after(now, wait);
        }
    }

    #[test]
    fn one_that_failed_is_not_made_again_beside_the_former() {
        let (mut life, now) = (Life::default(), Instant::now());
        life.open(true, now);
        life.failed(1, now);
        assert_eq!(life.open(true, after(now, 2)), None);
        assert!(life.gone(1));
        assert_eq!(life.open(true, after(now, 2)), Some(2));
    }

    #[test]
    fn a_window_that_goes_unasked_is_made_again_unless_berth_quits() {
        let (mut life, now) = (Life::default(), Instant::now());
        life.open(true, now);
        assert_eq!(life.destroyed(1, true), End::Nothing);
        assert_eq!(life.destroyed(7, false), End::Nothing, "not that one");
        assert_eq!(life.destroyed(1, false), End::Lost);
        assert_eq!(life.failed(1, now), Some(FIRST_WAIT));
        assert_eq!(life.destroyed(1, false), End::Asked, "removed since");
        assert_eq!(life.destroyed(1, false), End::Nothing, "said twice");
        assert_eq!(life.open(true, after(now, 1)), Some(2));
    }

    #[test]
    fn a_window_that_held_starts_the_waits_again() {
        let (mut life, now) = (Life::default(), Instant::now());
        let first = life.open(true, now).unwrap();
        life.failed(first, now);
        life.gone(first);
        let second = life.open(true, after(now, 1)).unwrap();
        assert_eq!(life.failed(first, after(now, 1)), None, "a former one");
        let wait = life.failed(second, after(now, 61));
        assert_eq!(wait, Some(FIRST_WAIT));
    }
}
