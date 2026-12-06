//! When to fetch the forecast again.

use std::time::Duration;

/// Delay before the next forecast fetch, given how many fetches in a row
/// have failed for the current place.
///
/// The steady cadence is 30 minutes. After a failure Berth retries after one
/// minute, then five, then falls back to 30: at logon the network is often
/// not up yet when Berth starts.
pub fn next_refresh_delay(consecutive_failures: u32) -> Duration {
    let minutes = match consecutive_failures {
        1 => 1,
        2 => 5,
        _ => 30,
    };
    Duration::from_secs(minutes * 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIN: Duration = Duration::from_secs(60);

    #[test]
    fn success_waits_thirty_minutes() {
        assert_eq!(next_refresh_delay(0), 30 * MIN);
    }

    #[test]
    fn failures_retry_after_one_then_five_minutes_then_thirty() {
        assert_eq!(next_refresh_delay(1), MIN);
        assert_eq!(next_refresh_delay(2), 5 * MIN);
        assert_eq!(next_refresh_delay(3), 30 * MIN);
        assert_eq!(next_refresh_delay(u32::MAX), 30 * MIN);
    }
}
