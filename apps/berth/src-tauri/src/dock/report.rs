//! The shell's rectangle as the view measured it last.
//!
//! Each report is a command of its own, and async commands reach the main thread in no
//! set order: after a jump of the dock's size, a report measured mid-transition could land
//! after the final one, and the view, which sends only changes, would never send the
//! final one again. The view stamps each report with its document's session and a count
//! ([`ReportStamp`]); within a session a report counted before the one held is dropped,
//! and a new session (the view reloaded) is always heard. It does not place anything.

use serde::Deserialize;

use super::ShellRect;

/// Where a shell report stands among the view's reports.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ReportStamp {
    /// Random id of the view's document, drawn once per load.
    pub session: String,
    /// Count of the document's reports, growing from 1.
    pub seq: u64,
}

impl ReportStamp {
    /// Whether the session is a non-empty id of at most 64 characters.
    pub fn is_valid(&self) -> bool {
        !self.session.is_empty() && self.session.len() <= 64
    }

    /// Whether a report stamped so comes after one stamped `held`: any report of another
    /// session, else a higher count.
    fn follows(&self, held: &ReportStamp) -> bool {
        self.session != held.session || self.seq > held.seq
    }
}

/// The latest shell report, by its stamp.
#[derive(Debug, Default)]
pub(super) struct ReportedShell {
    last: Option<(ShellRect, ReportStamp)>,
}

impl ReportedShell {
    /// Holds `shell`, stamped `stamp`, unless it comes before the report held; returns
    /// whether it was taken.
    pub(super) fn record(&mut self, shell: ShellRect, stamp: ReportStamp) -> bool {
        if self
            .last
            .as_ref()
            .is_some_and(|(_, held)| !stamp.follows(held))
        {
            return false;
        }
        self.last = Some((shell, stamp));
        true
    }

    /// The shell held, if the view reported one.
    pub(super) fn get(&self) -> Option<ShellRect> {
        self.last.as_ref().map(|(shell, _)| *shell)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shell(width: f64) -> ShellRect {
        ShellRect {
            x: 35.0,
            y: 0.0,
            width,
            height: 58.0,
            view_height: 68.0,
        }
    }

    fn stamp(session: &str, seq: u64) -> ReportStamp {
        ReportStamp {
            session: session.into(),
            seq,
        }
    }

    #[test]
    fn the_first_report_is_taken() {
        let mut reported = ReportedShell::default();
        assert!(reported.record(shell(495.2), stamp("a", 7)));
        assert_eq!(reported.get(), Some(shell(495.2)));
    }

    #[test]
    fn a_report_counted_before_the_held_one_is_dropped() {
        let mut reported = ReportedShell::default();
        assert!(reported.record(shell(495.2), stamp("a", 6)));
        // Measured mid-transition, arrived last.
        assert!(!reported.record(shell(477.6), stamp("a", 5)));
        assert_eq!(reported.get(), Some(shell(495.2)));
        // The same count again is the same report, or a stale one.
        assert!(!reported.record(shell(477.6), stamp("a", 6)));
        assert!(reported.record(shell(500.0), stamp("a", 7)));
        assert_eq!(reported.get(), Some(shell(500.0)));
    }

    #[test]
    fn a_reloaded_view_is_heard_whatever_its_count() {
        let mut reported = ReportedShell::default();
        assert!(reported.record(shell(495.2), stamp("a", 900)));
        // The reloaded view counts from 1 again, under a new session.
        assert!(reported.record(shell(477.6), stamp("b", 1)));
        assert_eq!(reported.get(), Some(shell(477.6)));
        assert!(!reported.record(shell(400.0), stamp("b", 1)));
    }

    #[test]
    fn only_a_short_session_and_a_count_make_a_valid_stamp() {
        assert!(stamp("4f1c2b9e-1d2a-4c3b-9a8e-7f6d5c4b3a21", 1).is_valid());
        assert!(!stamp("", 1).is_valid());
        assert!(!stamp(&"x".repeat(65), 1).is_valid());
    }
}
