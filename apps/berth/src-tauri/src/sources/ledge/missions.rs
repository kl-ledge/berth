//! The pure model of the Missions widget (`ledge-missions`): the daemon's `openrig.boardChanged`
//! in, the published value out (spec `docs/superpowers/specs/2026-12-23-missions-widget-design.md`).
//!
//! The value is a view, not a log: the cards that wait on the person, then the waiting and running
//! ones, cut and counted. A permission card never carries its command (decision M6 of
//! 2026-12-23): only the tool, and only when the wait is the refusal itself.

use serde_json::{json, Map, Value};

/// The widget kind this model feeds.
pub const MISSIONS_KIND: &str = "ledge-missions";
/// Most `mine` cards published: the bar menu shows that many.
const MAX_MINE: usize = 8;
/// Most `waiting` and `running` cards published, together.
const MAX_OTHERS: usize = 12;
/// Most characters of a title or a secondary line, ellipsis included.
const MAX_TEXT: usize = 120;
/// Most characters of a card id Ledge Desktop opens (`parseTarget`, `kind: "card"`).
const MAX_ID: usize = 200;
/// Most characters of a title the daemon sends (`BoardCardSchema.title`).
const MAX_TITLE_IN: usize = 300;

/// The board's columns, in the order the widget lists them.
const COLUMNS: [&str; 4] = ["mine", "waiting", "running", "delivered"];
/// The card kinds Ledge's board knows (`BoardKindSchema`); a card of another kind is not read.
const KINDS: [&str; 11] = [
    "question",
    "permission",
    "team_choice",
    "blocked",
    "held",
    "stalled",
    "unclaimed",
    "working",
    "delivered",
    "denied",
    "canceled",
];

/// Whether the daemon message `value` is a snapshot, and then whether it can serve the board.
///
/// # Returns
///
/// `Some(true)` for a `snapshot` whose `daemon.openrigBoard` is `true`, `Some(false)` for any
/// other snapshot (an older Ledge), `None` for another message.
pub fn capability(value: &Value) -> Option<bool> {
    if value.get("type").and_then(Value::as_str) != Some("snapshot") {
        return None;
    }
    Some(
        value
            .get("daemon")
            .and_then(|daemon| daemon.get("openrigBoard"))
            .and_then(Value::as_bool)
            == Some(true),
    )
}

/// The request for the board, the one message Berth writes to the daemon.
pub fn request(n: u64) -> String {
    json!({ "type": "openrig.board", "requestId": format!("berth-{n}") }).to_string()
}

/// The cards of a board left out of the value, by reason, for the log.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Skipped {
    /// Cards that do not have the board card's shape, or have a kind Berth does not know.
    pub unreadable: usize,
    /// Read cards whose id Ledge Desktop could not be sent: empty, too long, or with `"`, `\`
    /// or a control character.
    pub unsafe_id: usize,
}

impl Skipped {
    /// The log's words for these counts, or `None` when no card was left out. Never a card's content.
    pub fn words(self) -> Option<String> {
        if self.unreadable == 0 && self.unsafe_id == 0 {
            return None;
        }
        Some(format!(
            "{} cards skipped (unreadable {}, unsafe id {})",
            self.unreadable + self.unsafe_id,
            self.unreadable,
            self.unsafe_id
        ))
    }
}

/// One card as the widget shows it.
#[derive(Debug, Clone, PartialEq)]
struct Card {
    id: String,
    column: &'static str,
    kind: &'static str,
    title: String,
    seat: Option<String>,
    since: String,
    text: Option<String>,
    news: bool,
}

/// Reads a daemon `openrig.boardChanged`.
///
/// # Returns
///
/// `None` for another message; otherwise the value to publish and the cards left out.
pub fn board(value: &Value) -> Option<(Value, Skipped)> {
    if value.get("type").and_then(Value::as_str) != Some("openrig.boardChanged") {
        return None;
    }
    let state = match value.get("openrig").and_then(Value::as_str) {
        Some("ok") => "ok",
        Some("absent" | "stopped") => "stopped",
        // Ledge reads an unknown value as `unreachable` (`.catch`), so does Berth.
        _ => "unreachable",
    };
    if state != "ok" {
        return Some((state_only(state), Skipped::default()));
    }
    let partial = value.get("partial").and_then(Value::as_bool) == Some(true)
        || value
            .get("error")
            .and_then(Value::as_str)
            .is_some_and(|e| !e.is_empty());
    let mut skipped = Skipped::default();
    let mut counts = [0usize; 4];
    let mut cards = Vec::new();
    for raw in value
        .get("cards")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let Some(card) = read_card(raw) else {
            skipped.unreadable += 1;
            continue;
        };
        if let Some(at) = COLUMNS.iter().position(|c| *c == card.column) {
            counts[at] += 1;
        }
        if card.column == "delivered" {
            continue;
        }
        if !safe_id(&card.id) {
            skipped.unsafe_id += 1;
            continue;
        }
        cards.push(card);
    }
    cards.sort_by(|a, b| (rank(a.column), &a.since, &a.id).cmp(&(rank(b.column), &b.since, &b.id)));
    let mine = cards.iter().filter(|c| c.column == "mine").take(MAX_MINE);
    let others = cards.iter().filter(|c| c.column != "mine").take(MAX_OTHERS);
    let cards: Vec<Value> = mine.chain(others).map(card_value).collect();
    let value = json!({
        "state": "ok",
        "partial": partial,
        "counts": {
            "mine": counts[0],
            "waiting": counts[1],
            "running": counts[2],
            "delivered": counts[3],
        },
        "cards": cards,
    });
    Some((value, skipped))
}

/// The value published when there is no board to show: `state` is `absent`, `offline`,
/// `outdated`, `stopped` or `unreachable`.
pub fn state_only(state: &str) -> Value {
    json!({
        "state": state,
        "partial": false,
        "counts": { "mine": 0, "waiting": 0, "running": 0, "delivered": 0 },
        "cards": [],
    })
}

/// Sort rank of a published column.
fn rank(column: &str) -> usize {
    COLUMNS
        .iter()
        .position(|c| *c == column)
        .unwrap_or(COLUMNS.len())
}

fn card_value(card: &Card) -> Value {
    json!({
        "id": card.id,
        "column": card.column,
        "kind": card.kind,
        "title": card.title,
        "seat": card.seat,
        "since": card.since,
        "text": card.text,
        "news": card.news,
    })
}

/// Whether Ledge Desktop can be sent `id` as one quoted argument (`--open`, `kind: "card"`).
pub fn safe_id(id: &str) -> bool {
    !id.is_empty()
        && id.chars().count() <= MAX_ID
        && !id.chars().any(|c| c == '"' || c == '\\' || c.is_control())
}

/// Reads one board card, as Ledge's `BoardCardSchema` would: `None` for a card that lacks a
/// field it requires, has one of the wrong type, or has a column or a kind it does not know.
/// Only the fields the widget shows are kept, and a permission's `waitsOn.text` is never read.
fn read_card(raw: &Value) -> Option<Card> {
    let card = raw.as_object()?;
    let text = |key: &str| card.get(key).and_then(Value::as_str);
    let id = text("id")?;
    let column = COLUMNS.into_iter().find(|c| Some(*c) == text("column"))?;
    let kind = KINDS.into_iter().find(|k| Some(*k) == text("kind"))?;
    let since = text("since")?;
    let title = text("title").filter(|t| t.chars().count() <= MAX_TITLE_IN)?;
    let asks_ok = card
        .get("asks")
        .and_then(Value::as_array)
        .is_some_and(|asks| asks.iter().all(Value::is_string));
    let updates_ok = card.get("updates").and_then(Value::as_u64).is_some();
    if !asks_ok || !updates_ok {
        return None;
    }
    let waits_on = optional_object(card, "waitsOn")?;
    if let Some(w) = waits_on {
        let known = ["question", "row", "wake", "nobody"];
        let wait_kind = w.get("kind").and_then(Value::as_str);
        if !wait_kind.is_some_and(|k| known.contains(&k))
            || !w.get("text").is_some_and(Value::is_string)
            || !optional_string(w, "qitemId")
        {
            return None;
        }
    }
    let holder = optional_object(card, "holder")?;
    let seat = match holder {
        Some(h) => Some(h.get("seat").and_then(Value::as_str)?),
        None => None,
    };
    let denied = optional_object(card, "denied")?;
    let denied_tool = match denied {
        Some(d) => {
            if !d.get("text").is_some_and(Value::is_string)
                || !d.get("at").is_some_and(Value::is_string)
            {
                return None;
            }
            Some(d.get("tool").and_then(Value::as_str)?)
        }
        None => None,
    };
    let line = match (column, kind) {
        // M6: the tool alone, and only when the wait is the refusal itself (no seat's own ask,
        // `openrigRowState.ts:92-93`). `waitsOn.text` holds the command: never read here.
        ("mine", "permission") => {
            let own_ask = waits_on.is_some_and(|w| w.get("qitemId").is_some());
            denied_tool.filter(|_| !own_ask).map(str::to_string)
        }
        ("mine", _) => waits_on
            .and_then(|w| w.get("text"))
            .and_then(Value::as_str)
            .map(str::to_string),
        ("running", _) => text("fact").map(str::to_string),
        _ => None,
    };
    Some(Card {
        id: id.to_string(),
        column,
        kind,
        title: cut(title),
        seat: seat.map(|s| s.split('@').next().unwrap_or(s).to_string()),
        since: since.to_string(),
        text: line.filter(|l| !l.is_empty()).as_deref().map(cut),
        news: card.get("news").is_some_and(Value::is_object),
    })
}

/// The object at `key`: `Some(None)` when absent, `None` when present but not an object.
fn optional_object<'a>(
    card: &'a Map<String, Value>,
    key: &str,
) -> Option<Option<&'a Map<String, Value>>> {
    match card.get(key) {
        None => Some(None),
        Some(value) => value.as_object().map(Some),
    }
}

/// Whether `key` is absent or a string.
fn optional_string(object: &Map<String, Value>, key: &str) -> bool {
    object.get(key).is_none_or(Value::is_string)
}

/// Cuts `text` to [`MAX_TEXT`] characters, ending with `…` when cut.
fn cut(text: &str) -> String {
    if text.chars().count() <= MAX_TEXT {
        return text.to_string();
    }
    let mut cut: String = text.chars().take(MAX_TEXT - 1).collect();
    cut.push('…');
    cut
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A card as the daemon sends it.
    fn card(id: &str, column: &str, kind: &str, since: &str) -> Value {
        json!({"id": id, "column": column, "kind": kind, "since": since,
               "title": format!("Mission {id}"), "asks": [], "updates": 0})
    }

    fn with(mut card: Value, key: &str, value: Value) -> Value {
        card[key] = value;
        card
    }

    fn changed(cards: Vec<Value>) -> Value {
        json!({"type": "openrig.boardChanged", "openrig": "ok", "gate": {}, "missions": [],
               "cards": cards})
    }

    fn view(cards: Vec<Value>) -> Value {
        board(&changed(cards)).expect("a board").0
    }

    fn ids(value: &Value) -> Vec<&str> {
        value["cards"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["id"].as_str().unwrap())
            .collect()
    }

    /// A permission card that waits on the refusal itself: `waitsOn.text` is `<tool> : <action>`.
    fn refused(id: &str, command: &str) -> Value {
        let c = card(id, "mine", "permission", "2026-12-23T18:40:00.000Z");
        let c = with(c, "title", json!("Bug de veille du panneau"));
        let c = with(c, "holder", json!({"seat": "dev-rust@berth-dev"}));
        let c = with(
            c,
            "waitsOn",
            json!({"kind": "question", "text": format!("Bash : {command}")}),
        );
        with(
            c,
            "denied",
            json!({"tool": "Bash", "text": command, "reason": "auto mode",
                   "at": "2026-12-23T18:40:00.000Z"}),
        )
    }

    #[test]
    fn a_permission_publishes_its_tool_and_never_its_command() {
        let command = "curl -H 'Authorization: Bearer s3cret' https://example.test";
        let (value, _) = board(&changed(vec![refused("q1", command)])).unwrap();
        let published = value.to_string();
        assert!(!published.contains("s3cret"), "{published}");
        assert!(!published.contains("curl"), "{published}");
        assert_eq!(value["cards"][0]["text"], "Bash");
        // The title is the mission's own, not filtered.
        assert_eq!(value["cards"][0]["title"], "Bug de veille du panneau");
        assert_eq!(value["cards"][0]["seat"], "dev-rust");
    }

    #[test]
    fn a_permission_the_seat_asked_for_shows_no_tool_even_with_an_older_refusal() {
        // C1: the seat's own ask leads; the refusal is an older one, on another tool.
        let mut c = refused("q1", "rm -rf build");
        c["waitsOn"] = json!({"kind": "row", "text": "Autoriser git push ?", "qitemId": "qitem-2"});
        let value = view(vec![c]);
        assert_eq!(value["cards"][0]["text"], Value::Null);
        assert!(!value.to_string().contains("git push"));
        assert!(!value.to_string().contains("rm -rf"));
    }

    #[test]
    fn a_permission_without_refusal_shows_no_tool() {
        let c = card("q1", "mine", "permission", "2026-12-23T18:40:00.000Z");
        let c = with(
            c,
            "waitsOn",
            json!({"kind": "question", "text": "input: password?"}),
        );
        let value = view(vec![c]);
        assert_eq!(value["cards"][0]["text"], Value::Null);
        assert!(!value.to_string().contains("password"));
    }

    #[test]
    fn each_column_has_its_secondary_line() {
        let question = with(
            card("a", "mine", "question", "2026-12-23T10:00:00.000Z"),
            "waitsOn",
            json!({"kind": "question", "text": "Option A ou B ?"}),
        );
        let waiting = with(
            card("b", "waiting", "unclaimed", "2026-12-23T10:00:00.000Z"),
            "waitsOn",
            json!({"kind": "nobody", "text": "personne"}),
        );
        let running = with(
            card("c", "running", "working", "2026-12-23T10:00:00.000Z"),
            "fact",
            json!("Tests verts"),
        );
        let value = view(vec![question, waiting, running]);
        let texts: Vec<&Value> = value["cards"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| &c["text"])
            .collect();
        assert_eq!(
            texts,
            [
                &json!("Option A ou B ?"),
                &Value::Null,
                &json!("Tests verts")
            ]
        );
    }

    #[test]
    fn cards_sort_by_column_then_oldest_then_id() {
        let value = view(vec![
            card("r1", "running", "working", "2026-12-23T08:00:00.000Z"),
            card("w1", "waiting", "blocked", "2026-12-23T09:00:00.000Z"),
            card("m2", "mine", "question", "2026-12-23T10:00:00.000Z"),
            card("m1", "mine", "question", "2026-12-23T10:00:00.000Z"),
            card("m0", "mine", "question", "2026-12-23T07:00:00.000Z"),
            card("d1", "delivered", "delivered", "2026-12-23T06:00:00.000Z"),
        ]);
        assert_eq!(ids(&value), ["m0", "m1", "m2", "w1", "r1"]);
    }

    #[test]
    fn counts_take_every_read_card_and_the_list_is_bounded() {
        let mut cards = Vec::new();
        for i in 0..10 {
            cards.push(card(
                &format!("m{i:02}"),
                "mine",
                "question",
                "2026-12-23T10:00:00.000Z",
            ));
        }
        for i in 0..9 {
            cards.push(card(
                &format!("w{i:02}"),
                "waiting",
                "held",
                "2026-12-23T10:00:00.000Z",
            ));
            cards.push(card(
                &format!("r{i:02}"),
                "running",
                "working",
                "2026-12-23T10:00:00.000Z",
            ));
        }
        cards.push(card(
            "d",
            "delivered",
            "canceled",
            "2026-12-23T10:00:00.000Z",
        ));
        let value = view(cards);
        assert_eq!(
            value["counts"],
            json!({"mine": 10, "waiting": 9, "running": 9, "delivered": 1})
        );
        let listed = ids(&value);
        assert_eq!(listed.len(), 8 + 12);
        assert_eq!(listed.iter().filter(|id| id.starts_with('m')).count(), 8);
        assert_eq!(listed.iter().filter(|id| id.starts_with('w')).count(), 9);
        assert_eq!(listed.iter().filter(|id| id.starts_with('r')).count(), 3);
        assert!(!listed.contains(&"d"));
    }

    #[test]
    fn titles_and_lines_are_cut_at_120_characters() {
        let long = "é".repeat(200);
        let c = with(card("a", "running", "working", "x"), "title", json!(long));
        let c = with(c, "fact", json!(long));
        let value = view(vec![c]);
        for key in ["title", "text"] {
            let text = value["cards"][0][key].as_str().unwrap();
            assert_eq!(text.chars().count(), 120);
            assert!(text.ends_with('…'));
        }
        let exact = "a".repeat(120);
        let value = view(vec![with(
            card("a", "mine", "question", "x"),
            "title",
            json!(exact),
        )]);
        assert_eq!(value["cards"][0]["title"], json!(exact));
    }

    #[test]
    fn unsafe_ids_and_unreadable_cards_are_left_out_and_counted() {
        let value = changed(vec![
            card("", "mine", "question", "x"),
            card("a\"b", "mine", "question", "x"),
            card(&"x".repeat(201), "mine", "question", "x"),
            card("new", "mine", "future_kind", "x"),
            json!({"id": "half", "column": "mine"}),
            with(
                card("bad", "mine", "question", "x"),
                "holder",
                json!("dev-rust"),
            ),
            card(&"y".repeat(200), "mine", "question", "x"),
        ]);
        let (value, skipped) = board(&value).unwrap();
        assert_eq!(ids(&value), [&*"y".repeat(200)]);
        assert_eq!(
            skipped,
            Skipped {
                unreadable: 3,
                unsafe_id: 3
            }
        );
        // Counts take what was read, before the cut of unsafe ids.
        assert_eq!(value["counts"]["mine"], 4);
        assert_eq!(
            skipped.words().as_deref(),
            Some("6 cards skipped (unreadable 3, unsafe id 3)")
        );
        assert_eq!(Skipped::default().words(), None);
    }

    #[test]
    fn the_openrig_state_maps_to_the_widget_state() {
        for (openrig, state) in [
            ("absent", "stopped"),
            ("stopped", "stopped"),
            ("unreachable", "unreachable"),
            ("someday", "unreachable"),
        ] {
            let mut message = changed(vec![card("a", "mine", "question", "x")]);
            message["openrig"] = json!(openrig);
            assert_eq!(board(&message).unwrap().0, state_only(state));
        }
        let mut message = changed(vec![]);
        message.as_object_mut().unwrap().remove("openrig");
        assert_eq!(board(&message).unwrap().0["state"], "unreachable");
    }

    #[test]
    fn partial_comes_from_the_flag_or_an_error() {
        let mut message = changed(vec![]);
        assert_eq!(board(&message).unwrap().0["partial"], false);
        message["error"] = json!("");
        assert_eq!(board(&message).unwrap().0["partial"], false);
        message["error"] = json!("timeout");
        assert_eq!(board(&message).unwrap().0["partial"], true);
        let mut message = changed(vec![]);
        message["partial"] = json!(true);
        assert_eq!(board(&message).unwrap().0["partial"], true);
    }

    #[test]
    fn news_and_a_missing_holder() {
        let c = with(
            card("a", "mine", "question", "x"),
            "news",
            json!({"id": "n"}),
        );
        let value = view(vec![c]);
        assert_eq!(value["cards"][0]["news"], true);
        assert_eq!(value["cards"][0]["seat"], Value::Null);
    }

    #[test]
    fn the_capability_comes_from_the_snapshot_only() {
        let snapshot =
            |daemon: Value| json!({"type": "snapshot", "sessions": [], "daemon": daemon});
        assert_eq!(
            capability(&snapshot(json!({"openrigBoard": true}))),
            Some(true)
        );
        assert_eq!(
            capability(&snapshot(json!({"openrigBoard": "true"}))),
            Some(false)
        );
        assert_eq!(capability(&snapshot(json!({}))), Some(false));
        assert_eq!(capability(&json!({"type": "snapshot"})), Some(false));
        assert_eq!(
            capability(&json!({"type": "hello", "daemon": {"openrigBoard": true}})),
            None
        );
        assert!(board(&json!({"type": "snapshot"})).is_none());
    }

    #[test]
    fn the_request_names_the_board_and_an_id() {
        assert_eq!(
            serde_json::from_str::<Value>(&request(3)).unwrap(),
            json!({"type": "openrig.board", "requestId": "berth-3"})
        );
    }
}
