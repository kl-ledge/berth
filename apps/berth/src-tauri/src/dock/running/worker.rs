//! The worker that does the dock's readings, one at a time, off the event listener.
//!
//! A request only queues a [`Job`]; each turn of the worker merges every job queued so far,
//! so a burst of window changes costs one reading.

use std::sync::mpsc::{self, Receiver};
use std::sync::Mutex;
use std::time::Duration;

use tauri::{AppHandle, Manager};

use super::{pinned, read_running, RunningState};
use crate::log;

/// How long after a change of screens the running apps are read once more. Windows moves the
/// background windows of a screen that went away on its own time, and no event reports it.
/// One second is a choice, not a measurement.
const SETTLE_AFTER: Duration = Duration::from_secs(1);

/// A reading the worker is asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Job {
    /// The pinned apps' icons ([`pinned::read_pinned`]).
    Pinned,
    /// The running apps ([`super::read_running`]).
    Running,
}

/// The readings one turn of the worker does, however often each was asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct Jobs {
    pub(super) pinned: bool,
    pub(super) running: bool,
}

impl Jobs {
    /// Merges `first` with the jobs queued behind it.
    pub(super) fn coalesce(first: Job, queued: impl IntoIterator<Item = Job>) -> Jobs {
        let mut jobs = Jobs::default();
        for job in std::iter::once(first).chain(queued) {
            match job {
                Job::Pinned => jobs.pinned = true,
                Job::Running => jobs.running = true,
            }
        }
        jobs
    }
}

/// Manages the state and starts the worker, which first reads the pinned apps' icons and
/// the running apps.
pub fn start(app: &AppHandle) {
    let (jobs, queue) = mpsc::channel();
    app.manage(RunningState {
        running: Mutex::default(),
        jobs,
    });
    let handle = app.clone();
    let worker = std::thread::Builder::new()
        .name("berth-dock-running".into())
        .spawn(move || work(&handle, &queue));
    if let Err(e) = worker {
        log::line(&format!("dock: running worker not started: {e}"));
        return;
    }
    refresh_pinned(app);
    refresh(app);
}

/// Body of the worker: each turn does every reading asked for since the last one, pinned
/// icons first. Ends with the app.
fn work(app: &AppHandle, queue: &Receiver<Job>) {
    while let Ok(first) = queue.recv() {
        let jobs = Jobs::coalesce(first, queue.try_iter());
        if jobs.pinned {
            pinned::read_pinned(app);
        }
        if jobs.running {
            read_running(app);
        }
    }
}

/// Asks the worker for `job`; never waits.
fn post(app: &AppHandle, job: Job) {
    if let Some(state) = app.try_state::<RunningState>() {
        // A send fails only once the worker is gone; the job is then of no use.
        let _ = state.jobs.send(job);
    }
}

/// Asks for the running apps to be read again; returns at once. The event listener calls
/// it on each window or foreground change.
pub fn refresh(app: &AppHandle) {
    post(app, Job::Running);
}

/// The screens changed: asks for the running apps to be read now, and once more
/// [`SETTLE_AFTER`] from now; returns at once. Each change asks for its own late reading:
/// the worker merges those that queue up.
pub fn refresh_and_settle(app: &AppHandle) {
    refresh(app);
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(SETTLE_AFTER).await;
        refresh(&app);
    });
}

/// Asks for the pinned apps' icons to be read again; returns at once. Called after a pin.
pub fn refresh_pinned(app: &AppHandle) {
    post(app, Job::Pinned);
}
