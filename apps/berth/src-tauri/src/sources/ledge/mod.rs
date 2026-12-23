//! The Ledge widgets' source: the sessions of the Ledge daemon, waiting ones first (kind
//! `ledge`), and its OpenRig Missions board (kind `ledge-missions`, [`missions`]).
//!
//! One link serves both kinds: one probe of the port, one read of the token, one websocket,
//! open while a tile or a bar widget of either kind is placed. It opens Ledge Desktop on a
//! session, a card, the board or its window. The only message it writes to the daemon is the
//! request for the board, once per link, when the daemon can serve it and the Missions widget
//! is placed.

pub mod link;
pub mod missions;
pub mod model;

use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use berth_core::layout::{InstanceId, WidgetKind};
use berth_shell::Launch;
use serde_json::Value;

use self::link::{Frame, Frames, LinkError, READ_STEP, RETRY};
use self::missions::MISSIONS_KIND;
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

/// What the source keeps of the Missions board between messages.
#[derive(Default)]
struct Board {
    /// The value last published for `ledge-missions`.
    shown: Option<Value>,
    /// The words last logged about skipped cards, so that a board read every 15 s logs once.
    skipped: Option<String>,
    /// How many board requests went out, for their `requestId`.
    requests: u64,
}

/// The Ledge source: the model of the daemon's sessions and the last state it logged.
pub struct LedgeSource {
    model: Mutex<Model>,
    /// The last state logged (`ok`, `offline`, `absent`), so a retry logs nothing new.
    state: Mutex<Option<&'static str>>,
    /// The daemon's token once read, so an `offline` retry runs no `wsl.exe` (which would
    /// start the WSL VM); dropped when the daemon refuses it. Never logged.
    token: Mutex<Option<String>>,
    /// The Missions board as last published.
    board: Mutex<Board>,
    /// Finds Ledge Desktop's executable; [`link::desktop_exe`] outside tests.
    exe: fn() -> Option<PathBuf>,
    /// Writes a line to Berth's log; [`crate::log::line`] outside tests. It is given states,
    /// message types, counts and reasons, never a session's or a card's content.
    log: fn(&str),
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
            board: Mutex::new(Board::default()),
            exe,
            log: crate::log::line,
        }
    }

    /// One attempt: without Ledge Desktop, publishes `absent`; when nothing answers on the
    /// daemon's port (`probe` fails), `offline`, before any `wsl.exe` runs: reading the token
    /// starts the WSL VM and, with it, the daemon, and the widget must never start Ledge.
    /// Once the port answers, the token is read only when none is kept (at start, after a
    /// refusal); without a token, `absent`; when the link cannot open, `offline`. Otherwise
    /// reads it, publishing the view as it changes, until neither kind is wanted or the link
    /// drops (then `offline`). Each state goes to both kinds, `sink` (`ledge`) and `board`
    /// (`ledge-missions`).
    ///
    /// The board is asked for once the snapshot says the daemon serves it and while `board` is
    /// wanted, again each time `board` is wanted anew on the same link; a snapshot that says it
    /// does not makes `board` `outdated`. A board that comes while `board` is not wanted is not
    /// published.
    ///
    /// # Returns
    ///
    /// How long to wait before the next attempt: [`TOKEN_RETRY`] when WSL gave no token,
    /// [`RETRY`] otherwise, or zero when no kind is wanted any longer.
    fn cycle<S: Sink, B: Sink, F: Frames>(
        &self,
        sink: &S,
        board: &B,
        probe: impl FnOnce() -> Result<(), LinkError>,
        token: impl FnOnce() -> Result<String, LinkError>,
        connect: impl FnOnce(&str) -> Result<F, LinkError>,
    ) -> Duration {
        if (self.exe)().is_none() {
            return self.show(sink, board, "absent", "no Ledge Desktop");
        }
        if let Err(e) = probe() {
            return self.show(sink, board, "offline", &e.to_string());
        }
        let kept = lock(&self.token).clone();
        let token = match kept.map_or_else(token, Ok) {
            Ok(token) => token,
            Err(e) => {
                self.show(sink, board, "absent", &e.to_string());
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
            Err(e) => return self.show(sink, board, "offline", &e.to_string()),
        };
        let mut model = lock(&self.model);
        model.reset();
        // An unchanged snapshot after a reconnect must still replace the `offline` shown.
        let mut shown = false;
        // What the snapshot said of the board, and whether it was asked for on this link.
        let mut serves_board = None;
        let mut asked = false;
        while sink.wanted() || board.wanted() {
            match frames.next() {
                Frame::Text(text) => {
                    let changed = model.apply(&text, &link::utc_now_rfc3339());
                    if changed || (!shown && is_snapshot(&text)) {
                        self.note("ok", "connected");
                        sink.publish(model.view());
                        shown = true;
                    }
                    if let Ok(value) = serde_json::from_str::<Value>(&text) {
                        if let Some(serves) = missions::capability(&value) {
                            serves_board = Some(serves);
                        }
                        if let Some((view, skipped)) = missions::board(&value) {
                            if board.wanted() {
                                self.show_board(board, view);
                                self.note_skipped(skipped);
                            }
                        }
                    }
                }
                Frame::Idle => {}
                Frame::Closed => {
                    drop(model);
                    return self.show(sink, board, "offline", "link dropped");
                }
            }
            if board.wanted() {
                match serves_board {
                    Some(true) if !asked => {
                        asked = true;
                        let n = {
                            let mut kept = lock(&self.board);
                            kept.requests += 1;
                            kept.requests
                        };
                        if frames.send(&missions::request(n)) {
                            (self.log)("source ledge-missions: board asked");
                        }
                    }
                    Some(false) => self.show_board(board, missions::state_only("outdated")),
                    _ => {}
                }
            } else {
                // The boards that come meanwhile are not published, and the daemon pushes only
                // changes: the widget placed again asks again for the whole board.
                asked = false;
            }
        }
        Duration::ZERO
    }

    /// Publishes the bare `state` to both kinds, logs it with `why` if it changed, and gives
    /// the retry delay.
    fn show<S: Sink, B: Sink>(
        &self,
        sink: &S,
        board: &B,
        state: &'static str,
        why: &str,
    ) -> Duration {
        self.note(state, why);
        sink.publish(state_only(state));
        self.show_board(board, missions::state_only(state));
        RETRY
    }

    /// Publishes `view` as the board's value when it differs from the one shown, and logs its
    /// state when that changed.
    fn show_board<B: Sink>(&self, board: &B, view: Value) {
        let mut kept = lock(&self.board);
        if kept.shown.as_ref() == Some(&view) {
            return;
        }
        let state = |v: Option<&Value>| v.and_then(|v| v["state"].as_str()).map(str::to_owned);
        let before = state(kept.shown.as_ref());
        let now = state(Some(&view));
        if before != now {
            (self.log)(&format!(
                "source ledge-missions: {}",
                now.as_deref().unwrap_or("?")
            ));
        }
        board.publish(view.clone());
        kept.shown = Some(view);
    }

    /// Logs the cards a board left out, by reason, when that changed.
    fn note_skipped(&self, skipped: missions::Skipped) {
        let words = skipped.words();
        let mut kept = lock(&self.board);
        if kept.skipped != words {
            if let Some(words) = &words {
                (self.log)(&format!("source ledge-missions: {words}"));
            }
            kept.skipped = words;
        }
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
        (self.log)(&format!("source ledge: {state} ({why})"));
        true
    }

    /// Runs the action `name` of a tile or of the bar menu.
    fn handle(&self, name: &str, payload: &Value) -> Result<Value, String> {
        let parameters = match name {
            "open" => link::open_args(Some(session_id(payload)?)),
            "open-app" => link::open_args(None),
            other => return Err(format!("unknown action {other}")),
        };
        launch(self.exe, parameters)
    }
}

/// Starts Ledge Desktop, found by `exe`, with `parameters` (none when empty).
fn launch(exe: fn() -> Option<PathBuf>, parameters: String) -> Result<Value, String> {
    let exe = exe().ok_or("Ledge Desktop is not installed")?;
    let target = Launch::Command {
        exe: exe.to_string_lossy().into_owned(),
        parameters: (!parameters.is_empty()).then_some(parameters),
    };
    berth_shell::launch(&target).map_err(|e| format!("cannot open Ledge Desktop: {e}"))?;
    Ok(Value::Null)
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

/// The card id of a Missions `open` payload, `{"id": "qitem-…"}`, checked as
/// [`missions::safe_id`]: it must stay one quoted argument.
fn card_id(payload: &Value) -> Result<&str, String> {
    payload
        .get("id")
        .and_then(Value::as_str)
        .filter(|id| missions::safe_id(id))
        .ok_or_else(|| "open needs a card id".to_string())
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

    /// Reads the daemon for both kinds: `publisher` is `ledge`'s, and the run makes the one
    /// of `ledge-missions`, whose [`MissionsSource`] only handles the actions.
    fn run(self: Arc<Self>, publisher: Publisher) {
        let board = Publisher::new(
            publisher.app().clone(),
            WidgetKind::from_static(MISSIONS_KIND),
        );
        let wanted = || publisher.wanted() || board.wanted();
        loop {
            while !wanted() {
                std::thread::sleep(READ_STEP);
            }
            let delay = self.cycle(
                &publisher,
                &board,
                link::probe,
                link::read_token,
                link::connect,
            );
            let since = Instant::now();
            while wanted() && since.elapsed() < delay {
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

/// The Missions widget's actions. Its data comes from [`LedgeSource`], which holds the one
/// link to the daemon; this source reads nothing.
pub struct MissionsSource {
    /// Finds Ledge Desktop's executable; [`link::desktop_exe`] outside tests.
    exe: fn() -> Option<PathBuf>,
}

impl MissionsSource {
    /// The actions of the Missions widget, on the installed Ledge Desktop.
    pub fn new() -> Self {
        Self {
            exe: link::desktop_exe,
        }
    }

    /// Runs the action `name` of a tile or of the bar menu: `open` a card (`{"id": …}`),
    /// `open-board` (the Missions board), `open-app` (Ledge Desktop alone).
    fn handle(&self, name: &str, payload: &Value) -> Result<Value, String> {
        let parameters = match name {
            "open" => link::open_card_args(card_id(payload)?),
            "open-board" => link::open_board_args(),
            "open-app" => link::open_args(None),
            other => return Err(format!("unknown action {other}")),
        };
        launch(self.exe, parameters)
    }
}

impl Source for MissionsSource {
    fn kind(&self) -> &'static str {
        MISSIONS_KIND
    }

    /// Reads nothing: [`LedgeSource`] publishes the kind's data. Parks until Berth quits.
    fn run(self: Arc<Self>, _publisher: Publisher) {
        loop {
            std::thread::park();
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
        fn send(&mut self, text: &str) -> bool {
            SENT.with_borrow_mut(|sent| sent.push(text.to_owned()));
            true
        }
    }

    thread_local! {
        /// What the scripts sent to the daemon, on this test's thread.
        static SENT: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
        /// What the source logged, on this test's thread.
        static LOGGED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }

    fn logged_line(line: &str) {
        LOGGED.with_borrow_mut(|logged| logged.push(line.to_owned()));
    }

    /// A sink of the other kind that is never wanted.
    fn none() -> FakeSink {
        FakeSink::wanted_for(0)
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
            let delay = source.cycle(&sink, &none(), answers, unreachable_token, |_| {
                Ok(script(vec![]))
            });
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
            &none(),
            answers,
            || Err(LinkError::NoWsl),
            |_| -> Result<Script, LinkError> { panic!("no link without a token") },
        );
        assert_eq!(delay, TOKEN_RETRY);
        let delay = source.cycle(
            &sink,
            &none(),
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
        let delay = source.cycle(
            &sink,
            &none(),
            answers,
            token,
            |_| -> Result<Script, LinkError> { Err(LinkError::Refused) },
        );
        assert_eq!(delay, RETRY);
        assert_eq!(*sink.published.borrow(), vec![state_only("offline")]);
    }

    #[test]
    fn a_link_publishes_its_sessions_then_offline_when_it_drops() {
        let source = LedgeSource::with_exe(installed);
        let sink = FakeSink::wanted_for(usize::MAX);
        let delay = source.cycle(&sink, &none(), answers, token, |t| {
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
            source.cycle(&sink, &none(), answers, token, |_| {
                Ok(script(vec![snapshot(), Frame::Closed]))
            });
        }
        assert_eq!(sink.states(), ["ok", "offline", "ok", "offline"]);
    }

    #[test]
    fn reading_stops_when_the_kind_is_no_longer_wanted() {
        let source = LedgeSource::with_exe(installed);
        let sink = FakeSink::wanted_for(2);
        let delay = source.cycle(&sink, &none(), answers, token, |_| {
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
                &none(),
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
        let delay = source.cycle(
            &sink,
            &none(),
            answers,
            read,
            |_| -> Result<Script, LinkError> { Err(LinkError::Refused) },
        );
        assert_eq!(delay, RETRY);
        source.cycle(
            &sink,
            &none(),
            answers,
            read,
            |_| -> Result<Script, LinkError> { Err(LinkError::Refused) },
        );
        assert_eq!(reads.get(), 2);
    }

    #[test]
    fn a_missing_token_waits_five_minutes() {
        let source = LedgeSource::with_exe(installed);
        let sink = FakeSink::wanted_for(usize::MAX);
        let delay = source.cycle(
            &sink,
            &none(),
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
                &none(),
                || Err(LinkError::Io(kind.into())),
                read,
                |_| -> Result<Script, LinkError> { panic!("no link while the port is silent") },
            );
            assert_eq!(delay, RETRY);
        }
        assert_eq!(reads.get(), 0);
        assert_eq!(sink.states(), ["offline", "offline"]);
        // The port answers: the token is read, once.
        source.cycle(&sink, &none(), answers, read, |_| {
            Ok(script(vec![snapshot()]))
        });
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

    fn board_snapshot(serves: bool) -> Frame {
        Frame::Text(
            json!({"type": "snapshot", "sessions": [], "daemon": {"openrigBoard": serves}})
                .to_string(),
        )
    }

    fn board_changed(cards: Vec<Value>) -> Frame {
        Frame::Text(
            json!({"type": "openrig.boardChanged", "openrig": "ok", "gate": {},
                   "missions": [], "cards": cards})
            .to_string(),
        )
    }

    fn refused_card(command: &str) -> Value {
        json!({"id": "qitem-1", "column": "mine", "kind": "permission",
               "since": "2026-12-23T18:40:00.000Z", "title": "Bug de veille du panneau",
               "asks": [], "updates": 0, "holder": {"seat": "dev-rust@berth-dev"},
               "waitsOn": {"kind": "question", "text": format!("Bash : {command}")},
               "denied": {"tool": "Bash", "text": command, "at": "2026-12-23T18:40:00.000Z"}})
    }

    fn sent() -> Vec<String> {
        SENT.with_borrow_mut(std::mem::take)
    }

    #[test]
    fn the_board_is_asked_once_and_published_without_any_command() {
        let mut source = LedgeSource::with_exe(installed);
        source.log = logged_line;
        LOGGED.with_borrow_mut(Vec::clear);
        sent();
        let sink = FakeSink::wanted_for(usize::MAX);
        let board = FakeSink::wanted_for(usize::MAX);
        let command = "curl -H 'Authorization: Bearer s3cret' https://example.test";
        source.cycle(&sink, &board, answers, token, |_| {
            Ok(script(vec![
                board_snapshot(true),
                Frame::Idle,
                board_changed(vec![refused_card(command), json!({"id": "broken"})]),
                Frame::Closed,
            ]))
        });
        let requests = sent();
        assert_eq!(requests.len(), 1, "{requests:?}");
        assert!(requests[0].contains("\"openrig.board\""));
        let published = board.published.borrow();
        assert_eq!(board.states(), ["ok", "offline"]);
        assert_eq!(published[0]["cards"][0]["text"], "Bash");
        let logged = LOGGED.with_borrow(|l| l.join("\n"));
        for text in [published[0].to_string(), logged.clone()] {
            assert!(!text.contains("s3cret") && !text.contains("curl"), "{text}");
        }
        assert!(!logged.contains("Bug de veille"), "{logged}");
        assert!(
            logged.contains("1 cards skipped (unreadable 1, unsafe id 0)"),
            "{logged}"
        );
    }

    #[test]
    fn an_older_ledge_is_outdated_and_never_asked() {
        let source = LedgeSource::with_exe(installed);
        sent();
        let sink = FakeSink::wanted_for(usize::MAX);
        let board = FakeSink::wanted_for(usize::MAX);
        source.cycle(&sink, &board, answers, token, |_| {
            Ok(script(vec![
                board_snapshot(false),
                Frame::Idle,
                Frame::Closed,
            ]))
        });
        assert!(sent().is_empty());
        assert_eq!(board.states(), ["outdated", "offline"]);
        // Ledge's own widget still shows its sessions.
        assert_eq!(sink.states(), ["ok", "offline"]);
    }

    #[test]
    fn the_board_is_not_asked_nor_published_while_its_widget_is_not_placed() {
        let source = LedgeSource::with_exe(installed);
        sent();
        let sink = FakeSink::wanted_for(usize::MAX);
        let board = none();
        source.cycle(&sink, &board, answers, token, |_| {
            Ok(script(vec![
                board_snapshot(true),
                board_changed(vec![refused_card("ls")]),
                Frame::Closed,
            ]))
        });
        assert!(sent().is_empty());
        // Only the link's states reach it.
        assert_eq!(board.states(), ["offline"]);
    }

    thread_local! {
        /// Whether the missions widget is placed, for [`Placed`] and [`Steps`].
        static PLACED: Cell<bool> = const { Cell::new(false) };
    }

    /// The missions widget, placed or not as [`PLACED`] says.
    struct Placed(RefCell<Vec<Value>>);

    impl Sink for Placed {
        fn publish(&self, value: Value) {
            self.0.borrow_mut().push(value);
        }
        fn wanted(&self) -> bool {
            PLACED.get()
        }
    }

    /// Frames given in advance, each one after placing or removing the widget when it says so.
    struct Steps(VecDeque<(Option<bool>, Frame)>);

    impl Frames for Steps {
        fn next(&mut self) -> Frame {
            let Some((placed, frame)) = self.0.pop_front() else {
                return Frame::Closed;
            };
            if let Some(placed) = placed {
                PLACED.set(placed);
            }
            frame
        }
        fn send(&mut self, text: &str) -> bool {
            SENT.with_borrow_mut(|sent| sent.push(text.to_owned()));
            true
        }
    }

    #[test]
    fn the_board_is_asked_again_when_its_widget_is_placed_again_on_an_open_link() {
        let source = LedgeSource::with_exe(installed);
        sent();
        PLACED.set(true);
        // Ledge's own widget keeps the link open throughout.
        let sink = FakeSink::wanted_for(usize::MAX);
        let board = Placed(RefCell::new(Vec::new()));
        source.cycle(&sink, &board, answers, token, |_| {
            Ok(Steps(
                vec![
                    (None, board_snapshot(true)),
                    (None, board_changed(vec![refused_card("ls")])),
                    // Removed: the card is answered meanwhile, and that board is not published.
                    (Some(false), Frame::Idle),
                    (None, board_changed(vec![])),
                    // Placed again: the board is asked for again, and its answer is published.
                    (Some(true), Frame::Idle),
                    (None, board_changed(vec![])),
                    (None, Frame::Closed),
                ]
                .into(),
            ))
        });
        let requests = sent();
        assert_eq!(requests.len(), 2, "{requests:?}");
        assert!(requests.iter().all(|r| r.contains("\"openrig.board\"")));
        let published = board.0.borrow();
        let states: Vec<_> = published.iter().map(|v| v["state"].clone()).collect();
        assert_eq!(states, [json!("ok"), json!("ok"), json!("offline")]);
        assert_eq!(published[0]["counts"]["mine"], 1);
        assert_eq!(published[1]["counts"]["mine"], 0);
        assert_eq!(published[1]["cards"], json!([]));
    }

    #[test]
    fn the_missions_widget_alone_keeps_the_link_open() {
        let source = LedgeSource::with_exe(installed);
        sent();
        let board = FakeSink::wanted_for(usize::MAX);
        source.cycle(&none(), &board, answers, token, |_| {
            Ok(script(vec![
                board_snapshot(true),
                board_changed(vec![]),
                Frame::Closed,
            ]))
        });
        assert_eq!(sent().len(), 1);
        assert_eq!(board.states(), ["ok", "offline"]);
    }

    #[test]
    fn absent_reaches_both_kinds() {
        let source = LedgeSource::with_exe(|| None);
        let sink = FakeSink::wanted_for(usize::MAX);
        let board = FakeSink::wanted_for(usize::MAX);
        source.cycle(&sink, &board, answers, unreachable_token, |_| {
            Ok(script(vec![]))
        });
        assert_eq!(sink.states(), ["absent"]);
        assert_eq!(
            *board.published.borrow(),
            vec![missions::state_only("absent")]
        );
    }

    #[test]
    fn missions_actions_check_the_card_id() {
        let source = MissionsSource { exe: installed };
        for payload in [
            json!({}),
            json!({"id": ""}),
            json!({"id": "a\"b"}),
            json!({"id": "x".repeat(201)}),
        ] {
            assert!(source.action(InstanceId(1), "open", payload).is_err());
        }
        assert!(source.bar_action("answer", json!({})).is_err());
        let absent = MissionsSource { exe: || None };
        assert!(absent.bar_action("open-board", Value::Null).is_err());
        assert!(absent
            .action(InstanceId(1), "open", json!({"id": "qitem-1"}))
            .is_err());
    }
}
