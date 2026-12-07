//! Screen brightness over DDC/CI, read and set on a thread of its own, where the latest
//! write wins.
//!
//! A DDC/CI call blocks for tens of milliseconds, and a slider sends a value at every move:
//! requests are queued (see `queue`) and a single thread, `berth-shell-brightness`, runs
//! them one after the other, so the caller never waits and only the last value of a drag
//! reaches the screen. After each read, and after each write (the screen is read again,
//! unless a newer write for it is already waiting), it reports through `on_read`. A job
//! that panics is logged and the thread goes on. It does not convert to a percentage:
//! `berth-core` does.

mod ddc;
mod queue;

use std::any::Any;
use std::io;
use std::panic::{self, AssertUnwindSafe};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};

use queue::{Job, Queue};

use crate::log::log_line;

/// A screen's brightness as DDC/CI reports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DdcReading {
    /// The screen is gone, or does not answer DDC/CI.
    Unsupported,
    /// Raw values, in the screen's own scale.
    Raw {
        /// Lowest value the screen accepts.
        min: u32,
        /// Current value.
        current: u32,
        /// Highest value the screen accepts.
        max: u32,
    },
}

/// What the caller and the thread share.
#[derive(Default)]
struct State {
    queue: Queue,
    stop: bool,
}

/// The pending jobs and the signal that wakes the thread.
type Shared = Arc<(Mutex<State>, Condvar)>;

/// Running brightness thread; it stops when dropped.
pub struct BrightnessWorker {
    shared: Shared,
    thread: Option<JoinHandle<()>>,
}

impl BrightnessWorker {
    /// Starts the thread. `on_read` runs on it with the screen's id ([`crate::Monitor::id`])
    /// and its brightness, after each read and each write.
    ///
    /// Do not drop the worker from inside `on_read`: `Drop` joins the thread, which would
    /// then wait for itself.
    ///
    /// # Errors
    /// Fails when the thread cannot be created.
    pub fn spawn(on_read: impl Fn(String, DdcReading) + Send + 'static) -> io::Result<Self> {
        let shared = Shared::default();
        let thread = thread::Builder::new()
            .name("berth-shell-brightness".into())
            .spawn({
                let shared = Arc::clone(&shared);
                move || {
                    if let Err(payload) =
                        panic::catch_unwind(AssertUnwindSafe(|| run(&shared, &on_read)))
                    {
                        log_line(&format!(
                            "brightness: thread ended by a panic: {}",
                            panic_message(&*payload)
                        ));
                    }
                }
            })?;
        Ok(BrightnessWorker {
            shared,
            thread: Some(thread),
        })
    }

    /// Asks for the brightness of the screen `monitor`; the answer comes through `on_read`.
    /// It never blocks.
    pub fn read(&self, monitor: String) {
        self.push(Job::Read(monitor));
    }

    /// Asks to set the screen `monitor` to the raw value `raw`, replacing a value still
    /// waiting for that screen. It never blocks; a failure is logged.
    pub fn write(&self, monitor: String, raw: u32) {
        self.push(Job::Write(monitor, raw));
    }

    fn push(&self, job: Job) {
        let (state, wake) = &*self.shared;
        lock(state).queue.push(job);
        wake.notify_one();
    }
}

impl Drop for BrightnessWorker {
    /// Stops the thread after the job it is running, dropping the pending ones, and waits
    /// for it.
    fn drop(&mut self) {
        let (state, wake) = &*self.shared;
        lock(state).stop = true;
        wake.notify_one();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// The thread: waits for a job and runs it without holding the lock, until stopped. A job
/// that panics is logged, so one bad screen or callback does not end the thread.
fn run(shared: &Shared, on_read: &impl Fn(String, DdcReading)) {
    let (state, wake) = &**shared;
    loop {
        let job = {
            let mut state = lock(state);
            loop {
                if state.stop {
                    return;
                }
                if let Some(job) = state.queue.pop() {
                    break job;
                }
                state = wake.wait(state).unwrap_or_else(PoisonError::into_inner);
            }
        };
        if let Err(payload) = panic::catch_unwind(AssertUnwindSafe(|| perform(job, state, on_read)))
        {
            log_line(&format!(
                "brightness: a job panicked: {}",
                panic_message(&*payload)
            ));
        }
    }
}

/// Runs one job, then reads the screen and reports, except after a write that a newer
/// write for the same screen follows: its reading, published while the slider has moved
/// on, would pull the thumb back to a value the user has left.
fn perform(job: Job, state: &Mutex<State>, on_read: &impl Fn(String, DdcReading)) {
    let monitor = match job {
        Job::Read(monitor) => monitor,
        Job::Write(monitor, raw) => {
            ddc::write(&monitor, raw);
            if lock(state).queue.has_write(&monitor) {
                return;
            }
            monitor
        }
    };
    let reading = ddc::read(&monitor);
    on_read(monitor, reading);
}

/// The text a panic carried, when it is one.
fn panic_message(payload: &(dyn Any + Send)) -> &str {
    payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("no message")
}

/// Locks the state; a panic elsewhere while it was held leaves a queue that is still valid.
fn lock(state: &Mutex<State>) -> MutexGuard<'_, State> {
    state.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_worker_can_live_in_shared_state() {
        fn shared<T: Send + Sync>() {}
        shared::<BrightnessWorker>();
    }

    #[test]
    fn an_unknown_screen_reads_unsupported_and_the_worker_stops_when_dropped() {
        let (sender, received) = std::sync::mpsc::channel();
        let worker = BrightnessWorker::spawn(move |monitor, reading| {
            let _ = sender.send((monitor, reading));
        })
        .unwrap();
        worker.read("no such screen".into());
        let answer = received.recv_timeout(std::time::Duration::from_secs(5));
        assert_eq!(
            answer,
            Ok(("no such screen".into(), DdcReading::Unsupported))
        );
        drop(worker);
    }

    #[test]
    fn a_job_that_panics_does_not_stop_the_worker() {
        let (sender, received) = std::sync::mpsc::channel();
        let worker = BrightnessWorker::spawn(move |monitor, _| {
            assert_ne!(monitor, "panics", "a job panics");
            let _ = sender.send(monitor);
        })
        .unwrap();
        worker.read("panics".into());
        worker.read("answers".into());
        let answer = received.recv_timeout(std::time::Duration::from_secs(5));
        assert_eq!(answer, Ok("answers".into()));
    }
}
