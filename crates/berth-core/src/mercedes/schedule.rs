//! How often the car is read, how fast to back off when Mercedes throttles,
//! and when the websocket is left alone.
//!
//! Mercedes refuses the websocket of a login (429) once it has connected in 18
//! different clock hours, and forgets them after 6 hours without a connection
//! (README of ReneNulschDE/mbapi2020, « Daily websocket pause »; the owner's
//! log of 2026-12-19 to 27 shows the same 18 hours, twice). Hence a pause every
//! night, and a silence as long after a refusal: retrying sooner never lets the
//! count start again.

use std::time::Duration;

/// The normal pause between two reads.
pub const READ_EVERY: Duration = Duration::from_secs(5 * 60);
/// The longest pause after repeated throttling.
pub const MAX_BACKOFF: Duration = Duration::from_secs(60 * 60);
/// How long the websocket is left alone after it answered 429: the 6 hours
/// Mercedes needs to forget, and a margin.
pub const QUIET: Duration = Duration::from_secs(6 * 3600 + 5 * 60);
/// When the night's pause ends, from local midnight, where it starts.
const NIGHT_END: Duration = QUIET;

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

/// How much of the night's pause is left at `since_midnight`, local time;
/// `None` outside it.
#[must_use]
pub fn night_left(since_midnight: Duration) -> Option<Duration> {
    NIGHT_END
        .checked_sub(since_midnight)
        .filter(|left| !left.is_zero())
}

/// How long a reading due now must still wait: the longer of what is left of
/// the silence after a 429 and of the night's pause. `None` when it can go.
#[must_use]
pub fn hold(quiet_left: Option<Duration>, since_midnight: Duration) -> Option<Duration> {
    quiet_left
        .filter(|left| !left.is_zero())
        .max(night_left(since_midnight))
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

    #[test]
    fn the_night_pause_runs_from_midnight_to_five_past_six() {
        assert_eq!(night_left(min(0)), Some(min(365)));
        assert_eq!(night_left(min(364)), Some(min(1)));
        assert_eq!(night_left(min(365)), None);
        assert_eq!(night_left(min(23 * 60 + 59)), None);
    }

    #[test]
    fn the_longer_hold_wins() {
        let noon = min(12 * 60);
        assert_eq!(hold(None, noon), None);
        assert_eq!(hold(Some(Duration::ZERO), noon), None);
        assert_eq!(hold(Some(min(30)), noon), Some(min(30)));
        assert_eq!(hold(None, min(5)), Some(min(360)));
        assert_eq!(hold(Some(min(30)), min(5)), Some(min(360)));
        assert_eq!(hold(Some(QUIET), min(300)), Some(QUIET));
    }

    /// Reads every 5 minutes for 10 days without a stop: the clock hours with
    /// a connection never pass 18 before 6 quiet hours come.
    #[test]
    fn a_pc_left_on_stays_within_the_18_hours() {
        let (mut hours, mut last) = (std::collections::BTreeSet::new(), 0);
        for at in (0..10 * 24 * 60).step_by(5) {
            if hold(None, min(at % (24 * 60))).is_some() {
                continue;
            }
            if at - last >= 6 * 60 {
                hours.clear();
            }
            hours.insert(at / 60);
            last = at;
            assert!(hours.len() <= 18, "{} hours at minute {at}", hours.len());
        }
    }
}
