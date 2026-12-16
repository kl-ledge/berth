//! The pure bookkeeping of the frame loop: which animations run, and since when.
//!
//! No Tauri and no clock of its own: every call is handed `now`, so the tests
//! drive time by hand.

use std::time::Instant;

/// The animations running, by key, each with the instant it started.
pub(crate) struct Timeline<F> {
    entries: Vec<(&'static str, Instant, F)>,
}

impl<F> Timeline<F> {
    /// An empty timeline.
    pub(crate) const fn new() -> Self {
        Timeline {
            entries: Vec::new(),
        }
    }

    /// Starts `step` under `key` at `now`; an animation already under that key is
    /// dropped, and the clock starts over.
    pub(crate) fn insert(&mut self, key: &'static str, now: Instant, step: F) {
        self.remove(key);
        self.entries.push((key, now, step));
    }

    /// Takes every entry out with the milliseconds elapsed since its start. The
    /// timeline is empty meanwhile, so a step may insert; each entry comes back
    /// through [`Timeline::put_back`] unless it ended; the caller gets `now - elapsed` as its
    /// start.
    pub(crate) fn take_due(&mut self, now: Instant) -> Vec<(&'static str, f64, F)> {
        std::mem::take(&mut self.entries)
            .into_iter()
            .map(|(key, start, step)| {
                let elapsed = now.saturating_duration_since(start).as_secs_f64() * 1000.0;
                (key, elapsed, step)
            })
            .collect()
    }

    /// Returns an entry that goes on, with its original `start`. Ignored when `key`
    /// was inserted again meanwhile: the newer animation wins.
    pub(crate) fn put_back(&mut self, key: &'static str, start: Instant, step: F) {
        if self.entries.iter().all(|(k, ..)| *k != key) {
            self.entries.push((key, start, step));
        }
    }

    /// Drops the animation under `key`, if any.
    pub(crate) fn remove(&mut self, key: &'static str) {
        self.entries.retain(|(k, ..)| *k != key);
    }

    /// Whether nothing runs.
    pub(crate) fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    #[test]
    fn a_second_animation_under_the_same_key_replaces_the_first() {
        let t0 = Instant::now();
        let mut line = Timeline::new();
        line.insert("a", t0, 1);
        line.insert("a", t0 + ms(50), 2);
        let due = line.take_due(t0 + ms(60));
        assert_eq!(due.len(), 1);
        let (key, elapsed, step) = &due[0];
        assert_eq!((*key, *step), ("a", 2));
        assert!((elapsed - 10.0).abs() < 1e-6);
    }

    #[test]
    fn elapsed_counts_from_each_start() {
        let t0 = Instant::now();
        let mut line = Timeline::new();
        line.insert("a", t0, ());
        line.insert("b", t0 + ms(10), ());
        let due = line.take_due(t0 + ms(30));
        let of = |k: &str| due.iter().find(|d| d.0 == k).map(|d| d.1).unwrap();
        assert!((of("a") - 30.0).abs() < 1e-6);
        assert!((of("b") - 20.0).abs() < 1e-6);
    }

    #[test]
    fn a_step_that_ends_is_not_put_back_and_the_timeline_empties() {
        let t0 = Instant::now();
        let mut line = Timeline::new();
        line.insert("a", t0, ());
        let due = line.take_due(t0 + ms(16));
        assert!(line.is_empty());
        drop(due); // the step returned false: nothing goes back
        assert!(line.is_empty());
    }

    #[test]
    fn a_key_inserted_during_its_step_wins_over_put_back() {
        let t0 = Instant::now();
        let mut line = Timeline::new();
        line.insert("a", t0, 1);
        let mut due = line.take_due(t0 + ms(16));
        let (key, elapsed, old) = due.pop().unwrap();
        let start = (t0 + ms(16)) - Duration::from_secs_f64(elapsed / 1000.0);
        line.insert("a", t0 + ms(16), 2); // the step restarted itself
        line.put_back(key, start, old);
        let due = line.take_due(t0 + ms(32));
        assert_eq!(due.len(), 1);
        assert_eq!(due[0].2, 2);
        assert!((due[0].1 - 16.0).abs() < 1e-6);
    }
}
