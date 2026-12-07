//! The shell's rectangle as the view measured it last.
//!
//! Each report is a command of its own, and async commands reach the main thread in no
//! set order: after a jump of the dock's size, a report measured mid-transition could land
//! after the final one, and the view, which sends only changes, would never send the
//! final one again. The view stamps each report with the time of its measure, and a
//! report older than the one held is dropped. It does not place anything.

use super::ShellRect;

/// The latest shell report, by the time of its measure.
#[derive(Debug, Default)]
pub(super) struct ReportedShell {
    last: Option<(ShellRect, f64)>,
}

impl ReportedShell {
    /// Holds `shell`, measured at `at` (ms), unless the report held was measured later;
    /// returns whether it was taken.
    pub(super) fn record(&mut self, shell: ShellRect, at: f64) -> bool {
        if self.last.is_some_and(|(_, last)| at <= last) {
            return false;
        }
        self.last = Some((shell, at));
        true
    }

    /// The shell held, if the view reported one.
    pub(super) fn get(&self) -> Option<ShellRect> {
        self.last.map(|(shell, _)| shell)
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

    #[test]
    fn a_report_measured_earlier_than_the_held_one_is_dropped() {
        let mut reported = ReportedShell::default();
        assert!(reported.record(shell(495.2), 1100.0));
        // Measured mid-transition, arrived last.
        assert!(!reported.record(shell(477.6), 1083.0));
        assert_eq!(reported.get(), Some(shell(495.2)));
        assert!(reported.record(shell(500.0), 1116.0));
        assert_eq!(reported.get(), Some(shell(500.0)));
    }
}
