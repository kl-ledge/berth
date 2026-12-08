//! Blocking work on a thread of its own, waited for up to a timeout, and a cap on how many
//! such threads one kind of work may keep running.
//!
//! A thread that outlives its timeout cannot be stopped: it finishes alone and its answer
//! is dropped. The cap keeps a slow system call from piling such threads up. This module
//! knows nothing of the work it runs.

use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

/// A fixed number of slots for work in flight, shared by every caller of one kind of work.
pub(crate) struct Slots {
    taken: AtomicUsize,
    cap: usize,
}

impl Slots {
    /// `cap` slots, all free.
    pub(crate) const fn new(cap: usize) -> Slots {
        Slots {
            taken: AtomicUsize::new(0),
            cap,
        }
    }

    /// A free slot, held until the returned guard drops (a panic unwinding through its owner
    /// included); `None` when all are taken.
    pub(crate) fn take(&'static self) -> Option<Slot> {
        self.taken
            .try_update(Ordering::AcqRel, Ordering::Acquire, |n| {
                (n < self.cap).then_some(n + 1)
            })
            .ok()
            .map(|_| Slot { slots: self })
    }

    #[cfg(test)]
    fn taken(&self) -> usize {
        self.taken.load(Ordering::Acquire)
    }
}

/// One taken slot; dropping it frees the slot.
pub(crate) struct Slot {
    slots: &'static Slots,
}

impl Drop for Slot {
    fn drop(&mut self) {
        self.slots.taken.fetch_sub(1, Ordering::AcqRel);
    }
}

/// Runs `work` on a thread named `name` and waits for its answer up to `timeout`.
///
/// # Errors
/// `work`'s error; [`io::ErrorKind::TimedOut`] past the timeout, the thread then finishing
/// alone; another error when the thread cannot start or ends without an answer (it
/// panicked).
pub(crate) fn with_timeout<T: Send + 'static>(
    name: &str,
    timeout: Duration,
    work: impl FnOnce() -> io::Result<T> + Send + 'static,
) -> io::Result<T> {
    // Room for the one answer, so a late thread's send never blocks: it ends on its own.
    let (answer, answered) = mpsc::sync_channel(1);
    thread::Builder::new().name(name.into()).spawn(move || {
        let _ = answer.send(work());
    })?;
    match answered.recv_timeout(timeout) {
        Ok(result) => result,
        Err(RecvTimeoutError::Timeout) => Err(io::Error::new(
            io::ErrorKind::TimedOut,
            format!("{name} did not answer within {} ms", timeout.as_millis()),
        )),
        Err(RecvTimeoutError::Disconnected) => {
            Err(io::Error::other(format!("{name} ended without an answer")))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn slow_work_times_out_and_finishes_alone() {
        let start = Instant::now();
        let r = with_timeout("test", Duration::from_millis(20), || {
            thread::sleep(Duration::from_millis(500));
            Ok(1)
        });
        assert_eq!(r.unwrap_err().kind(), io::ErrorKind::TimedOut);
        assert!(start.elapsed() < Duration::from_millis(400));
    }

    #[test]
    fn quick_work_gives_its_result() {
        assert_eq!(
            with_timeout("test", Duration::from_secs(1), || Ok(7)).unwrap(),
            7
        );
        let e = with_timeout::<()>("test", Duration::from_secs(1), || {
            Err(io::Error::other("x"))
        });
        assert_eq!(e.unwrap_err().to_string(), "x");
    }

    #[test]
    fn a_panicking_worker_is_an_error_and_frees_its_slot() {
        static SLOTS: Slots = Slots::new(1);
        let slot = SLOTS.take().unwrap();
        let r = with_timeout::<()>("test", Duration::from_secs(1), move || {
            let _slot = slot;
            panic!("worker panics");
        });
        assert_eq!(r.unwrap_err().kind(), io::ErrorKind::Other);
        assert_eq!(SLOTS.taken(), 0);
    }

    #[test]
    fn late_workers_hold_their_slots_until_they_end() {
        static SLOTS: Slots = Slots::new(2);
        let (release, released) = mpsc::channel::<()>();
        let released = std::sync::Arc::new(std::sync::Mutex::new(released));
        for _ in 0..2 {
            let slot = SLOTS.take().expect("a free slot");
            let released = released.clone();
            let r = with_timeout::<()>("test", Duration::from_millis(10), move || {
                let _slot = slot;
                let _ = released.lock().unwrap().recv();
                Ok(())
            });
            assert_eq!(r.unwrap_err().kind(), io::ErrorKind::TimedOut);
        }
        assert!(SLOTS.take().is_none(), "a third query while two are stuck");
        drop(release);
        let start = Instant::now();
        while SLOTS.taken() > 0 {
            assert!(
                start.elapsed() < Duration::from_secs(5),
                "slots never freed"
            );
            thread::sleep(Duration::from_millis(5));
        }
        assert!(SLOTS.take().is_some());
    }
}
