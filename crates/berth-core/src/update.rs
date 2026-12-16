//! Berth's own updates: when to look for one and what the views show.
//!
//! The app checks the release feed, downloads a newer installer in the
//! background and keeps it until the user installs it, from the Berth menu or the
//! About page. No HTTP here: the app reports each step and asks how long to wait.

use std::time::Duration;

use serde::{Deserialize, Serialize};

/// Delay between the start of Berth and its first update check.
///
/// At logon the network is often not up yet when Berth starts.
pub const FIRST_CHECK_DELAY: Duration = Duration::from_secs(2 * 60);

/// Longest time for one request to the release feed, the installer's download included.
///
/// Without it a connection that hangs (sleep, captive portal) would hold the check loop
/// in `checking` or `downloading` until Berth restarts. The installer is a few MiB.
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(5 * 60);

/// Where Berth's own update stands.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum UpdateView {
    /// No check has run yet.
    #[default]
    Idle,
    /// Asking the release feed for a newer version.
    Checking,
    /// The last check found nothing newer than this version.
    UpToDate,
    /// A newer version is downloading.
    Downloading {
        /// Version being downloaded.
        version: String,
    },
    /// A newer version is downloaded and verified, ready to install.
    Ready {
        /// Version to install.
        version: String,
    },
    /// The last check or download failed; Berth tries again later.
    Failed,
}

impl UpdateView {
    /// Whether a check, periodic or asked for by the user, may run now.
    ///
    /// Once an installer is ready, or while one is on its way, there is
    /// nothing more to ask the feed.
    pub fn wants_check(&self) -> bool {
        matches!(
            self,
            UpdateView::Idle | UpdateView::UpToDate | UpdateView::Failed
        )
    }
}

/// Delay before the next update check, given how many checks in a row have
/// failed.
///
/// The steady cadence is six hours. After a failure Berth retries after
/// five minutes, then thirty, then falls back to six hours.
pub fn next_check_delay(consecutive_failures: u32) -> Duration {
    let minutes = match consecutive_failures {
        1 => 5,
        2 => 30,
        _ => 6 * 60,
    };
    Duration::from_secs(minutes * 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIN: Duration = Duration::from_secs(60);

    #[test]
    fn first_check_waits_for_the_network() {
        assert_eq!(FIRST_CHECK_DELAY, 2 * MIN);
    }

    #[test]
    fn a_stuck_request_gives_up_after_five_minutes() {
        assert_eq!(REQUEST_TIMEOUT, 5 * MIN);
    }

    #[test]
    fn success_waits_six_hours() {
        assert_eq!(next_check_delay(0), 6 * 60 * MIN);
    }

    #[test]
    fn failures_retry_after_five_then_thirty_minutes_then_six_hours() {
        assert_eq!(next_check_delay(1), 5 * MIN);
        assert_eq!(next_check_delay(2), 30 * MIN);
        assert_eq!(next_check_delay(3), 6 * 60 * MIN);
        assert_eq!(next_check_delay(u32::MAX), 6 * 60 * MIN);
    }

    #[test]
    fn checks_only_when_nothing_is_pending() {
        assert!(UpdateView::Idle.wants_check());
        assert!(UpdateView::UpToDate.wants_check());
        assert!(UpdateView::Failed.wants_check());
        assert!(!UpdateView::Checking.wants_check());
        let v = "0.3.0".to_owned();
        assert!(!UpdateView::Downloading { version: v.clone() }.wants_check());
        assert!(!UpdateView::Ready { version: v }.wants_check());
    }

    #[test]
    fn starts_idle() {
        assert_eq!(UpdateView::default(), UpdateView::Idle);
    }

    #[test]
    fn serializes_with_a_state_tag() {
        let ready = UpdateView::Ready {
            version: "0.3.0".into(),
        };
        assert_eq!(
            serde_json::to_value(&ready).unwrap(),
            serde_json::json!({"state": "ready", "version": "0.3.0"})
        );
        assert_eq!(
            serde_json::to_value(UpdateView::Idle).unwrap(),
            serde_json::json!({"state": "idle"})
        );
        assert_eq!(
            serde_json::to_value(UpdateView::UpToDate).unwrap(),
            serde_json::json!({"state": "upToDate"})
        );
    }
}
