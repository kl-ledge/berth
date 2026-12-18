//! How often the car is read, and how fast to back off when Mercedes throttles.

use std::time::Duration;

/// The normal pause between two reads.
pub const READ_EVERY: Duration = Duration::from_secs(5 * 60);
/// The longest pause after repeated throttling.
pub const MAX_BACKOFF: Duration = Duration::from_secs(60 * 60);

/// How the last read ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// The read worked.
    Ok,
    /// Mercedes asked to slow down.
    Throttled,
    /// The read failed for another reason.
    Failed,
}

/// The pause before the next read. Throttling doubles the pause, up to
/// [`MAX_BACKOFF`]; only a read that worked returns to [`READ_EVERY`], so a
/// failure between two 429 keeps the longer pause (spec, « Relevé »).
pub fn next_delay(outcome: Outcome, previous: Duration) -> Duration {
    match outcome {
        Outcome::Ok => READ_EVERY,
        Outcome::Failed => previous.max(READ_EVERY),
        Outcome::Throttled => (previous.max(READ_EVERY) * 2).min(MAX_BACKOFF),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn min(m: u64) -> Duration {
        Duration::from_secs(m * 60)
    }

    #[test]
    fn cadence() {
        assert_eq!(next_delay(Outcome::Ok, min(40)), min(5));
        assert_eq!(next_delay(Outcome::Throttled, min(5)), min(10));
        assert_eq!(next_delay(Outcome::Throttled, min(40)), min(60));
        assert_eq!(next_delay(Outcome::Throttled, min(60)), min(60));
        assert_eq!(next_delay(Outcome::Failed, min(5)), min(5));
    }

    #[test]
    fn a_failure_keeps_the_backed_off_delay() {
        assert_eq!(next_delay(Outcome::Failed, min(40)), min(40));
        assert_eq!(next_delay(Outcome::Ok, min(40)), min(5));
    }
}
