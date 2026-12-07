//! The brightness thread's pending work, in arrival order, where the latest write wins.
//!
//! Pure: it holds jobs and never touches a screen.

use std::collections::VecDeque;

/// One thing to do on a screen, named by its [`crate::Monitor::id`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Job {
    /// Read the screen's brightness.
    Read(String),
    /// Set the screen's brightness to this raw DDC/CI value.
    Write(String, u32),
}

/// Jobs waiting for the thread.
#[derive(Debug, Default)]
pub(super) struct Queue {
    jobs: VecDeque<Job>,
}

impl Queue {
    /// Adds `job` at the back, except that a write takes the place of its screen's pending
    /// write (only the last value of a slider drag matters) and a read already pending for
    /// the same screen is not added again.
    pub(super) fn push(&mut self, job: Job) {
        let pending = self.jobs.iter_mut().find(|queued| match (&**queued, &job) {
            (Job::Write(queued, _), Job::Write(screen, _)) => queued == screen,
            (Job::Read(queued), Job::Read(screen)) => queued == screen,
            _ => false,
        });
        match pending {
            Some(pending) => *pending = job,
            None => self.jobs.push_back(job),
        }
    }

    /// Whether a write for the screen `monitor` is waiting: the reading after a write it
    /// replaces would only report a value the slider has already left.
    pub(super) fn has_write(&self, monitor: &str) -> bool {
        self.jobs
            .iter()
            .any(|job| matches!(job, Job::Write(screen, _) if screen == monitor))
    }

    /// Takes the oldest job.
    pub(super) fn pop(&mut self) -> Option<Job> {
        self.jobs.pop_front()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drain(queue: &mut Queue) -> Vec<Job> {
        std::iter::from_fn(|| queue.pop()).collect()
    }

    fn read(screen: &str) -> Job {
        Job::Read(screen.into())
    }

    fn write(screen: &str, raw: u32) -> Job {
        Job::Write(screen.into(), raw)
    }

    #[test]
    fn a_write_replaces_the_pending_write_of_its_screen() {
        let mut queue = Queue::default();
        queue.push(write("a", 10));
        queue.push(write("a", 20));
        assert_eq!(drain(&mut queue), [write("a", 20)]);
    }

    #[test]
    fn writes_of_two_screens_both_stay_in_order() {
        let mut queue = Queue::default();
        queue.push(write("a", 10));
        queue.push(write("b", 30));
        queue.push(write("a", 20));
        assert_eq!(drain(&mut queue), [write("a", 20), write("b", 30)]);
    }

    #[test]
    fn a_pending_read_is_not_doubled() {
        let mut queue = Queue::default();
        queue.push(read("a"));
        queue.push(read("b"));
        queue.push(read("a"));
        assert_eq!(drain(&mut queue), [read("a"), read("b")]);
    }

    #[test]
    fn a_read_after_a_pending_write_stays_behind_it() {
        let mut queue = Queue::default();
        queue.push(write("a", 10));
        queue.push(read("a"));
        queue.push(write("a", 20));
        assert_eq!(drain(&mut queue), [write("a", 20), read("a")]);
    }

    #[test]
    fn a_newer_write_for_the_screen_is_known_to_be_waiting() {
        let mut queue = Queue::default();
        queue.push(read("a"));
        queue.push(write("b", 30));
        assert!(!queue.has_write("a"));
        assert!(queue.has_write("b"));
        queue.push(write("a", 20));
        assert!(queue.has_write("a"));
        drain(&mut queue);
        assert!(!queue.has_write("a"));
    }

    #[test]
    fn a_popped_write_is_no_longer_replaced() {
        let mut queue = Queue::default();
        queue.push(write("a", 10));
        assert_eq!(queue.pop(), Some(write("a", 10)));
        queue.push(write("a", 20));
        assert_eq!(drain(&mut queue), [write("a", 20)]);
    }
}
