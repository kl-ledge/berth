//! When the hidden window of the bar is made and removed. Nothing here is Windows' or Tauri's.

use std::time::{Duration, Instant};

/// The wait before a second try; each failure that follows doubles it.
const FIRST_WAIT: Duration = Duration::from_secs(1);

/// The longest wait between two tries.
const LONGEST_WAIT: Duration = Duration::from_secs(64);

/// A window that held this long did not fail because of how it was made.
const STEADY: Duration = Duration::from_secs(60);

/// The life of the window, one at a time. Each has its number: what is said of a former one
/// changes nothing.
#[derive(Debug, Default)]
pub struct Life {
    /// The one that is there, or being made, and since when.
    open: Option<(u32, Instant)>,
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
        if !needed || self.open.is_some() || waits {
            return None;
        }
        self.last = self.last.wrapping_add(1);
        self.open = Some((self.last, now));
        Some(self.last)
    }

    /// The window `number` could not be made, or its page died. Returns how long to wait before
    /// [`Life::open`] gives another; `None` when it was already gone.
    pub fn failed(&mut self, number: u32, now: Instant) -> Option<Duration> {
        let (_, since) = self.open.take_if(|(open, _)| *open == number)?;
        if now.saturating_duration_since(since) >= STEADY {
            self.failures = 0;
        }
        let wait = FIRST_WAIT * 2_u32.saturating_pow(self.failures);
        let wait = wait.min(LONGEST_WAIT);
        self.failures = (self.failures + 1).min(10);
        self.shut_until = Some(now + wait);
        Some(wait)
    }

    /// The page has no frame left. Returns whether to remove the window: not when a widget came
    /// in the bar meanwhile, whose frame the page is about to make.
    pub fn idle(&mut self, needed: bool) -> bool {
        !needed && self.open.take().is_some()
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
        assert!(life.idle(false));
        assert!(!life.idle(false), "already removed");
        assert_eq!(life.open(true, now), Some(2), "at once");
    }

    #[test]
    fn a_widget_added_before_the_page_is_idle_keeps_the_window() {
        let (mut life, now) = (Life::default(), Instant::now());
        life.open(true, now);
        assert!(!life.idle(true));
        assert_eq!(life.open(true, now), None, "still there");
        assert!(life.idle(false), "said again once that one left too");
    }

    #[test]
    fn it_is_made_again_later_and_later_when_it_keeps_failing() {
        let (mut life, mut now) = (Life::default(), Instant::now());
        for wait in [1, 2, 4, 8, 16, 32, 64, 64] {
            let number = life.open(true, now).expect("a window");
            assert_eq!(life.failed(number, now), Some(Duration::from_secs(wait)));
            assert_eq!(life.failed(number, now), None, "said twice");
            assert_eq!(life.open(true, after(now, wait - 1)), None, "too soon");
            now = after(now, wait);
        }
    }

    #[test]
    fn a_window_that_held_starts_the_waits_again() {
        let (mut life, now) = (Life::default(), Instant::now());
        let first = life.open(true, now).unwrap();
        life.failed(first, now);
        let second = life.open(true, after(now, 1)).unwrap();
        assert_eq!(life.failed(first, after(now, 1)), None, "a former one");
        let wait = life.failed(second, after(now, 61));
        assert_eq!(wait, Some(FIRST_WAIT));
    }
}
