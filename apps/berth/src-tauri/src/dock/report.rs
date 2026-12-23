//! The dock view's messages whose order matters: the shell's rectangle as the view measured
//! it last ([`ReportedShell`]), and what the pointer does on the dock ([`PointerMessages`]).
//!
//! Each message is a command of its own, and async commands reach the main thread in no
//! set order: after a jump of the dock's size, a report measured mid-transition could land
//! after the final one, and the view, which sends only changes, would never send the
//! final one again; nor would it correct an app the pointer already left. The view stamps
//! each message with its document's session and a count ([`ReportStamp`]); within a session
//! a message counted before the last one taken of its kind is dropped, and a new session
//! (the view reloaded) is always heard. It does not place anything.

use serde::Deserialize;

use super::ShellRect;

/// Where a message stands among the view's stamped messages.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ReportStamp {
    /// Random id of the view's document, drawn once per load.
    pub session: String,
    /// Count of the document's stamped messages, of every kind, growing from 1.
    pub seq: u64,
}

impl ReportStamp {
    /// Whether the session is a non-empty id of at most 64 characters.
    pub fn is_valid(&self) -> bool {
        !self.session.is_empty() && self.session.len() <= 64
    }

    /// Whether a message stamped so comes after one stamped `held`: any message of another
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

/// The order of a dock's pointer messages: the app under the pointer, and the presses that
/// dismiss the preview panel. They count in one sequence, as a hover that lands after the
/// press that followed it would bring the panel back.
///
/// A bar's pointer messages, about its status pictograms, count the same way
/// ([`crate::bar::pointer_from`]).
#[derive(Debug, Default)]
pub(crate) struct PointerMessages {
    last: Option<ReportStamp>,
}

impl PointerMessages {
    /// Whether the message stamped `stamp` counts: not when it comes before the last one
    /// taken. Takes it when it does.
    pub(crate) fn take(&mut self, stamp: ReportStamp) -> bool {
        if self.last.as_ref().is_some_and(|last| !stamp.follows(last)) {
            return false;
        }
        self.last = Some(stamp);
        true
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
            ratio: 1.0,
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
    fn an_older_hover_after_a_newer_one_is_dropped() {
        let mut messages = PointerMessages::default();
        // Chrome then Notepad under the pointer; Chrome's message lands last.
        let (chrome, notepad) = (stamp("a", 1), stamp("a", 2));
        assert!(messages.take(notepad));
        assert!(!messages.take(chrome));
        assert!(messages.take(stamp("a", 3)));
    }

    #[test]
    fn an_older_hover_after_a_dismissal_is_dropped() {
        let mut messages = PointerMessages::default();
        let (hover, press) = (stamp("a", 4), stamp("a", 5));
        assert!(messages.take(press));
        assert!(!messages.take(hover));
    }

    #[test]
    fn a_reloaded_view_s_pointer_is_heard() {
        let mut messages = PointerMessages::default();
        assert!(messages.take(stamp("a", 900)));
        assert!(messages.take(stamp("b", 1)));
        assert!(!messages.take(stamp("b", 1)));
    }

    #[test]
    fn two_docks_do_not_affect_each_other() {
        let (mut first, mut second) = (PointerMessages::default(), PointerMessages::default());
        assert!(first.take(stamp("a", 9)));
        assert!(second.take(stamp("b", 2)));
        assert!(first.take(stamp("a", 10)));
        assert!(!second.take(stamp("b", 1)));
    }

    #[test]
    fn only_a_short_session_and_a_count_make_a_valid_stamp() {
        assert!(stamp("4f1c2b9e-1d2a-4c3b-9a8e-7f6d5c4b3a21", 1).is_valid());
        assert!(!stamp("", 1).is_valid());
        assert!(!stamp(&"x".repeat(65), 1).is_valid());
    }
}
