//! The pure model of the Ledge widget: daemon messages in, the published value out.
//!
//! It reads only the few fields it shows from the daemon's JSON, without a copy of Ledge's
//! schema. Times stay the RFC 3339 UTC strings of the daemon, which sort as text.

use std::collections::HashMap;

use serde_json::{json, Value};

/// Most sessions the view holds.
const MAX_SESSIONS: usize = 20;
/// Most characters of a question, ellipsis included.
const MAX_QUESTION: usize = 120;

/// One session as the widget shows it.
#[derive(Debug, Clone, PartialEq)]
struct Session {
    id: String,
    name: String,
    tool: String,
    project: String,
    /// `waiting`, `working` or `idle`.
    status: &'static str,
    question: Option<String>,
    last_activity: String,
}

/// The sessions of the daemon, by daemon id, with when each wait was first seen.
#[derive(Debug)]
pub struct Model {
    sessions: HashMap<String, Session>,
    first_seen: HashMap<String, String>,
    /// Until a first event follows a snapshot (at start and after a reset), the waits of a
    /// snapshot are stamped with their last activity instead of `now`.
    fresh: bool,
}

impl Model {
    /// An empty model; its first snapshot dates the waits by their last activity.
    pub fn new() -> Self {
        Self {
            sessions: HashMap::new(),
            first_seen: HashMap::new(),
            fresh: true,
        }
    }

    /// Applies one daemon message (text JSON); `now` is RFC 3339 UTC, from the caller.
    ///
    /// # Returns
    ///
    /// Whether the view changed. Unknown or malformed messages are ignored.
    pub fn apply(&mut self, message: &str, now: &str) -> bool {
        let Ok(value) = serde_json::from_str::<Value>(message) else {
            return false;
        };
        let before = self.view();
        match value.get("type").and_then(Value::as_str) {
            Some("snapshot") => {
                let now = (!self.fresh).then_some(now);
                let mut sessions = HashMap::new();
                for raw in value
                    .get("sessions")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                {
                    if let Some(session) = read_session(raw) {
                        sessions.insert(session.id.clone(), session);
                    }
                }
                self.sessions = sessions;
                self.sync_waits(now, None);
            }
            Some("session.updated") => {
                self.fresh = false;
                let updated = value
                    .get("session")
                    .and_then(|s| s.get("id"))
                    .and_then(Value::as_str);
                match value.get("session").and_then(read_session) {
                    Some(session) => {
                        self.sessions.insert(session.id.clone(), session);
                    }
                    // A session the widget does not show (a rig seat, an exited one) drops out.
                    None => {
                        if let Some(id) = updated {
                            self.sessions.remove(id);
                        }
                    }
                }
                self.sync_waits(Some(now), updated);
            }
            Some("session.removed") => {
                self.fresh = false;
                if let Some(id) = value.get("id").and_then(Value::as_str) {
                    self.sessions.remove(id);
                }
                self.sync_waits(Some(now), None);
            }
            _ => return false,
        }
        self.view() != before
    }

    /// Forgets first-seen instants (after a reconnect a wait falls back to its last activity).
    pub fn reset(&mut self) {
        self.first_seen.clear();
        self.fresh = true;
    }

    /// The value to publish: `{"state":"ok","sessions":[…]}`, waits first, oldest first.
    pub fn view(&self) -> Value {
        let mut sessions: Vec<&Session> = self.sessions.values().collect();
        sessions.sort_by(|a, b| {
            (rank(a.status), self.since(a), &a.id).cmp(&(rank(b.status), self.since(b), &b.id))
        });
        let sessions: Vec<Value> = sessions
            .into_iter()
            .take(MAX_SESSIONS)
            .map(|s| {
                json!({
                    "id": qualified_id(&s.id),
                    "name": s.name,
                    "tool": s.tool,
                    "project": s.project,
                    "status": s.status,
                    "question": s.question,
                    "since": self.since(s),
                })
            })
            .collect();
        json!({ "state": "ok", "sessions": sessions })
    }

    /// Since when a session is in its state: a wait's first-seen instant, else its last activity.
    fn since<'a>(&'a self, session: &'a Session) -> &'a str {
        if session.status == "waiting" {
            if let Some(seen) = self.first_seen.get(&session.id) {
                return seen;
            }
        }
        &session.last_activity
    }

    /// Keeps `first_seen` to the sessions that wait now. A wait without an instant gets `now`
    /// when it is `only` (the session an event concerns) or when `only` is `None`, and its
    /// last activity otherwise; with no `now` it always gets its last activity.
    fn sync_waits(&mut self, now: Option<&str>, only: Option<&str>) {
        let sessions = &self.sessions;
        self.first_seen
            .retain(|id, _| sessions.get(id).is_some_and(|s| s.status == "waiting"));
        for s in sessions.values().filter(|s| s.status == "waiting") {
            let stamp = match now {
                Some(now) if only.is_none_or(|id| id == s.id) => now,
                _ => &s.last_activity,
            };
            self.first_seen
                .entry(s.id.clone())
                .or_insert_with(|| stamp.to_string());
        }
    }
}

/// Sort rank of a status: waits first.
fn rank(status: &str) -> u8 {
    match status {
        "waiting" => 0,
        "working" => 1,
        _ => 2,
    }
}

/// Reads a daemon session; `None` for one the widget leaves out (rig seats, archived,
/// exited, error, or without an id).
fn read_session(raw: &Value) -> Option<Session> {
    let text = |key: &str| raw.get(key).and_then(Value::as_str);
    let id = text("id")?;
    let set = |key: &str| raw.get(key).is_some_and(|v| !v.is_null());
    if set("rig") || set("archivedAt") {
        return None;
    }
    let status = match text("state")? {
        "starting" | "working" => "working",
        "waiting_input" | "waiting_permission" => "waiting",
        "idle" => "idle",
        _ => return None,
    };
    let name = text("label")
        .filter(|l| !l.is_empty())
        .or_else(|| text("name"))
        .unwrap_or(id);
    let question = if status == "waiting" {
        raw.get("pending")
            .and_then(|p| p.get("text"))
            .and_then(Value::as_str)
            .map(truncate)
    } else {
        None
    };
    Some(Session {
        id: id.to_string(),
        name: name.to_string(),
        tool: text("tool").unwrap_or_default().to_string(),
        project: text("project").unwrap_or_default().to_string(),
        status,
        question,
        last_activity: text("lastActivityAt").unwrap_or_default().to_string(),
    })
}

/// Cuts a question to [`MAX_QUESTION`] characters, ending with `…` when cut.
fn truncate(text: &str) -> String {
    if text.chars().count() <= MAX_QUESTION {
        return text.to_string();
    }
    let mut cut: String = text.chars().take(MAX_QUESTION - 1).collect();
    cut.push('…');
    cut
}

/// The id a widget sees: `local:` and the daemon id percent-encoded like `encodeURIComponent`.
pub fn qualified_id(raw: &str) -> String {
    let mut out = String::from("local:");
    for byte in raw.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// The value published when there are no sessions to show: `state` is `offline` or `absent`.
pub fn state_only(state: &str) -> Value {
    json!({ "state": state, "sessions": [] })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(id: &str, state: &str, activity: &str) -> Value {
        json!({"id": id, "name": id, "tool": "claude", "project": "berth",
               "state": state, "lastActivityAt": activity})
    }

    fn snapshot(sessions: Vec<Value>) -> String {
        json!({"type": "snapshot", "sessions": sessions}).to_string()
    }

    fn ids(model: &Model) -> Vec<String> {
        model.view()["sessions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s["id"].as_str().unwrap().to_string())
            .collect()
    }

    #[test]
    fn snapshot_maps_states() {
        let mut waiting = session("b", "waiting_permission", "2026-12-19T10:00:00Z");
        waiting["pending"] = json!({"text": "Lancer pnpm test ?"});
        let mut m = Model::new();
        assert!(m.apply(
            &snapshot(vec![
                session("a", "working", "2026-12-19T10:00:00Z"),
                waiting,
                session("c", "idle", "2026-12-19T10:00:00Z"),
                session("d", "exited", "2026-12-19T10:00:00Z"),
                session("e", "error", "2026-12-19T10:00:00Z"),
            ]),
            "2026-12-19T10:01:00Z"
        ));
        let view = m.view();
        assert_eq!(view["state"], "ok");
        let list = view["sessions"].as_array().unwrap();
        assert_eq!(list.len(), 3);
        assert_eq!(list[0]["status"], "waiting");
        assert_eq!(list[0]["question"], "Lancer pnpm test ?");
        assert_eq!(list[1]["status"], "working");
        assert_eq!(list[1]["question"], Value::Null);
        assert_eq!(list[2]["status"], "idle");
        assert_eq!(list[2]["question"], Value::Null);
    }

    #[test]
    fn label_replaces_name() {
        let mut s = session("a", "idle", "2026-12-19T10:00:00Z");
        s["label"] = json!("Ma session");
        let mut m = Model::new();
        m.apply(&snapshot(vec![s]), "2026-12-19T10:00:00Z");
        assert_eq!(m.view()["sessions"][0]["name"], "Ma session");
    }

    #[test]
    fn waits_first_oldest_first() {
        let mut m = Model::new();
        m.apply(
            &snapshot(vec![
                session("w", "working", "2026-12-19T09:00:00Z"),
                session("a", "idle", "2026-12-19T09:00:00Z"),
            ]),
            "2026-12-19T09:30:00Z",
        );
        let first = json!({"type":"session.updated",
            "session": session("x", "waiting_input", "2026-12-19T09:00:00Z")});
        let second = json!({"type":"session.updated",
            "session": session("y", "waiting_input", "2026-12-19T09:00:00Z")});
        m.apply(&second.to_string(), "2026-12-19T10:05:00Z");
        m.apply(&first.to_string(), "2026-12-19T10:00:00Z");
        assert_eq!(ids(&m), ["local:x", "local:y", "local:w", "local:a"]);
        assert_eq!(m.view()["sessions"][0]["since"], "2026-12-19T10:00:00Z");
    }

    #[test]
    fn rig_seats_are_left_out() {
        let mut s = session("dev", "waiting_input", "2026-12-19T10:00:00Z");
        s["rig"] = json!({"seat": "dev@r", "name": "r"});
        let mut m = Model::new();
        m.apply(&snapshot(vec![s]), "2026-12-19T10:00:00Z");
        assert!(ids(&m).is_empty());
    }

    #[test]
    fn archived_sessions_are_left_out() {
        let mut archived = session("old", "idle", "2026-12-19T10:00:00Z");
        archived["archivedAt"] = json!("2026-12-19T11:00:00.000Z");
        let mut live = session("new", "idle", "2026-12-19T10:00:00Z");
        live["archivedAt"] = Value::Null;
        let mut m = Model::new();
        m.apply(&snapshot(vec![archived, live]), "2026-12-19T12:00:00Z");
        assert_eq!(ids(&m), ["local:new"]);
    }

    #[test]
    fn updated_and_removed() {
        let mut m = Model::new();
        let up = |state: &str| {
            json!({"type":"session.updated","session": session("a", state, "2026-12-19T10:00:00Z")})
                .to_string()
        };
        assert!(m.apply(&up("working"), "t"));
        assert!(!m.apply(&up("working"), "t"));
        assert!(m.apply(&up("idle"), "t"));
        assert_eq!(m.view()["sessions"][0]["status"], "idle");
        assert!(m.apply(r#"{"type":"session.removed","id":"a"}"#, "t"));
        assert!(ids(&m).is_empty());
    }

    #[test]
    fn caps_at_twenty_waits_first() {
        let mut list: Vec<Value> = (0..22)
            .map(|i| session(&format!("s{i:02}"), "idle", "2026-12-19T10:00:00Z"))
            .collect();
        for i in 0..3 {
            let mut w = session(&format!("w{i}"), "waiting_input", "2026-12-19T10:00:00Z");
            w["pending"] = json!({"text": "x".repeat(2000)});
            list.push(w);
        }
        let mut m = Model::new();
        m.apply(&snapshot(list), "2026-12-19T10:00:00Z");
        let view = m.view();
        let out = view["sessions"].as_array().unwrap();
        assert_eq!(out.len(), 20);
        assert_eq!(out.iter().filter(|s| s["status"] == "waiting").count(), 3);
        let question = out[0]["question"].as_str().unwrap();
        assert!(question.chars().count() <= 120);
        assert!(question.ends_with('…'));
    }

    #[test]
    fn qualified_id_encodes_once() {
        assert_eq!(qualified_id("a:b/c d"), "local:a%3Ab%2Fc%20d");
        assert_eq!(qualified_id("nova"), "local:nova");
    }

    fn updated(s: Value) -> String {
        json!({"type": "session.updated", "session": s}).to_string()
    }

    #[test]
    fn reset_falls_back_to_last_activity() {
        let mut m = Model::new();
        m.apply(&snapshot(vec![]), "2026-12-19T09:00:00Z");
        m.apply(
            &updated(session("a", "waiting_input", "2026-12-19T09:00:00Z")),
            "2026-12-19T10:00:00Z",
        );
        assert_eq!(m.view()["sessions"][0]["since"], "2026-12-19T10:00:00Z");
        m.reset();
        assert_eq!(m.view()["sessions"][0]["since"], "2026-12-19T09:00:00Z");
    }

    #[test]
    fn first_snapshot_uses_last_activity() {
        let mut m = Model::new();
        m.apply(
            &snapshot(vec![session("a", "waiting_input", "2026-12-19T09:00:00Z")]),
            "2026-12-19T10:00:00Z",
        );
        assert_eq!(m.view()["sessions"][0]["since"], "2026-12-19T09:00:00Z");
    }

    #[test]
    fn events_do_not_restamp_snapshot_waits() {
        let mut m = Model::new();
        m.apply(&snapshot(vec![]), "2026-12-19T08:00:00Z");
        m.reset();
        m.apply(
            &snapshot(vec![session("a", "waiting_input", "2026-12-19T09:00:00Z")]),
            "2026-12-19T10:00:00Z",
        );
        m.apply(
            &updated(session("b", "working", "2026-12-19T10:01:00Z")),
            "2026-12-19T10:02:00Z",
        );
        m.apply(
            &updated(session("c", "waiting_input", "2026-12-19T10:03:00Z")),
            "2026-12-19T10:04:00Z",
        );
        let view = m.view();
        let since = |id: &str| {
            view["sessions"]
                .as_array()
                .unwrap()
                .iter()
                .find(|s| s["id"] == id)
                .unwrap()["since"]
                .clone()
        };
        assert_eq!(since("local:a"), "2026-12-19T09:00:00Z");
        assert_eq!(since("local:c"), "2026-12-19T10:04:00Z");
    }

    #[test]
    fn unknown_messages_ignored() {
        let mut m = Model::new();
        m.apply(
            &snapshot(vec![session("a", "idle", "2026-12-19T10:00:00Z")]),
            "t",
        );
        let before = m.view();
        assert!(!m.apply(r#"{"type":"usage.state","x":1}"#, "t"));
        assert!(!m.apply("not json", "t"));
        assert_eq!(m.view(), before);
    }

    #[test]
    fn state_only_has_no_sessions() {
        assert_eq!(
            state_only("offline"),
            json!({"state":"offline","sessions":[]})
        );
    }
}
