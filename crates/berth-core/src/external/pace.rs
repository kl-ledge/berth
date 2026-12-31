//! Says when data that comes faster than the tiles need it may go through.

use std::time::{Duration, Instant};

/// The shortest time between two that go through.
const EVERY: Duration = Duration::from_secs(1);

/// Lets one through a second at most. The caller keeps the last of those that wait.
#[derive(Debug, Default)]
pub struct Pace {
    last: Option<Instant>,
}

impl Pace {
    /// Notes that one goes through at `now`.
    pub fn passed(&mut self, now: Instant) {
        self.last = Some(now);
    }

    /// When the next may go through, if that is after `now`.
    pub fn closed_until(&self, now: Instant) -> Option<Instant> {
        let next = self.last? + EVERY;
        (next > now).then_some(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_goes_at_once_and_the_next_a_second_later() {
        let (mut pace, start) = (Pace::default(), Instant::now());
        let at = |ms| start + Duration::from_millis(ms);
        assert_eq!(pace.closed_until(start), None);
        pace.passed(start);
        assert_eq!(pace.closed_until(at(10)), Some(at(1000)));
        assert_eq!(pace.closed_until(at(999)), Some(at(1000)));
        assert_eq!(pace.closed_until(at(1000)), None);
        pace.passed(at(5000));
        assert_eq!(pace.closed_until(at(5001)), Some(at(6000)));
    }
}
