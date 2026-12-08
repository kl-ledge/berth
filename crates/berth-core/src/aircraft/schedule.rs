//! When to ask adsb.lol again.
//!
//! Without a key adsb.lol allows 500 requests a day per IP. The cadence is a
//! minute while an aircraft is within the radius and three minutes otherwise,
//! but every request takes a token from a [`Budget`] that refills at the daily
//! quota spread over 24 hours: a burst runs at the full cadence, then it slows
//! to what the quota allows.

use std::time::Duration;

/// Cadence while an aircraft is within the radius.
pub const NEAR: Duration = Duration::from_secs(60);
/// Cadence while the sky is empty.
pub const EMPTY: Duration = Duration::from_secs(180);
/// The shortest step, whatever the quota.
const MIN_STEP: Duration = Duration::from_secs(15);
/// Requests the budget holds for a burst.
const BURST: f64 = 30.0;
const DAY_S: f64 = 86_400.0;
/// Absorbs the rounding of the refill rate, so a token due at 192 s is there at 192 s.
const EPSILON: f64 = 1e-6;

/// A token bucket over the daily quota.
#[derive(Debug, Clone, PartialEq)]
pub struct Budget {
    tokens: f64,
    per_second: f64,
    at_s: f64,
}

impl Budget {
    /// A full budget for `daily` requests a day, at `now_s` seconds.
    pub fn new(daily: u32, now_s: f64) -> Budget {
        Budget {
            tokens: BURST,
            per_second: f64::from(daily) / DAY_S,
            at_s: now_s,
        }
    }

    fn refill(&mut self, now_s: f64) {
        let elapsed = (now_s - self.at_s).max(0.0);
        self.tokens = (self.tokens + elapsed * self.per_second).min(BURST);
        self.at_s = self.at_s.max(now_s);
    }

    /// Takes a token for a request made at `now_s`, if there is one.
    pub fn take(&mut self, now_s: f64) -> bool {
        self.refill(now_s);
        if self.tokens >= 1.0 - EPSILON {
            self.tokens -= 1.0;
            true
        } else {
            false
        }
    }

    /// How long until a token is there, from `now_s`.
    pub fn wait(&mut self, now_s: f64) -> Duration {
        self.refill(now_s);
        let missing = (1.0 - self.tokens).max(0.0);
        if missing <= EPSILON {
            return Duration::ZERO;
        }
        Duration::from_secs_f64((missing / self.per_second - EPSILON).ceil().max(0.0))
    }
}

/// The delay before the next request.
///
/// `near` says whether the last answer had an aircraft within the radius,
/// `failures` counts failed requests in a row, `retry_after` is the server's
/// `Retry-After` after a refusal, and `budget_wait` is [`Budget::wait`].
pub fn next_delay(
    near: bool,
    failures: u32,
    retry_after: Option<Duration>,
    budget_wait: Duration,
) -> Duration {
    let cadence = match failures {
        0 if near => NEAR,
        0 => EMPTY,
        1 => Duration::from_secs(60),
        2 => Duration::from_secs(300),
        _ => Duration::from_secs(900),
    };
    cadence
        .max(retry_after.unwrap_or_default())
        .max(budget_wait)
        .max(MIN_STEP)
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: Duration = Duration::from_secs(1);

    #[test]
    fn a_minute_with_aircraft_near_three_without() {
        assert_eq!(next_delay(true, 0, None, Duration::ZERO), 60 * S);
        assert_eq!(next_delay(false, 0, None, Duration::ZERO), 180 * S);
    }

    #[test]
    fn failures_back_off_to_fifteen_minutes() {
        assert_eq!(next_delay(true, 1, None, Duration::ZERO), 60 * S);
        assert_eq!(next_delay(true, 2, None, Duration::ZERO), 300 * S);
        assert_eq!(next_delay(true, 9, None, Duration::ZERO), 900 * S);
    }

    #[test]
    fn retry_after_and_the_budget_can_only_lengthen_the_delay() {
        assert_eq!(
            next_delay(true, 1, Some(3600 * S), Duration::ZERO),
            3600 * S
        );
        assert_eq!(next_delay(true, 0, Some(5 * S), Duration::ZERO), 60 * S);
        assert_eq!(next_delay(true, 0, None, 200 * S), 200 * S);
    }

    #[test]
    fn a_full_budget_allows_a_burst_then_paces_at_the_daily_rate() {
        let mut budget = Budget::new(450, 0.0);
        for _ in 0..30 {
            assert!(budget.take(0.0));
        }
        assert!(!budget.take(0.0));
        // 450 a day is one every 192 s.
        assert_eq!(budget.wait(0.0), 192 * S);
        assert!(!budget.take(191.0));
        assert!(budget.take(192.0));
    }

    #[test]
    fn a_day_at_the_near_cadence_stays_under_the_quota() {
        let mut budget = Budget::new(450, 0.0);
        let (mut now, mut sent) = (0.0, 0);
        while now < DAY_S {
            if budget.take(now) {
                sent += 1;
            }
            let wait = budget.wait(now);
            now += next_delay(true, 0, None, wait).as_secs_f64();
        }
        assert!(sent <= 480, "sent {sent}");
        assert!(sent >= 400, "sent {sent}");
    }

    #[test]
    fn the_budget_never_holds_more_than_a_burst() {
        let mut budget = Budget::new(7200, 0.0);
        assert!(budget.take(1_000_000.0));
        for _ in 0..29 {
            assert!(budget.take(1_000_000.0));
        }
        assert!(!budget.take(1_000_000.0));
    }
}
