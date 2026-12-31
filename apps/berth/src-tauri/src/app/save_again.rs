//! Writing the settings again after Windows refused.

use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

/// The wait before the first try; it doubles after each.
const FIRST_WAIT: Duration = Duration::from_secs(1);

/// After that many, about four minutes, the next change of a setting writes them.
const TRIES: u32 = 8;

/// Calls `write` until it succeeds, or too often. `wait` waits longer and longer between two
/// tries, and returns whether another write failed meanwhile: it all starts again then.
fn until_written(mut wait: impl FnMut(Duration) -> bool, mut write: impl FnMut() -> bool) {
    let mut tried = 0;
    while tried < TRIES {
        if wait(FIRST_WAIT * 2_u32.pow(tried)) {
            tried = 0;
        } else if write() {
            return;
        } else {
            tried += 1;
        }
    }
}

/// The failures that ask for another try, whatever thread they are on.
pub struct Again {
    state: Mutex<State>,
    failed: Condvar,
}

struct State {
    /// Whether a thread is in [`Again::run`], or about to be.
    running: bool,
    /// Whether a write failed since that thread last looked.
    failed: bool,
}

impl Again {
    pub const fn new() -> Self {
        Self {
            state: Mutex::new(State {
                running: false,
                failed: false,
            }),
            failed: Condvar::new(),
        }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Says that a write failed. Returns whether the caller has to start the thread that calls
    /// [`Again::run`], or [`Again::give_up`] if it cannot.
    pub fn ask(&self) -> bool {
        let mut state = self.state();
        let running = std::mem::replace(&mut state.running, true);
        state.failed = running;
        self.failed.notify_all();
        !running
    }

    /// No thread runs after all.
    pub fn give_up(&self) {
        self.state().running = false;
    }

    /// Calls `write` until it succeeds, or failed too often since the last [`Again::ask`].
    pub fn run(&self, mut write: impl FnMut() -> bool) {
        loop {
            until_written(|wait| self.wait(wait), &mut write);
            let mut state = self.state();
            if !std::mem::take(&mut state.failed) {
                state.running = false;
                return;
            }
        }
    }

    fn wait(&self, wait: Duration) -> bool {
        let state = self.state();
        let quiet = |state: &mut State| !state.failed;
        let waited = self.failed.wait_timeout_while(state, wait, quiet);
        let mut state = waited.unwrap_or_else(PoisonError::into_inner).0;
        std::mem::take(&mut state.failed)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;

    /// The seconds waited for a disk that refuses `refusals` times, while another write fails
    /// during the waits `woken`, by their number.
    fn waits(refusals: usize, woken: &[usize]) -> Vec<u64> {
        let (mut waited, mut asked) = (Vec::new(), 0);
        until_written(
            |wait| {
                waited.push(wait.as_secs());
                woken.contains(&waited.len())
            },
            || {
                asked += 1;
                asked > refusals
            },
        );
        waited
    }

    #[test]
    fn it_tries_until_the_disk_accepts_and_not_for_ever() {
        assert_eq!(waits(0, &[]), [1]);
        assert_eq!(waits(2, &[]), [1, 2, 4]);
        assert_eq!(waits(99, &[]), [1, 2, 4, 8, 16, 32, 64, 128]);
    }

    #[test]
    fn a_new_failure_starts_the_waits_again() {
        assert_eq!(waits(3, &[3]), [1, 2, 4, 1, 2]);
        let last = [1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128];
        assert_eq!(waits(99, &[8]), last);
    }

    #[test]
    fn a_new_failure_ends_the_wait_under_way() {
        let again = Again::new();
        assert!(again.ask(), "the first starts the thread");
        std::thread::scope(|scope| {
            let waiting = scope.spawn(|| again.wait(Duration::from_secs(20)));
            std::thread::sleep(Duration::from_millis(100));
            let asked = Instant::now();
            assert!(!again.ask(), "one thread is enough");
            assert!(waiting.join().unwrap());
            assert!(asked.elapsed() < Duration::from_secs(5));
        });
    }

    #[test]
    fn a_failure_as_the_last_try_ends_is_not_forgotten() {
        let (again, mut written) = (Again::new(), 0);
        again.ask();
        again.run(|| {
            written += 1;
            if written == 1 {
                assert!(!again.ask());
            }
            true
        });
        assert_eq!(written, 2);
        assert!(again.ask(), "the thread ended");
        again.give_up();
        assert!(again.ask());
    }
}
