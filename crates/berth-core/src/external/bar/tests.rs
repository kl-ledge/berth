use serde_json::json;

use super::*;

const ICON: &str = "M4 4h16v16H4z";

fn line(value: &Value) -> BarLine {
    let read = read(value).unwrap_or_else(|bad| panic!("{bad:?}: {value}"));
    read.expect("something to show").line
}

fn refused(value: &Value) -> &'static str {
    match read(value) {
        Err(bad) => bad.field,
        Ok(_) => panic!("taken: {value}"),
    }
}

/// A line of one text and these `fields`.
fn with(field: &str, value: Value) -> Value {
    let mut line = json!({ "parts": [{ "text": "J-3" }] });
    line[field] = value;
    line
}

fn entry(field: &str, value: Value) -> Value {
    let mut entry = json!({ "label": "Relancer", "action": "restart" });
    entry[field] = value;
    with("menu", json!([entry]))
}

#[test]
fn a_whole_line_is_read_with_its_defaults() {
    let read = read(&json!({
        "parts": [
            { "icon": ICON, "tone": "accent" },
            { "text": "J-3" },
            { "text": "Vacances", "tone": "soft", "strong": true, "shrink": true },
            { "badge": "2", "tone": "error", "later": 1 }
        ],
        "title": "Vacances dans 3 jours",
        "flash": true,
        "menu": [
            { "label": "Relancer", "action": "restart" },
            { "label": "Ouvrir", "action": "open", "payload": { "id": 1 }, "icon": ICON, "disabled": true }
        ],
        "later": {}
    }));
    let read = read.unwrap().unwrap();
    assert!(read.flash);
    // What the views receive: every field is there.
    assert_eq!(
        serde_json::to_value(&read.line).unwrap(),
        json!({
            "parts": [
                { "icon": ICON, "tone": "accent" },
                { "text": "J-3", "tone": "normal", "strong": false, "shrink": false },
                { "text": "Vacances", "tone": "soft", "strong": true, "shrink": true },
                { "badge": "2", "tone": "error" }
            ],
            "title": "Vacances dans 3 jours",
            "menu": [
                { "label": "Relancer", "action": "restart", "payload": null, "icon": null, "disabled": false },
                { "label": "Ouvrir", "action": "open", "payload": { "id": 1 }, "icon": ICON, "disabled": true }
            ]
        })
    );
    let again: BarLine = serde_json::from_value(serde_json::to_value(&read.line).unwrap()).unwrap();
    assert_eq!(again, read.line);
}

#[test]
fn null_is_nothing_to_show_and_what_is_no_object_is_refused() {
    assert_eq!(read(&Value::Null), Ok(None));
    for value in [json!("J-3"), json!([]), json!(1), json!(true), json!(false)] {
        assert_eq!(refused(&value), "bar");
    }
}

#[test]
fn a_line_has_one_to_eight_parts() {
    let parts = |count| json!({ "parts": vec![json!({ "text": "a" }); count] });
    assert_eq!(line(&parts(1)).parts.len(), 1);
    assert_eq!(line(&parts(8)).parts.len(), 8);
    for value in [parts(0), parts(9), json!({}), json!({ "parts": {} })] {
        assert_eq!(refused(&value), "parts");
    }
}

#[test]
fn a_part_is_exactly_one_thing() {
    for part in [
        json!({}),
        json!({ "tone": "soft" }),
        json!({ "text": "a", "badge": "b" }),
        json!({ "icon": ICON, "text": "a" }),
        json!({ "icon": ICON, "badge": "b" }),
        json!("a"),
        Value::Null,
    ] {
        assert_eq!(refused(&json!({ "parts": [part] })), "parts");
    }
}

#[test]
fn texts_are_counted_in_characters() {
    let (longest, longer) = ("é".repeat(200), "é".repeat(201));
    for field in ["text", "badge"] {
        let part = |text: &Value| json!({ "parts": [{ field: text }] });
        line(&part(&json!(longest)));
        for bad in [json!(longer), json!(""), json!(3)] {
            assert_eq!(refused(&part(&bad)), field);
        }
    }
    assert_eq!(
        line(&with("title", json!(longest))).title,
        Some(longest.clone())
    );
    line(&entry("label", json!(longest)));
    line(&entry("action", json!("é".repeat(64))));
    for bad in [json!(longer), json!(""), json!(3)] {
        assert_eq!(refused(&with("title", bad.clone())), "title");
        assert_eq!(refused(&entry("label", bad)), "label");
    }
    for bad in [json!("é".repeat(65)), json!(""), json!(3)] {
        assert_eq!(refused(&entry("action", bad)), "action");
    }
}

#[test]
fn an_icon_is_a_path_and_nothing_else() {
    let path = |bytes: usize| format!("M{}", "1".repeat(bytes - 1));
    let part = |icon: &Value| json!({ "parts": [{ "icon": icon }] });
    line(&part(&json!(path(2048))));
    line(&entry("icon", json!(path(2048))));
    for bad in [
        json!(path(2049)),
        json!("M4 4x16"),
        json!("M0 0\"/><script>"),
        json!(""),
        json!(1),
    ] {
        assert_eq!(refused(&part(&bad)), "icon");
        assert_eq!(refused(&entry("icon", bad)), "icon");
    }
}

#[test]
fn a_tone_is_one_of_six() {
    for (name, tone) in [
        ("normal", Tone::Normal),
        ("soft", Tone::Soft),
        ("accent", Tone::Accent),
        ("success", Tone::Success),
        ("warning", Tone::Warning),
        ("error", Tone::Error),
    ] {
        let read = line(&json!({ "parts": [{ "badge": "1", "tone": name }] }));
        let badge = "1".into();
        assert_eq!(read.parts, [BarPart::Badge { badge, tone }]);
    }
    for bad in [json!("red"), json!("Soft"), json!(1)] {
        assert_eq!(
            refused(&json!({ "parts": [{ "text": "a", "tone": bad }] })),
            "tone"
        );
    }
}

#[test]
fn only_a_text_is_strong_or_shrinks() {
    for field in ["strong", "shrink"] {
        for (kind, value) in [("icon", ICON), ("badge", "1")] {
            let part = json!({ kind: value, field: false });
            assert_eq!(refused(&json!({ "parts": [part] })), field);
        }
        let part = json!({ "text": "a", field: "yes" });
        assert_eq!(refused(&json!({ "parts": [part] })), field);
    }
}

#[test]
fn a_flag_is_true_or_false() {
    assert!(!read(&with("flash", json!(false))).unwrap().unwrap().flash);
    assert_eq!(refused(&with("flash", json!(1))), "flash");
    assert_eq!(refused(&entry("disabled", json!("no"))), "disabled");
}

#[test]
fn a_menu_has_twelve_entries_at_most_each_with_a_label_and_an_action() {
    let one = json!({ "label": "a", "action": "b" });
    let menu = |count| with("menu", json!(vec![one.clone(); count]));
    assert_eq!(line(&menu(0)).menu, []);
    assert_eq!(line(&menu(12)).menu.len(), 12);
    assert_eq!(refused(&menu(13)), "menu");
    assert_eq!(refused(&with("menu", json!({}))), "menu");
    assert_eq!(refused(&with("menu", json!(["a"]))), "menu");
    assert_eq!(refused(&with("menu", json!([{ "label": "a" }]))), "action");
    assert_eq!(refused(&with("menu", json!([{ "action": "a" }]))), "label");
}

#[test]
fn a_line_takes_16_kib_at_most() {
    let sized = |bytes: usize| {
        let empty = entry("payload", json!("")).to_string().len();
        entry("payload", json!("x".repeat(bytes - empty)))
    };
    let largest = sized(16 * 1024);
    assert_eq!(largest.to_string().len(), 16 * 1024);
    line(&largest);
    assert_eq!(refused(&sized(16 * 1024 + 1)), "bar");
}

#[test]
fn a_state_is_written_as_the_views_read_it() {
    let written = |state: &BarState| serde_json::to_value(state).unwrap();
    assert_eq!(written(&BarState::Waiting), json!({ "kind": "waiting" }));
    assert_eq!(written(&BarState::Hidden), json!({ "kind": "hidden" }));
    assert_eq!(written(&BarState::Stopped), json!({ "kind": "stopped" }));
    let shown = BarState::Shown(line(&with("title", json!("T"))));
    assert_eq!(
        written(&shown),
        json!({ "kind": "shown", "line": {
            "parts": [{ "text": "J-3", "tone": "normal", "strong": false, "shrink": false }],
            "title": "T", "menu": []
        } })
    );
    assert_eq!(
        serde_json::from_value::<BarState>(written(&shown)).unwrap(),
        shown
    );
}

#[test]
fn null_in_an_optional_field_is_an_absent_one() {
    let nulls = json!({
        "parts": [
            { "text": "J-3", "icon": null, "badge": null, "tone": null, "strong": null, "shrink": null },
            { "badge": "2", "text": null, "strong": null, "shrink": null }
        ],
        "title": null,
        "flash": null,
        "menu": [{ "label": "a", "action": "b", "payload": null, "icon": null, "disabled": null }]
    });
    let absent = json!({
        "parts": [{ "text": "J-3" }, { "badge": "2" }],
        "menu": [{ "label": "a", "action": "b" }]
    });
    assert_eq!(read(&nulls), read(&absent));
    assert!(read(&absent).is_ok());
    assert_eq!(line(&with("menu", Value::Null)).menu, []);
    // What a line cannot do without.
    assert_eq!(refused(&json!({ "parts": null })), "parts");
    assert_eq!(refused(&json!({ "parts": [{ "text": null }] })), "parts");
    assert_eq!(refused(&entry("label", Value::Null)), "label");
    assert_eq!(refused(&entry("action", Value::Null)), "action");
}

#[test]
fn a_text_that_would_not_be_seen_as_it_is_is_refused() {
    for bad in [
        "  ",
        "\u{a0}",
        "a\u{202e}b",
        "a\u{200b}",
        "\u{3164}",
        "a\nb",
    ] {
        let bad = json!(bad);
        assert_eq!(refused(&json!({ "parts": [{ "text": bad }] })), "text");
        assert_eq!(refused(&json!({ "parts": [{ "badge": bad }] })), "badge");
        assert_eq!(refused(&with("title", bad.clone())), "title");
        assert_eq!(refused(&entry("label", bad)), "label");
    }
}

#[test]
fn a_line_is_never_logged() {
    let value = json!({
        "parts": [{ "text": "secret" }, { "badge": "secret" }, { "icon": ICON }],
        "title": "secret",
        "menu": [{ "label": "secret", "action": "secret", "payload": "secret", "icon": ICON }]
    });
    let read = read(&value).unwrap().unwrap();
    let written = [
        format!("{read:?}"),
        format!("{:?}", read.line.parts),
        format!("{:?}", read.line.menu),
        format!("{:#?}", BarState::Shown(read.line)),
    ];
    for text in written {
        assert!(!text.contains("secret") && !text.contains(ICON), "{text}");
    }
}
