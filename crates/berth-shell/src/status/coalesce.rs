//! When to read the status and whether to report it. Pure: time is passed in.
//!
//! It does not read anything itself; the caller hands it the reading when a read is due.

use std::time::{Duration, Instant};

use super::{SystemStatus, SETTLE};

/// Groups notices into one read and drops reads that equal the last one reported.
#[derive(Debug, Default)]
pub(super) struct Coalescer {
    last: Option<SystemStatus>,
    due: Option<Instant>,
}

impl Coalescer {
    /// A notice arrived at `now`: a read is due [`SETTLE`] later. Notices inside that window
    /// join it; they do not push it back, so a held key still reports every 150 ms.
    pub(super) fn notice(&mut self, now: Instant) {
        self.due.get_or_insert(now + SETTLE);
    }

    /// A read is due at `now`, without the pause (the first one).
    pub(super) fn notice_now(&mut self, now: Instant) {
        self.due = Some(now);
    }

    /// How long from `now` until the read; `None` when none is planned.
    pub(super) fn next_wait(&self, now: Instant) -> Option<Duration> {
        self.due.map(|at| at.saturating_duration_since(now))
    }

    /// Runs `read` if a read is due at `now`; returns its result only when it differs from
    /// what was last returned.
    pub(super) fn settle(
        &mut self,
        now: Instant,
        read: impl FnOnce() -> SystemStatus,
    ) -> Option<SystemStatus> {
        if self.due? > now {
            return None;
        }
        self.due = None;
        let status = read();
        if self.last.as_ref() == Some(&status) {
            return None;
        }
        self.last = Some(status.clone());
        Some(status)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::status::Network;

    fn status(volume: u8) -> SystemStatus {
        SystemStatus {
            volume: Some((volume, false)),
            network: Network::Wired,
            battery: None,
            outputs: Vec::new(),
            bluetooth: None,
            dark_mode: None,
            dnd: None,
            accent: None,
        }
    }

    #[test]
    fn identical_status_is_not_reported_twice() {
        let t0 = Instant::now();
        let mut c = Coalescer::default();
        c.notice_now(t0);
        assert_eq!(c.settle(t0, || status(30)), Some(status(30)));
        c.notice(t0);
        assert_eq!(c.settle(t0 + SETTLE, || status(30)), None);
        c.notice(t0 + SETTLE);
        assert_eq!(c.settle(t0 + SETTLE * 2, || status(32)), Some(status(32)));
    }

    #[test]
    fn a_burst_is_one_read_after_the_pause() {
        let t0 = Instant::now();
        let ms = Duration::from_millis;
        let mut c = Coalescer::default();
        c.notice(t0);
        c.notice(t0 + ms(40));
        c.notice(t0 + ms(100));
        assert_eq!(c.settle(t0 + ms(149), || status(1)), None);
        assert_eq!(c.next_wait(t0 + ms(100)), Some(ms(50)));
        assert_eq!(c.settle(t0 + ms(150), || status(2)), Some(status(2)));
        assert_eq!(c.next_wait(t0 + ms(150)), None);
    }

    #[test]
    fn nothing_is_read_without_a_notice() {
        let mut c = Coalescer::default();
        let mut reads = 0;
        let out = c.settle(Instant::now(), || {
            reads += 1;
            status(1)
        });
        assert_eq!((out, reads), (None, 0));
    }
}
