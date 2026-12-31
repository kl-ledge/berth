use super::Effect::{CloseInput, Kill, Publish, Start};
use super::Event::{
    Allowed, Exited, FailedToStart, FilesChanged, Forbidden, Heard, Quit, Retry, Started, Tick,
    Unwanted, Wanted,
};
use super::*;

/// A life and its clock, moved by hand.
struct Bench {
    life: Life,
    now: Instant,
}

impl Bench {
    fn new() -> Self {
        Self {
            life: Life::default(),
            now: Instant::now(),
        }
    }

    /// One that runs, wanted and allowed.
    fn running() -> Self {
        let mut bench = Self::new();
        bench.on(Allowed);
        assert_eq!(bench.on(Wanted), [Start, Publish(State::Starting)]);
        assert_eq!(bench.on(Started), [Publish(State::Running)]);
        bench
    }

    fn on(&mut self, event: Event) -> Vec<Effect> {
        self.life.on(event, self.now)
    }

    /// What a tick gives `ms` later.
    fn after(&mut self, ms: u64) -> Vec<Effect> {
        self.now += Duration::from_millis(ms);
        self.on(Tick)
    }

    /// Exits, waits `seconds` for the next start, and starts.
    fn restarts_after(&mut self, seconds: u64) {
        assert_eq!(self.on(Exited), [Publish(State::Waiting)]);
        assert_eq!(self.after(seconds * 1000 - 1), []);
        assert_eq!(self.after(1), [Start, Publish(State::Starting)]);
        assert_eq!(self.on(Started), [Publish(State::Running)]);
    }

    /// Fails five times in a row.
    fn stopped() -> Self {
        let mut bench = Self::running();
        for seconds in [5, 30, 300, 300] {
            bench.restarts_after(seconds);
        }
        assert_eq!(bench.on(Exited), [Publish(stopped(GAVE_UP))]);
        bench
    }
}

fn stopped(message: &str) -> State {
    State::Stopped {
        message: message.to_owned(),
    }
}

#[test]
fn it_starts_only_when_wanted_and_allowed() {
    let mut bench = Bench::new();
    assert_eq!(bench.on(Wanted), []);
    assert_eq!(bench.after(60_000), []);
    assert_eq!(bench.on(Allowed), [Start, Publish(State::Starting)]);
    assert_eq!(bench.on(Allowed), []);
    let mut bench = Bench::new();
    assert_eq!(bench.on(Allowed), []);
    for event in [Retry, FilesChanged, Tick] {
        assert_eq!(bench.on(event), []);
    }
}

#[test]
fn it_stops_a_while_after_the_last_tile_left() {
    let mut bench = Bench::running();
    assert_eq!(bench.on(Unwanted), []);
    assert_eq!(bench.after(9_999), []);
    assert_eq!(bench.after(1), [CloseInput, Publish(State::Idle)]);
    assert_eq!(bench.after(2_999), []);
    assert_eq!(bench.after(1), [Kill]);
    assert_eq!(bench.after(1_000), []);
    assert_eq!(bench.on(Exited), []);
    assert_eq!(bench.after(600_000), []);
}

#[test]
fn a_tile_back_in_time_keeps_it() {
    let mut bench = Bench::running();
    bench.on(Unwanted);
    bench.after(9_000);
    // Said again: the wait does not start over.
    bench.on(Unwanted);
    assert_eq!(bench.on(Wanted), []);
    assert_eq!(bench.after(60_000), []);
}

#[test]
fn a_tile_back_too_late_starts_a_new_one_once_the_old_is_gone() {
    let mut bench = Bench::running();
    bench.on(Unwanted);
    bench.after(10_000);
    assert_eq!(bench.on(Wanted), [Publish(State::Starting)]);
    assert_eq!(bench.on(Exited), [Start]);
}

#[test]
fn it_gives_up_after_five_failures_in_a_row() {
    let mut bench = Bench::stopped();
    for event in [Wanted, Unwanted, Wanted, Allowed, Tick] {
        assert_eq!(bench.on(event), []);
    }
    assert_eq!(bench.after(3_600_000), []);
}

#[test]
fn a_retry_new_files_or_a_new_agreement_start_it_again() {
    for event in [Retry, FilesChanged] {
        let mut bench = Bench::stopped();
        assert_eq!(bench.on(event), [Start, Publish(State::Starting)]);
        bench.on(Started);
        // Counted from the start again.
        bench.restarts_after(5);
    }
    let mut bench = Bench::stopped();
    assert_eq!(bench.on(Forbidden), [Publish(State::Idle)]);
    assert_eq!(bench.on(Allowed), [Start, Publish(State::Starting)]);
}

#[test]
fn a_minute_of_good_running_forgets_the_failures() {
    let mut bench = Bench::running();
    bench.restarts_after(5);
    bench.on(Heard);
    bench.after(59_999);
    bench.restarts_after(30);
    bench.on(Heard);
    bench.now += Duration::from_secs(60);
    bench.restarts_after(5);
    // A minute without a word is not good running.
    bench.now += Duration::from_secs(60);
    bench.restarts_after(30);
}

#[test]
fn a_wait_ends_without_a_start_when_no_tile_is_left() {
    let mut bench = Bench::running();
    bench.on(Exited);
    assert_eq!(bench.on(Unwanted), []);
    assert_eq!(bench.after(5_000), [Publish(State::Idle)]);
    assert_eq!(bench.on(Wanted), [Start, Publish(State::Starting)]);
}

#[test]
fn an_exit_after_the_last_tile_left_is_no_failure() {
    let mut bench = Bench::running();
    bench.on(Unwanted);
    assert_eq!(bench.on(Exited), [Publish(State::Idle)]);
}

#[test]
fn a_reason_not_to_start_is_told_at_once() {
    let line = "Node.js n’est pas installé sur ce PC.";
    let mut bench = Bench::new();
    bench.on(Allowed);
    bench.on(Wanted);
    let told = bench.on(FailedToStart(line.into()));
    assert_eq!(told, [Publish(stopped(line))]);
    assert_eq!(bench.after(600_000), []);
    assert_eq!(bench.on(Retry), [Start, Publish(State::Starting)]);
}

#[test]
fn an_agreement_withdrawn_kills_at_once() {
    let mut bench = Bench::running();
    assert_eq!(bench.on(Forbidden), [Kill, Publish(State::Idle)]);
    assert_eq!(bench.on(Exited), []);

    // While it closes by itself.
    let mut bench = Bench::running();
    bench.on(FilesChanged);
    assert_eq!(bench.on(Forbidden), [Kill, Publish(State::Idle)]);

    // While it starts: it may come to life after the first kill.
    let mut bench = Bench::new();
    bench.on(Allowed);
    bench.on(Wanted);
    assert_eq!(bench.on(Forbidden), [Kill, Publish(State::Idle)]);
    assert_eq!(bench.on(Started), [Kill]);
    assert_eq!(bench.on(Exited), []);
}

#[test]
fn new_files_wait_for_the_old_program_to_be_gone() {
    let mut bench = Bench::running();
    assert_eq!(
        bench.on(FilesChanged),
        [CloseInput, Publish(State::Starting)]
    );
    assert_eq!(bench.on(FilesChanged), []);
    assert_eq!(bench.after(3_000), [Kill]);
    assert_eq!(bench.on(Exited), [Start]);

    // Changed while it started: what it runs is the old copy.
    assert_eq!(bench.on(FilesChanged), [CloseInput]);
    assert_eq!(bench.on(Started), [CloseInput]);
    assert_eq!(bench.on(Exited), [Start]);
    assert_eq!(bench.on(FilesChanged), [CloseInput]);
    assert_eq!(bench.on(FailedToStart("x".into())), [Start]);
}

#[test]
fn quitting_leaves_one_second() {
    let mut bench = Bench::running();
    assert_eq!(bench.on(Quit), [CloseInput, Publish(State::Idle)]);
    assert_eq!(bench.after(999), []);
    assert_eq!(bench.after(1), [Kill]);
    assert_eq!(bench.on(Exited), []);
    for event in [Wanted, Retry, FilesChanged, Forbidden, Allowed, Tick] {
        assert_eq!(bench.on(event), []);
    }

    // One that already had three seconds has one left.
    let mut bench = Bench::running();
    bench.on(FilesChanged);
    assert_eq!(bench.on(Quit), [Publish(State::Idle)]);
    assert_eq!(bench.after(1_000), [Kill]);
}

#[test]
fn a_state_is_written_for_the_views() {
    let written = |state| serde_json::to_value(state).unwrap();
    assert_eq!(
        written(State::Running),
        serde_json::json!({ "state": "running" })
    );
    assert_eq!(
        written(stopped("Non.")),
        serde_json::json!({ "state": "stopped", "message": "Non." })
    );
}
