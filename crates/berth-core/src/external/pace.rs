//! Holds back data that comes faster than the tiles need it.

use std::time::{Duration, Instant};

/// The shortest time between two that go through.
const EVERY: Duration = Duration::from_secs(1);

/// Lets one through a second at most; of those that came in between, only the last.
#[derive(Debug)]
pub struct Pace<T> {
    last: Option<Instant>,
    held: Option<T>,
}

impl<T> Default for Pace<T> {
    fn default() -> Self {
        Self {
            last: None,
            held: None,
        }
    }
}

impl<T> Pace<T> {
    /// Takes in `value`, and returns it when it may go through at once.
    pub fn push(&mut self, value: T, now: Instant) -> Option<T> {
        self.held = Some(value);
        self.tick(now)
    }

    /// The one held back, once its time has come.
    pub fn tick(&mut self, now: Instant) -> Option<T> {
        let ready = self
            .last
            .is_none_or(|last| now.duration_since(last) >= EVERY);
        let value = self.held.take_if(|_| ready)?;
        self.last = Some(now);
        Some(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_goes_at_once_and_then_the_last_of_each_second() {
        let (mut pace, start) = (Pace::default(), Instant::now());
        let at = |ms| start + Duration::from_millis(ms);
        assert_eq!(pace.push(1, at(0)), Some(1));
        assert_eq!(pace.push(2, at(10)), None);
        assert_eq!(pace.push(3, at(20)), None);
        assert_eq!(pace.tick(at(999)), None);
        assert_eq!(pace.tick(at(1000)), Some(3));
        assert_eq!(pace.tick(at(5000)), None);
        assert_eq!(pace.push(4, at(5000)), Some(4));
    }

    #[test]
    fn one_that_was_held_never_comes_after_a_newer_one() {
        let (mut pace, start) = (Pace::default(), Instant::now());
        pace.push(1, start);
        pace.push(2, start);
        let later = start + Duration::from_secs(2);
        assert_eq!(pace.push(3, later), Some(3));
        assert_eq!(pace.tick(later + Duration::from_secs(2)), None);
    }
}
