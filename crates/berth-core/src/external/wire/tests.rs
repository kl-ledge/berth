use serde_json::json;

use super::*;
use crate::external::Tone;

fn data(value: Value) -> Line {
    Line::Message(FromProgram::Data(Unlogged::of(value)))
}

impl<T> Unlogged<T> {
    /// One of no known size; two are compared by what they hold.
    fn of(inner: T) -> Self {
        Self { inner, bytes: 0 }
    }
}

fn read(bytes: &[u8]) -> Vec<Line> {
    LineReader::default().push(bytes)
}

#[test]
fn a_line_cut_anywhere_is_one_message() {
    let text = "{\"type\":\"data\",\"data\":\"été\"}\n".as_bytes();
    for cut in 0..=text.len() {
        let mut reader = LineReader::default();
        let mut lines = reader.push(&text[..cut]);
        lines.extend(reader.push(&text[cut..]));
        assert_eq!(lines, [data(json!("été"))], "{cut}");
    }
}

#[test]
fn line_ends_blank_lines_and_the_mark_of_utf_8_are_accepted() {
    let text = "\u{FEFF}{\"type\":\"data\",\"data\":1}\r\n\r\n\n{\"type\":\"data\",\"data\":2}\n";
    assert_eq!(read(text.as_bytes()), [data(json!(1)), data(json!(2))]);
}

#[test]
fn a_reply_holds_a_result_or_an_error() {
    let reply = |result: Result<Value, String>| {
        let result = result.map(Unlogged::of).map_err(Unlogged::of);
        Line::Message(FromProgram::Reply { id: 7, result })
    };
    for (line, expected) in [
        (r#"{"type":"reply","id":7,"result":[1]}"#, Ok(json!([1]))),
        // What `JSON.stringify` makes of an undefined result.
        (r#"{"type":"reply","id":7}"#, Ok(Value::Null)),
        (
            r#"{"type":"reply","id":7,"error":"Non."}"#,
            Err("Non.".to_owned()),
        ),
    ] {
        assert_eq!(read(format!("{line}\n").as_bytes()), [reply(expected)]);
    }
}

#[test]
fn what_is_no_message_only_tells_its_size() {
    for line in [
        "bonjour",
        "[]",
        "{}",
        r#"{"type":"data"}"#,
        r#"{"type":"autre","data":1}"#,
        r#"{"type":"reply","result":1}"#,
        r#"{"type":"reply","id":-1}"#,
        r#"{"type":"reply","id":7,"error":1}"#,
    ] {
        let expected = Line::Bad { bytes: line.len() };
        assert_eq!(read(format!("{line}\n").as_bytes()), [expected], "{line}");
    }
    let latin = b"{\"type\":\"data\",\"data\":\"\xE9\"}\n";
    let bytes = latin.len() - 1;
    assert_eq!(read(latin), [Line::Bad { bytes }]);
}

/// A line of `bytes` bytes, made of `start`, letters and `end`.
fn long(start: &str, end: &str, bytes: usize) -> Vec<u8> {
    let letters = "a".repeat(bytes - start.len() - end.len());
    format!("{start}{letters}{end}\n").into_bytes()
}

#[test]
fn data_and_replies_have_a_largest_size() {
    for (start, max) in [
        (r#"{"type":"data","data":""#, 64 * 1024),
        (r#"{"type":"reply","id":1,"result":""#, 4 * 1024 * 1024),
    ] {
        let kept = read(&long(start, "\"}", max));
        assert!(matches!(kept[..], [Line::Message(_)]), "{start}");
        let refused = read(&long(start, "\"}", max + 1));
        assert_eq!(refused, [Line::Bad { bytes: max + 1 }]);
    }
}

#[test]
fn a_line_without_end_is_dropped_and_the_next_one_read() {
    let mut reader = LineReader::default();
    let chunk = [b'a'; 64 * 1024];
    for _ in 0..200 {
        assert_eq!(reader.push(&chunk), []);
        assert!(reader.line.capacity() <= 2 * MAX_LINE);
    }
    assert_eq!(reader.line.capacity(), 0);
    let bytes = 200 * chunk.len();
    let next = reader.push(b"\n{\"type\":\"data\",\"data\":1}\n");
    assert_eq!(next, [Line::Bad { bytes }, data(json!(1))]);
}

#[test]
fn berth_writes_one_line_per_message() {
    let settings = Values::from([("titre".to_owned(), json!("a\nb"))]);
    let sent = [
        start(&settings, r"C:\données"),
        super::settings(&settings),
        action(7, "image", &json!({ "n": 1 })),
    ];
    let expected = [
        json!({ "type": "start", "settings": { "titre": "a\nb" }, "dataDir": r"C:\données" }),
        json!({ "type": "settings", "settings": { "titre": "a\nb" } }),
        json!({ "type": "action", "id": 7, "name": "image", "payload": { "n": 1 }, "from": "tile" }),
    ];
    for (line, expected) in sent.into_iter().zip(expected) {
        let line = line.into_inner();
        assert_eq!(line.matches('\n').count(), 1);
        let line = line.strip_suffix('\n').unwrap();
        assert_eq!(serde_json::from_str::<Value>(line).unwrap(), expected);
    }
}

#[test]
fn a_log_of_what_was_said_only_tells_sizes() {
    let settings = Values::from([("cle".to_owned(), json!("s3cret"))]);
    let sent = super::settings(&settings);
    let bytes = sent.clone().into_inner().len();
    assert_eq!(format!("{sent:?}"), format!("({bytes} bytes)"));
    let said = [
        r#"{"type":"data","data":{"a":"s3cret"}}"#,
        r#"{"type":"reply","id":7,"result":"s3cret"}"#,
        r#"{"type":"reply","id":7,"error":"s3cret"}"#,
    ]
    .map(|line| read(format!("{line}\n").as_bytes()));
    for lines in &said {
        assert!(matches!(lines[..], [Line::Message(_)]));
    }
    let logged = format!("{:?} {said:?}", start(&settings, "C:"));
    assert!(!logged.contains("s3cret"), "{logged}");
}

#[test]
fn an_action_has_a_largest_size() {
    let payload = |bytes: usize| json!("a".repeat(bytes - 2));
    assert!(action_fits("image", &payload(64 * 1024)));
    assert!(!action_fits("image", &payload(64 * 1024 + 1)));
    assert!(!action_fits(&"a".repeat(65), &Value::Null));
    assert!(!action_fits("", &Value::Null));
}

#[test]
fn a_long_line_is_known_by_its_type_before_it_is_read() {
    // Neither is valid past its type: only a reply is worth reading whole.
    for (start, long) in [
        (r#"{"type":"data","data":""#, false),
        (r#"{"data":"","type":"autre","x":""#, false),
        (r#"{"type":"reply","id":1,"result":""#, true),
        (r#"{"result":"","id":1,"type":"reply","x":""#, true),
    ] {
        let mut line = self::long(start, "\"}", MAX_DATA + 1);
        line.pop();
        assert_eq!(may_be_long(&line), long, "{start}");
    }
    assert!(!may_be_long(b"[]"));
}

#[test]
fn lists_and_lines_come_by_name() {
    let line =
        r#"{"type":"options","values":{"cars":[{"value":"a","label":"A","later":1}],"trips":[]}}"#;
    let car = ChoiceOption {
        value: "a".into(),
        label: "A".into(),
    };
    let lists = [("cars".to_owned(), vec![car]), ("trips".to_owned(), vec![])];
    let options = FromProgram::Options(Unlogged::of(lists.into()));
    assert_eq!(
        read(format!("{line}\n").as_bytes()),
        [Line::Message(options)]
    );

    let line = r#"{"type":"info","values":{"last":{"text":"il y a 2 min","tone":"soft"},"b":{"text":"B"}}}"#;
    let info = |text: &str, tone| InfoLine {
        text: text.into(),
        tone,
    };
    let lines = [
        ("last".to_owned(), info("il y a 2 min", Tone::Soft)),
        ("b".to_owned(), info("B", Tone::Normal)),
    ];
    let lines = FromProgram::Info(Unlogged::of(lines.into()));
    assert_eq!(read(format!("{line}\n").as_bytes()), [Line::Message(lines)]);
}

#[test]
fn a_list_or_a_line_of_another_shape_is_not_understood() {
    for line in [
        r#"{"type":"options"}"#,
        r#"{"type":"options","values":{"cars":["a"]}}"#,
        r#"{"type":"info","values":{"last":"a"}}"#,
        r#"{"type":"info","values":{"last":{"text":"a","tone":"red"}}}"#,
    ] {
        let bytes = line.len();
        assert_eq!(read(format!("{line}\n").as_bytes()), [Line::Bad { bytes }]);
    }
}
