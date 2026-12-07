//! Rate gate for publications: at most one per `min_gap`, the last value wins.
//!
//! Pure: the caller supplies the clock, so nothing here sleeps or reads time.

use std::time::{Duration, Instant};

/// What the caller does with a publication offered to the gate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gate {
    /// Publish right now, then call [`PublishGate::fired`].
    Now,
    /// Publish after this delay, then call [`PublishGate::fired`].
    After(Duration),
    /// A delayed publication is already waiting and will carry the latest value.
    AlreadyPending,
}

/// Spaces publications at least `min_gap` apart.
#[derive(Debug)]
pub struct PublishGate {
    min_gap: Duration,
    last: Option<Instant>,
    pending: bool,
}

impl PublishGate {
    /// A gate that lets one publication through per `min_gap`.
    pub fn new(min_gap: Duration) -> PublishGate {
        PublishGate {
            min_gap,
            last: None,
            pending: false,
        }
    }

    /// Decides what to do with a publication wanted at `now`.
    pub fn offer(&mut self, now: Instant) -> Gate {
        if self.pending {
            return Gate::AlreadyPending;
        }
        let wait = self.last.map_or(Duration::ZERO, |last| {
            self.min_gap
                .saturating_sub(now.saturating_duration_since(last))
        });
        if wait.is_zero() {
            Gate::Now
        } else {
            self.pending = true;
            Gate::After(wait)
        }
    }

    /// Records that a publication went out at `now`.
    pub fn fired(&mut self, now: Instant) {
        self.last = Some(now);
        self.pending = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_offer_goes_now_then_waits_out_the_second() {
        let t0 = Instant::now();
        let mut g = PublishGate::new(Duration::from_secs(1));
        assert_eq!(g.offer(t0), Gate::Now);
        g.fired(t0);
        assert_eq!(
            g.offer(t0 + Duration::from_millis(300)),
            Gate::After(Duration::from_millis(700))
        );
        assert_eq!(
            g.offer(t0 + Duration::from_millis(500)),
            Gate::AlreadyPending
        );
        g.fired(t0 + Duration::from_secs(1));
        assert_eq!(g.offer(t0 + Duration::from_millis(2100)), Gate::Now);
    }
}
