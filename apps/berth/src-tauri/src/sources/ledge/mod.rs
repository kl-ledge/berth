//! The Ledge widget's source: the sessions of the Ledge daemon, waiting ones first.
//!
//! It reads the local daemon's websocket while a tile or a bar widget of the kind is placed,
//! and opens Ledge Desktop on a session or on its window. It never writes to the daemon.

pub mod link;
pub mod model;

use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use berth_core::layout::InstanceId;
use berth_shell::Launch;
use serde_json::Value;

use self::link::{Frame, Frames, LinkError, READ_STEP, RETRY};
use self::model::{state_only, Model};
use super::{Publisher, Source};

/// The widget kind this source feeds.
const LEDGE_KIND: &str = "ledge";

/// How long the source waits before it reads the token again when WSL gave none: `wsl.exe`
/// starts the WSL VM, so it is not run every [`RETRY`].
const TOKEN_RETRY: Duration = Duration::from_secs(300);

/// Where a cycle publishes and asks whether the kind is still wanted: the publisher, or a
/// fake in tests.
trait Sink {
    /// Publishes `value` as the kind's data.
    fn publish(&self, value: Value);
    /// Whether a tile or a bar widget of the kind is placed.
    fn wanted(&self) -> bool;
}

impl Sink for Publisher {
    fn publish(&self, value: Value) {
        Publisher::publish(self, value);
    }
    fn wanted(&self) -> bool {
        Publisher::wanted(self)
    }
}

/// The Ledge source: the model of the daemon's sessions and the last state it logged.
pub struct LedgeSource {
    model: Mutex<Model>,
    /// The last state logged (`ok`, `offline`, `absent`), so a retry logs nothing new.
    state: Mutex<Option<&'static str>>,
    /// The daemon's token once read, so an `offline` retry runs no `wsl.exe` (which would
    /// start the WSL VM); dropped when the daemon refuses it. Never logged.
    token: Mutex<Option<String>>,
    /// Finds Ledge Desktop's executable; [`link::desktop_exe`] outside tests.
    exe: fn() -> Option<PathBuf>,
}

impl LedgeSource {
    /// A source with an empty model, looking for the installed Ledge Desktop.
    pub fn new() -> Self {
        Self::with_exe(link::desktop_exe)
    }

    fn with_exe(exe: fn() -> Option<PathBuf>) -> Self {
        Self {
            model: Mutex::new(Model::new()),
            state: Mutex::new(None),
            token: Mutex::new(None),
            exe,
        }
    }

    /// One attempt: without Ledge Desktop, publishes `absent`; when nothing answers on the
    /// daemon's port (`probe` fails), `offline`, before any `wsl.exe` runs: reading the token
    /// starts the WSL VM and, with it, the daemon, and the widget must never start Ledge.
    /// Once the port answers, the token is read only when none is kept (at start, after a
    /// refusal); without a token, `absent`; when the link cannot open, `offline`. Otherwise
    /// reads it, publishing the view as it changes, until the kind is no longer wanted or
    /// the link drops (then `offline`).
    ///
    /// # Returns
    ///
    /// How long to wait before the next attempt: [`TOKEN_RETRY`] when WSL gave no token,
    /// [`RETRY`] otherwise, or zero when the kind stopped being wanted.
    fn cycle<S: Sink, F: Frames>(
        &self,
        sink: &S,
        probe: impl FnOnce() -> Result<(), LinkError>,
        token: impl FnOnce() -> Result<String, LinkError>,
        connect: impl FnOnce(&str) -> Result<F, LinkError>,
    ) -> Duration {
        if (self.exe)().is_none() {
            return self.show(sink, "absent", "no Ledge Desktop");
        }
        if let Err(e) = probe() {
            return self.show(sink, "offline", &e.to_string());
        }
        let kept = lock(&self.token).clone();
        let token = match kept.map_or_else(token, Ok) {
            Ok(token) => token,
            Err(e) => {
                self.show(sink, "absent", &e.to_string());
                return TOKEN_RETRY;
            }
        };
        let opened = connect(&token);
        *lock(&self.token) = match opened {
            // The token rotated: the next attempt reads it again.
            Err(LinkError::Refused) => None,
            _ => Some(token),
        };
        let mut frames = match opened {
            Ok(frames) => frames,
            Err(e) => return self.show(sink, "offline", &e.to_string()),
        };
        let mut model = lock(&self.model);
        model.reset();
        // An unchanged snapshot after a reconnect must still replace the `offline` shown.
        let mut shown = false;
        while sink.wanted() {
            match frames.next() {
                Frame::Text(text) => {
                    let changed = model.apply(&text, &link::utc_now_rfc3339());
                    if changed || (!shown && is_snapshot(&text)) {
                        self.note("ok", "connected");
                        sink.publish(model.view());
                        shown = true;
                    }
                }
                Frame::Idle => {}
                Frame::Closed => {
                    drop(model);
                    return self.show(sink, "offline", "link dropped");
                }
            }
        }
        Duration::ZERO
    }

    /// Publishes the bare `state`, logs it with `why` if it changed, and gives the retry delay.
    fn show<S: Sink>(&self, sink: &S, state: &'static str, why: &str) -> Duration {
        self.note(state, why);
        sink.publish(state_only(state));
        RETRY
    }

    /// Logs `state` when it differs from the last one logged.
    ///
    /// # Returns
    ///
    /// Whether it logged.
    fn note(&self, state: &'static str, why: &str) -> bool {
        let mut last = lock(&self.state);
        if *last == Some(state) {
            return false;
        }
        *last = Some(state);
        crate::log::line(&format!("source ledge: {state} ({why})"));
        true
    }

    /// Runs the action `name` of a tile or of the bar menu.
    fn handle(&self, name: &str, payload: &Value) -> Result<Value, String> {
        let parameters = match name {
            "open" => link::open_args(Some(session_id(payload)?)),
            "open-app" => link::open_args(None),
            other => return Err(format!("unknown action {other}")),
        };
        let exe = (self.exe)().ok_or("Ledge Desktop is not installed")?;
        let target = Launch::Command {
            exe: exe.to_string_lossy().into_owned(),
            parameters: (!parameters.is_empty()).then_some(parameters),
        };
        berth_shell::launch(&target).map_err(|e| format!("cannot open Ledge Desktop: {e}"))?;
        Ok(Value::Null)
    }
}

/// The session id of an `open` payload, `{"id": "local:…"}`, already qualified by the
/// widget. It must stay one quoted argument: no `"`, `\` or control character.
fn session_id(payload: &Value) -> Result<&str, String> {
    payload
        .get("id")
        .and_then(Value::as_str)
        .filter(|id| {
            !id.is_empty()
                && id.len() <= 1024
                && !id.chars().any(|c| c == '"' || c == '\\' || c.is_control())
        })
        .ok_or_else(|| "open needs a session id".to_string())
}

/// Whether the daemon message `text` is a snapshot.
fn is_snapshot(text: &str) -> bool {
    serde_json::from_str::<Value>(text)
        .ok()
        .and_then(|value| value.get("type")?.as_str().map(|t| t == "snapshot"))
        .unwrap_or(false)
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Source for LedgeSource {
    fn kind(&self) -> &'static str {
        LEDGE_KIND
    }

    fn run(self: Arc<Self>, publisher: Publisher) {
        loop {
            publisher.wait_wanted();
            let delay = self.cycle(&publisher, link::probe, link::read_token, link::connect);
            let since = Instant::now();
            while publisher.wanted() && since.elapsed() < delay {
                std::thread::sleep(READ_STEP);
            }
        }
    }

    fn action(&self, _tile: InstanceId, name: &str, payload: Value) -> Result<Value, String> {
        self.handle(name, &payload)
    }

    fn bar_action(&self, name: &str, payload: Value) -> Result<Value, String> {
        self.handle(name, &payload)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::collections::VecDeque;

    use serde_json::json;

    use super::*;

    /// Records what is published; wanted for `wanted_for` checks, then not.
    struct FakeSink {
        published: RefCell<Vec<Value>>,
        wanted_for: Cell<usize>,
    }

    impl FakeSink {
        fn wanted_for(checks: usize) -> Self {
            Self {
                published: RefCell::new(Vec::new()),
                wanted_for: Cell::new(checks),
            }
        }
        fn states(&self) -> Vec<String> {
            self.published
                .borrow()
                .iter()
                .map(|v| v["state"].as_str().unwrap_or_default().to_string())
                .collect()
        }
    }

    impl Sink for FakeSink {
        fn publish(&self, value: Value) {
            self.published.borrow_mut().push(value);
        }
        fn wanted(&self) -> bool {
            let left = self.wanted_for.get();
            self.wanted_for.set(left.saturating_sub(1));
            left > 0
        }
    }

    /// Frames given in advance; closed once they run out.
    struct Script(VecDeque<Frame>);

    impl Frames for Script {
        fn next(&mut self) -> Frame {
            self.0.pop_front().unwrap_or(Frame::Closed)
        }
    }

    fn script(frames: Vec<Frame>) -> Script {
        Script(frames.into())
    }

    fn installed() -> Option<PathBuf> {
        Some(PathBuf::from(r"C:\Ledge Desktop\ledge-desktop.exe"))
    }

    fn answers() -> Result<(), LinkError> {
        Ok(())
    }

    fn token() -> Result<String, LinkError> {
        Ok("t".into())
    }

    fn unreachable_token() -> Result<String, LinkError> {
        panic!("no token is read without Ledge Desktop")
    }

    fn snapshot() -> Frame {
        Frame::Text(
            json!({"type": "snapshot", "sessions": [{"id": "nova", "name": "Nova",
                "tool": "claude", "project": "berth", "state": "idle",
                "lastActivityAt": "2026-12-19T10:00:00.000Z"}]})
            .to_string(),
        )
    }

    #[test]
    fn open_rejects_a_missing_id() {
        let source = LedgeSource::with_exe(installed);
        assert!(source.action(InstanceId(1), "open", json!({})).is_err());
        assert!(source
            .action(InstanceId(1), "open", json!({"id": ""}))
            .is_err());
        assert!(source
            .action(InstanceId(1), "open", json!({"id": 3}))
            .is_err());
        assert!(source
            .action(InstanceId(1), "open", json!({"id": "local:a\"b"}))
            .is_err());
        assert!(source.bar_action("open", json!({})).is_err());
    }

    #[test]
    fn unknown_actions_and_a_missing_exe_are_refused() {
        let source = LedgeSource::with_exe(installed);
        assert!(source.action(InstanceId(1), "answer", json!({})).is_err());
        assert!(source.bar_action("new-session", json!({})).is_err());
        let absent = LedgeSource::with_exe(|| None);
        assert!(absent.bar_action("open-app", Value::Null).is_err());
        assert!(absent
            .action(InstanceId(1), "open", json!({"id": "local:nova"}))
            .is_err());
    }

    #[test]
    fn missing_exe_is_absent_once() {
        let source = LedgeSource::with_exe(|| None);
        let sink = FakeSink::wanted_for(usize::MAX);
        for _ in 0..2 {
            let delay = source.cycle(&sink, answers, unreachable_token, |_| Ok(script(vec![])));
            assert_eq!(delay, RETRY);
        }
        assert_eq!(
            *sink.published.borrow(),
            vec![state_only("absent"), state_only("absent")]
        );
        // The state is logged already: the second cycle logged nothing, a change would.
        assert!(!source.note("absent", "again"));
        assert!(source.note("offline", "changed"));
    }

    #[test]
    fn a_missing_token_is_absent() {
        let source = LedgeSource::with_exe(installed);
        let sink = FakeSink::wanted_for(usize::MAX);
        let delay = source.cycle(
            &sink,
            answers,
            || Err(LinkError::NoWsl),
            |_| -> Result<Script, LinkError> { panic!("no link without a token") },
        );
        assert_eq!(delay, TOKEN_RETRY);
        let delay = source.cycle(
            &sink,
            answers,
            || Err(LinkError::NoToken),
            |_| -> Result<Script, LinkError> { panic!("no link without a token") },
        );
        assert_eq!(delay, TOKEN_RETRY);
        assert_eq!(sink.states(), ["absent", "absent"]);
    }

    #[test]
    fn link_drop_publishes_offline() {
        let source = LedgeSource::with_exe(installed);
        let sink = FakeSink::wanted_for(usize::MAX);
        let delay = source.cycle(&sink, answers, token, |_| -> Result<Script, LinkError> {
            Err(LinkError::Refused)
        });
        assert_eq!(delay, RETRY);
        assert_eq!(*sink.published.borrow(), vec![state_only("offline")]);
    }

    #[test]
    fn a_link_publishes_its_sessions_then_offline_when_it_drops() {
        let source = LedgeSource::with_exe(installed);
        let sink = FakeSink::wanted_for(usize::MAX);
        let delay = source.cycle(&sink, answers, token, |t| {
            assert_eq!(t, "t");
            Ok(script(vec![
                Frame::Idle,
                Frame::Text("{\"type\":\"hello\"}".into()),
                snapshot(),
                Frame::Closed,
            ]))
        });
        assert_eq!(delay, RETRY);
        assert_eq!(sink.states(), ["ok", "offline"]);
        assert_eq!(
            sink.published.borrow()[0]["sessions"][0]["id"],
            "local:nova"
        );
    }

    #[test]
    fn the_same_snapshot_after_a_reconnect_shows_ok_again() {
        let source = LedgeSource::with_exe(installed);
        let sink = FakeSink::wanted_for(usize::MAX);
        for _ in 0..2 {
            source.cycle(&sink, answers, token, |_| {
                Ok(script(vec![snapshot(), Frame::Closed]))
            });
        }
        assert_eq!(sink.states(), ["ok", "offline", "ok", "offline"]);
    }

    #[test]
    fn reading_stops_when_the_kind_is_no_longer_wanted() {
        let source = LedgeSource::with_exe(installed);
        let sink = FakeSink::wanted_for(2);
        let delay = source.cycle(&sink, answers, token, |_| {
            Ok(script(vec![
                snapshot(),
                Frame::Idle,
                Frame::Idle,
                Frame::Idle,
            ]))
        });
        assert_eq!(delay, Duration::ZERO);
        assert_eq!(sink.states(), ["ok"]);
    }

    #[test]
    fn offline_retries_reuse_the_token_read_once() {
        let source = LedgeSource::with_exe(installed);
        let sink = FakeSink::wanted_for(usize::MAX);
        let reads = Cell::new(0);
        for _ in 0..2 {
            let delay = source.cycle(
                &sink,
                answers,
                || {
                    reads.set(reads.get() + 1);
                    token()
                },
                |t| -> Result<Script, LinkError> {
                    assert_eq!(t, "t");
                    Err(LinkError::Io(std::io::ErrorKind::ConnectionRefused.into()))
                },
            );
            assert_eq!(delay, RETRY);
        }
        assert_eq!(reads.get(), 1);
        assert_eq!(sink.states(), ["offline", "offline"]);
    }

    #[test]
    fn a_refusal_reads_the_token_again() {
        let source = LedgeSource::with_exe(installed);
        let sink = FakeSink::wanted_for(usize::MAX);
        let reads = Cell::new(0);
        let read = || {
            reads.set(reads.get() + 1);
            token()
        };
        let delay = source.cycle(&sink, answers, read, |_| -> Result<Script, LinkError> {
            Err(LinkError::Refused)
        });
        assert_eq!(delay, RETRY);
        source.cycle(&sink, answers, read, |_| -> Result<Script, LinkError> {
            Err(LinkError::Refused)
        });
        assert_eq!(reads.get(), 2);
    }

    #[test]
    fn a_missing_token_waits_five_minutes() {
        let source = LedgeSource::with_exe(installed);
        let sink = FakeSink::wanted_for(usize::MAX);
        let delay = source.cycle(
            &sink,
            answers,
            || Err(LinkError::NoToken),
            |_| -> Result<Script, LinkError> { panic!("no link without a token") },
        );
        assert_eq!(delay, Duration::from_secs(300));
        assert_eq!(delay, TOKEN_RETRY);
        assert_eq!(sink.states(), ["absent"]);
    }

    #[test]
    fn a_silent_port_is_offline_without_reading_the_token() {
        let source = LedgeSource::with_exe(installed);
        let sink = FakeSink::wanted_for(usize::MAX);
        let reads = Cell::new(0);
        let read = || {
            reads.set(reads.get() + 1);
            token()
        };
        for kind in [
            std::io::ErrorKind::ConnectionRefused,
            std::io::ErrorKind::ConnectionReset,
        ] {
            let delay = source.cycle(
                &sink,
                || Err(LinkError::Io(kind.into())),
                read,
                |_| -> Result<Script, LinkError> { panic!("no link while the port is silent") },
            );
            assert_eq!(delay, RETRY);
        }
        assert_eq!(reads.get(), 0);
        assert_eq!(sink.states(), ["offline", "offline"]);
        // The port answers: the token is read, once.
        source.cycle(&sink, answers, read, |_| Ok(script(vec![snapshot()])));
        assert_eq!(reads.get(), 1);
        assert_eq!(sink.states(), ["offline", "offline", "ok", "offline"]);
    }

    #[test]
    fn the_state_is_logged_only_when_it_changes() {
        let source = LedgeSource::with_exe(installed);
        assert!(source.note("offline", "first"));
        assert!(!source.note("offline", "retry"));
        assert!(source.note("ok", "connected"));
        assert!(source.note("offline", "dropped"));
    }
}
