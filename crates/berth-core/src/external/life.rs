//! Decides when a widget's program starts and stops. It starts nothing itself: the app says
//! what happened and carries out the effects.

use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

/// How long a program stays after the last tile of its widget left the screen.
const LINGER: Duration = Duration::from_secs(10);

/// How long a program has to end by itself once its input is closed.
const GRACE: Duration = Duration::from_secs(3);

/// The same, when Berth quits.
const QUIT_GRACE: Duration = Duration::from_secs(1);

/// The waits after a failure; the last one serves again.
const DELAYS: [Duration; 3] = [
    Duration::from_secs(5),
    Duration::from_secs(30),
    Duration::from_secs(5 * 60),
];

/// The failure in a row after which it is not started again.
const MAX_FAILURES: usize = 5;

/// How long a program that says something runs before its failures are forgotten.
const GOOD_RUN: Duration = Duration::from_secs(60);

/// Shown after [`MAX_FAILURES`].
const GAVE_UP: &str = "Le programme de ce widget s’est arrêté.";

/// What happened. The events of a program carry the number of its start: one of a former start
/// is dropped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// A tile of the widget is on a screen.
    Wanted,
    /// No tile of it is.
    Unwanted,
    /// The person's agreement covers what it asks.
    Allowed,
    /// It no longer does.
    Forbidden,
    /// The widget's folder changed.
    FilesChanged,
    /// The program asked for runs.
    Started(u64),
    /// It wrote a line that was understood.
    Heard(u64),
    /// It is gone.
    Exited(u64),
    /// It cannot be started, or ended for a reason that another try would not change; the line
    /// says why, in French. Nothing of it runs any more.
    FailedToStart(u64, String),
    /// The person asked to start it again.
    Retry,
    /// Berth quits.
    Quit,
    /// Time went by.
    Tick,
}

/// What to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    /// Start the program under this number, then say [`Event::Started`] or
    /// [`Event::FailedToStart`]. The former one is gone.
    Start(u64),
    /// Close its input, which asks it to end; then say [`Event::Exited`] once it is gone.
    CloseInput,
    /// End it and all it started; then say [`Event::Exited`].
    Kill,
    /// Tell the views.
    Publish(State),
}

/// What the views know of a program.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum State {
    /// Nothing asks for it.
    #[default]
    Idle,
    /// It is about to run.
    Starting,
    /// It runs.
    Running,
    /// It failed, and starts again in a while.
    Waiting,
    /// It does not start again by itself.
    Stopped {
        /// Why, in French.
        message: String,
    },
}

#[derive(Debug, Default)]
enum Phase {
    #[default]
    Off,
    Starting,
    Running {
        since: Instant,
        heard: bool,
    },
    /// Asked to end, and not gone yet. `kill_at` is `None` once killed.
    Closing {
        kill_at: Option<Instant>,
    },
    Waiting {
        until: Instant,
    },
    Stopped {
        message: String,
    },
}

/// The life of one widget's program.
#[derive(Debug, Default)]
pub struct Life {
    phase: Phase,
    wanted: bool,
    allowed: bool,
    quitting: bool,
    /// When the last tile left.
    unwanted_since: Option<Instant>,
    /// The number of the last start.
    run: u64,
    /// Failures in a row.
    failures: usize,
    published: State,
}

impl Life {
    /// Takes in what happened at `now`, and returns what to do, in order.
    pub fn on(&mut self, event: Event, now: Instant) -> Vec<Effect> {
        let mut effects = Vec::new();
        match event {
            Event::Started(run)
            | Event::Heard(run)
            | Event::Exited(run)
            | Event::FailedToStart(run, _)
                if run != self.run => {}
            Event::Wanted => {
                self.wanted = true;
                self.unwanted_since = None;
            }
            Event::Unwanted => {
                self.wanted = false;
                self.unwanted_since.get_or_insert(now);
            }
            Event::Allowed => self.allowed = true,
            Event::Forbidden => {
                self.allowed = false;
                self.forget();
                effects.extend(self.kill());
            }
            Event::FilesChanged => {
                self.forget();
                effects.extend(self.close(now + GRACE));
            }
            Event::Started(_) => match self.phase {
                Phase::Starting => {
                    self.phase = Phase::Running {
                        since: now,
                        heard: false,
                    }
                }
                // Asked to end before it was there to hear it.
                Phase::Closing { kill_at: Some(_) } => effects.push(Effect::CloseInput),
                Phase::Closing { kill_at: None } => effects.push(Effect::Kill),
                _ => {}
            },
            Event::Heard(_) => {
                if let Phase::Running { heard, .. } = &mut self.phase {
                    *heard = true;
                }
            }
            Event::Exited(_) => self.exited(now),
            Event::FailedToStart(_, message) => match self.phase {
                Phase::Starting | Phase::Running { .. } => self.phase = Phase::Stopped { message },
                Phase::Closing { .. } => self.phase = Phase::Off,
                _ => {}
            },
            Event::Retry => {
                self.forget();
                // One that runs is stuck, or the person would not ask.
                if matches!(self.phase, Phase::Running { .. }) {
                    effects.extend(self.close(now + GRACE));
                }
            }
            Event::Quit => {
                self.quitting = true;
                self.forget();
                effects.extend(self.close(now + QUIT_GRACE));
            }
            Event::Tick => effects.extend(self.tick(now)),
        }
        if matches!(self.phase, Phase::Off) && self.may_run() {
            self.phase = Phase::Starting;
            self.run += 1;
            effects.push(Effect::Start(self.run));
        }
        let state = self.state();
        if state != self.published {
            self.published = state.clone();
            effects.push(Effect::Publish(state));
        }
        effects
    }

    /// When [`Event::Tick`] will change something, if nothing else happens before. Without it,
    /// time alone changes nothing.
    pub fn deadline(&self) -> Option<Instant> {
        match self.phase {
            Phase::Running { .. } => self.unwanted_since.map(|left| left + LINGER),
            Phase::Closing { kill_at } => kill_at,
            Phase::Waiting { until } => Some(until),
            Phase::Off | Phase::Starting | Phase::Stopped { .. } => None,
        }
    }

    /// Whether nothing of the program runs, nor is about to.
    pub fn is_over(&self) -> bool {
        !matches!(
            self.phase,
            Phase::Starting | Phase::Running { .. } | Phase::Closing { .. }
        )
    }

    fn may_run(&self) -> bool {
        self.wanted && self.allowed && !self.quitting
    }

    /// Forgets the failures, and the wait or the stop they led to.
    fn forget(&mut self) {
        self.failures = 0;
        if matches!(self.phase, Phase::Waiting { .. } | Phase::Stopped { .. }) {
            self.phase = Phase::Off;
        }
    }

    /// Asks the program to end before `deadline`, when there is one.
    fn close(&mut self, deadline: Instant) -> Option<Effect> {
        match &mut self.phase {
            Phase::Starting | Phase::Running { .. } => {
                self.phase = Phase::Closing {
                    kill_at: Some(deadline),
                };
                Some(Effect::CloseInput)
            }
            Phase::Closing { kill_at: Some(at) } => {
                *at = deadline.min(*at);
                None
            }
            _ => None,
        }
    }

    /// Ends the program, when there is one that was not killed yet.
    fn kill(&mut self) -> Option<Effect> {
        let alive = matches!(
            self.phase,
            Phase::Starting | Phase::Running { .. } | Phase::Closing { kill_at: Some(_) }
        );
        alive.then(|| {
            self.phase = Phase::Closing { kill_at: None };
            Effect::Kill
        })
    }

    fn exited(&mut self, now: Instant) {
        match self.phase {
            Phase::Closing { .. } => self.phase = Phase::Off,
            Phase::Starting | Phase::Running { .. } if !self.wanted => self.phase = Phase::Off,
            Phase::Running { since, heard } => {
                if heard && now.duration_since(since) >= GOOD_RUN {
                    self.failures = 0;
                }
                self.failed(now);
            }
            Phase::Starting => self.failed(now),
            Phase::Off | Phase::Waiting { .. } | Phase::Stopped { .. } => {}
        }
    }

    fn failed(&mut self, now: Instant) {
        self.failures += 1;
        self.phase = if self.failures >= MAX_FAILURES {
            Phase::Stopped {
                message: GAVE_UP.to_owned(),
            }
        } else {
            let delay = DELAYS[(self.failures - 1).min(DELAYS.len() - 1)];
            Phase::Waiting { until: now + delay }
        };
    }

    fn tick(&mut self, now: Instant) -> Option<Effect> {
        match self.phase {
            Phase::Running { .. } => {
                let left = self.unwanted_since?;
                (now.duration_since(left) >= LINGER).then(|| self.close(now + GRACE))?
            }
            Phase::Closing { kill_at: Some(at) } if now >= at => self.kill(),
            Phase::Waiting { until } if now >= until => {
                self.phase = Phase::Off;
                None
            }
            _ => None,
        }
    }

    fn state(&self) -> State {
        match &self.phase {
            // Another starts once this one is gone.
            Phase::Closing { .. } if self.may_run() => State::Starting,
            Phase::Off | Phase::Closing { .. } => State::Idle,
            Phase::Starting => State::Starting,
            Phase::Running { .. } => State::Running,
            Phase::Waiting { .. } => State::Waiting,
            Phase::Stopped { message } => State::Stopped {
                message: message.clone(),
            },
        }
    }
}

#[cfg(test)]
mod tests;
