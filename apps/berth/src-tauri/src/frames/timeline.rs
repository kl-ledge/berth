//! The pure bookkeeping of the frame loop: which animations run, and since when.
//!
//! No Tauri and no clock of its own: every call is handed `now`, so the tests
//! drive time by hand.

use std::time::Instant;

/// The animations running, by key, each with the instant it started.
pub(crate) struct Timeline<F> {
    entries: Vec<(&'static str, Instant, F)>,
    /// Whether a frame is under way: [`Timeline::take_due`] ran, [`Timeline::finish_frame`]
    /// has not.
    in_frame: bool,
    /// The keys stopped during the frame under way: they are not put back.
    stopped: Vec<&'static str>,
}

impl<F> Timeline<F> {
    /// An empty timeline.
    pub(crate) const fn new() -> Self {
        Timeline {
            entries: Vec::new(),
            in_frame: false,
            stopped: Vec::new(),
        }
    }

    /// Starts `step` under `key` at `now`; an animation already under that key is
    /// dropped, and the clock starts over.
    pub(crate) fn insert(&mut self, key: &'static str, now: Instant, step: F) {
        self.entries.retain(|(k, ..)| *k != key);
        self.stopped.retain(|k| *k != key);
        self.entries.push((key, now, step));
    }

    /// Opens a frame and takes every entry out with its start and the milliseconds
    /// elapsed since it. The timeline is empty meanwhile, so a step may insert; each
    /// entry comes back through [`Timeline::put_back`] unless it ended or was stopped.
    /// Close the frame with [`Timeline::finish_frame`].
    pub(crate) fn take_due(&mut self, now: Instant) -> Vec<(&'static str, f64, Instant, F)> {
        self.in_frame = true;
        self.stopped.clear();
        std::mem::take(&mut self.entries)
            .into_iter()
            .map(|(key, start, step)| {
                let elapsed = now.saturating_duration_since(start).as_secs_f64() * 1000.0;
                (key, elapsed, start, step)
            })
            .collect()
    }

    /// Returns an entry that goes on, with its original `start`. Ignored when `key`
    /// was inserted again or stopped meanwhile: the newer animation wins, a stop holds.
    pub(crate) fn put_back(&mut self, key: &'static str, start: Instant, step: F) {
        if self.entries.iter().all(|(k, ..)| *k != key) && !self.stopped.contains(&key) {
            self.entries.push((key, start, step));
        }
    }

    /// Drops the animation under `key`, if any; during a frame, also keeps it from being
    /// put back.
    pub(crate) fn remove(&mut self, key: &'static str) {
        self.entries.retain(|(k, ..)| *k != key);
        if self.in_frame {
            self.stopped.push(key);
        }
    }

    /// Whether the due entry under `key` was stopped, or replaced by a newer one, since
    /// [`Timeline::take_due`]: its step must not run.
    pub(crate) fn cancelled(&self, key: &'static str) -> bool {
        self.stopped.contains(&key) || self.entries.iter().any(|(k, ..)| *k == key)
    }

    /// Closes the frame [`Timeline::take_due`] opened.
    pub(crate) fn finish_frame(&mut self) {
        self.in_frame = false;
        self.stopped.clear();
    }

    /// Whether a frame is under way, the timeline then being emptied of its due entries.
    pub(crate) fn in_frame(&self) -> bool {
        self.in_frame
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
        let (key, elapsed, _, step) = &due[0];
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
        let (key, _, start, old) = due.pop().unwrap();
        line.insert("a", t0 + ms(16), 2); // the step restarted itself
        line.put_back(key, start, old);
        let due = line.take_due(t0 + ms(32));
        assert_eq!(due.len(), 1);
        assert_eq!(due[0].3, 2);
        assert!((due[0].1 - 16.0).abs() < 1e-6);
    }

    #[test]
    fn a_key_stopped_during_its_frame_is_not_put_back() {
        let t0 = Instant::now();
        let mut line = Timeline::new();
        line.insert("a", t0, 1);
        let mut due = line.take_due(t0 + ms(16));
        let (key, _, start, step) = due.pop().unwrap();
        line.remove("a"); // the step, or a message it caused, stopped itself
        line.put_back(key, start, step);
        line.finish_frame();
        assert!(line.is_empty());
    }

    #[test]
    fn the_other_due_keys_keep_running_when_one_is_stopped() {
        let t0 = Instant::now();
        let mut line = Timeline::new();
        line.insert("a", t0, 1);
        line.insert("b", t0, 2);
        let due = line.take_due(t0 + ms(16));
        assert!(line.in_frame());
        line.remove("a");
        for (key, _, start, step) in due {
            line.put_back(key, start, step);
        }
        line.finish_frame();
        assert!(!line.in_frame());
        let due = line.take_due(t0 + ms(32));
        assert_eq!(due.len(), 1);
        assert_eq!(due[0].0, "b");
    }

    #[test]
    fn a_restart_after_a_stop_in_the_same_frame_wins() {
        let t0 = Instant::now();
        let mut line = Timeline::new();
        line.insert("a", t0, 1);
        let mut due = line.take_due(t0 + ms(16));
        let (key, _, start, old) = due.pop().unwrap();
        line.remove("a");
        line.insert("a", t0 + ms(16), 2);
        line.put_back(key, start, old);
        line.finish_frame();
        assert_eq!(line.take_due(t0 + ms(20))[0].3, 2);
    }

    #[test]
    fn a_key_stopped_before_its_turn_is_not_stepped() {
        let t0 = Instant::now();
        let mut line = Timeline::new();
        line.insert("a", t0, 1);
        line.insert("b", t0, 2);
        let due = line.take_due(t0 + ms(16));
        assert!(!line.cancelled("a") && !line.cancelled("b"));
        line.remove("b"); // a's step stopped b
        assert!(!line.cancelled("a"));
        assert!(line.cancelled("b"));
        drop(due);
    }

    #[test]
    fn a_key_restarted_before_its_turn_is_not_stepped_with_the_old_step() {
        let t0 = Instant::now();
        let mut line = Timeline::new();
        line.insert("b", t0, 1);
        let _due = line.take_due(t0 + ms(16));
        line.insert("b", t0 + ms(16), 2);
        assert!(line.cancelled("b"));
    }
}
