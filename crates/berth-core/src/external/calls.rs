//! The actions that wait for a program's reply.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

/// Most actions of one program that wait at once.
const MAX_WAITING: usize = 32;

/// How long a program has to reply to a tile.
const PATIENCE: Duration = Duration::from_secs(10);

/// Shown when it did not, or stopped before.
pub const NO_REPLY: &str = "Le programme n’a pas répondu.";

/// The actions under way of one widget's program; `T` is whom to answer.
#[derive(Debug)]
pub struct Calls<T> {
    /// The last number given. Never given again, not even to the next program.
    last: u64,
    /// Until when each waits.
    waiting: BTreeMap<u64, (Instant, T)>,
}

impl<T> Default for Calls<T> {
    fn default() -> Self {
        Self {
            last: 0,
            waiting: BTreeMap::new(),
        }
    }
}

impl<T> Calls<T> {
    /// Has `who` wait from `now` on, and returns the number of the action.
    ///
    /// # Errors
    ///
    /// `who`, when too many wait already.
    pub fn open(&mut self, who: T, now: Instant) -> Result<u64, T> {
        self.open_for(who, now, PATIENCE)
    }

    /// As [`Calls::open`], for a wait of `patience`.
    ///
    /// # Errors
    ///
    /// `who`, when too many wait already.
    pub fn open_for(&mut self, who: T, now: Instant, patience: Duration) -> Result<u64, T> {
        if self.waiting.len() >= MAX_WAITING {
            return Err(who);
        }
        self.last += 1;
        self.waiting.insert(self.last, (now + patience, who));
        Ok(self.last)
    }

    /// Who waits for the reply `id`; `None` for a late one, or one nobody asked for.
    pub fn close(&mut self, id: u64) -> Option<T> {
        self.waiting.remove(&id).map(|(_, who)| who)
    }

    /// Those who waited too long at `now`; they wait no more.
    pub fn late(&mut self, now: Instant) -> Vec<T> {
        let late = |(until, _): &(Instant, T)| now >= *until;
        self.take(late)
    }

    /// When the first of them will have waited too long.
    pub fn deadline(&self) -> Option<Instant> {
        self.waiting.values().map(|(until, _)| *until).min()
    }

    /// All who wait: the program stopped.
    pub fn all(&mut self) -> Vec<T> {
        self.take(|_| true)
    }

    fn take(&mut self, which: impl Fn(&(Instant, T)) -> bool) -> Vec<T> {
        let (taken, left) = std::mem::take(&mut self.waiting)
            .into_iter()
            .partition::<BTreeMap<_, _>, _>(|(_, one)| which(one));
        self.waiting = left;
        taken.into_values().map(|(_, who)| who).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn seconds(count: u64) -> Duration {
        Duration::from_secs(count)
    }

    #[test]
    fn a_reply_reaches_the_one_who_asked_once() {
        let (mut calls, now) = (Calls::default(), Instant::now());
        let first = calls.open("a", now).unwrap();
        let second = calls.open("b", now).unwrap();
        assert_ne!(first, second);
        assert_eq!(calls.close(second), Some("b"));
        assert_eq!(calls.close(second), None);
        assert_eq!(calls.close(99), None);
        assert_eq!(calls.close(first), Some("a"));
    }

    #[test]
    fn no_more_than_32_wait() {
        let (mut calls, now) = (Calls::default(), Instant::now());
        let ids: Vec<_> = (0..32).map(|n| calls.open(n, now).unwrap()).collect();
        assert_eq!(calls.open(32, now), Err(32));
        calls.close(ids[0]);
        assert!(calls.open(33, now).is_ok());
    }

    #[test]
    fn a_reply_after_ten_seconds_is_dropped() {
        let (mut calls, now) = (Calls::default(), Instant::now());
        let late = calls.open("late", now).unwrap();
        let other = calls.open("other", now + seconds(5)).unwrap();
        assert_eq!(
            calls.late(now + seconds(10) - Duration::from_millis(1)),
            [""; 0]
        );
        assert_eq!(calls.late(now + seconds(10)), ["late"]);
        assert_eq!(calls.close(late), None);
        assert_eq!(calls.close(other), Some("other"));
    }

    #[test]
    fn the_deadline_is_that_of_the_first_who_still_waits() {
        let (mut calls, now) = (Calls::default(), Instant::now());
        assert_eq!(calls.deadline(), None);
        let first = calls.open("a", now).unwrap();
        calls.open("b", now + seconds(4)).unwrap();
        assert_eq!(calls.deadline(), Some(now + seconds(10)));
        calls.close(first);
        assert_eq!(calls.deadline(), Some(now + seconds(14)));
        assert_eq!(calls.late(now + seconds(14)), ["b"]);
        assert_eq!(calls.deadline(), None);
    }

    #[test]
    fn all_are_told_when_the_program_stops() {
        let (mut calls, now) = (Calls::default(), Instant::now());
        let former = calls.open("a", now).unwrap();
        calls.open("b", now).unwrap();
        assert_eq!(calls.all(), ["a", "b"]);
        assert_eq!(calls.all(), [""; 0]);
        // A number is never given twice: the next program cannot answer for the former.
        assert!(calls.open("c", now).unwrap() > former + 1);
    }

    #[test]
    fn a_longer_wait_has_its_own_end() {
        let (mut calls, now) = (Calls::default(), Instant::now());
        calls.open_for("sign-in", now, seconds(60)).unwrap();
        calls.open("tile", now).unwrap();
        assert_eq!(calls.deadline(), Some(now + seconds(10)));
        assert_eq!(calls.late(now + seconds(10)), ["tile"]);
        assert_eq!(calls.deadline(), Some(now + seconds(60)));
        assert_eq!(calls.late(now + seconds(60)), ["sign-in"]);
    }
}
