use serde_json::json;

use super::*;

fn secret(text: &str) -> Secret {
    Secret::new(text.into()).unwrap()
}

fn hiding(texts: &[&str]) -> Hidden {
    let mut hidden = Hidden::default();
    texts.iter().for_each(|text| hidden.add(text));
    hidden
}

#[test]
fn a_secret_has_a_size_and_never_shows() {
    assert!(Secret::new(String::new()).is_err());
    assert!(Secret::new("x".repeat(2_560)).is_ok());
    // In bytes, as Windows counts.
    assert!(Secret::new("é".repeat(1_281)).is_err());
    assert_eq!(secret("s3cret").expose(), "s3cret");
    assert_eq!(format!("{:?}", secret("s3cret")), "Secret(…)");
}

#[test]
fn a_line_loses_every_secret() {
    let hidden = hiding(&["s3cret", "s3cret-long", "abc"]);
    assert_eq!(hidden.mask("a=s3cret b=s3cret"), "a=••• b=•••");
    assert_eq!(hidden.mask("s3cret-long!"), "•••!");
    // Too short to be told from a word.
    assert_eq!(hidden.mask("abc"), "abc");
    assert_eq!(hidden.mask("rien"), "rien");
    // One over another leaves no piece of either.
    assert_eq!(hiding(&["abcdef", "defghi"]).mask("-abcdefghi-"), "-•••-");
    assert_eq!(hiding(&["abab"]).mask("ababab"), "•••");
    assert!(!format!("{hidden:?}").contains("s3cret"));
}

#[test]
fn a_secret_on_several_lines_is_hidden_on_each() {
    let hidden = hiding(&["-----KEY\r\nabcdef  \nxy"]);
    assert_eq!(hidden.mask("lu : abcdef"), "lu : •••");
    assert_eq!(hidden.mask("-----KEY"), "•••");
}

#[test]
fn the_start_of_a_secret_at_the_end_of_a_cut_line_is_hidden() {
    let hidden = hiding(&["motdepasse"]);
    assert_eq!(hidden.mask("a motdep…"), "a •••…");
    // In the middle of a character.
    assert_eq!(hiding(&["passeé!"]).mask("a passe\u{FFFD}…"), "a •••…");
    assert_eq!(
        hidden.mask("a mot…"),
        "a mot…",
        "three characters say little"
    );
    assert_eq!(hidden.mask("a motdep"), "a motdep", "not cut");
}

#[test]
fn a_sign_in_gives_a_secret_and_a_label() {
    let read = |answer| SignedIn::read(&answer);
    let good = read(json!({ "secret": "s", "label": "moi" })).unwrap();
    assert_eq!((good.secret.expose(), good.label.as_str()), ("s", "moi"));
    let long = "x".repeat(101);
    for bad in [
        json!(null),
        json!({ "secret": "s" }),
        json!({ "secret": 1, "label": "moi" }),
        json!({ "secret": "", "label": "moi" }),
        json!({ "secret": "s", "label": " " }),
        json!({ "secret": "s", "label": "\u{200b}" }),
        json!({ "secret": "s", "label": long }),
    ] {
        assert_eq!(read(bad.clone()).unwrap_err(), BAD_ANSWER, "{bad}");
    }
    let huge = json!({ "secret": "z".repeat(2_561), "label": "moi" });
    let line = read(huge).unwrap_err();
    assert_eq!(line, TOO_LONG);
    assert!(!format!("{good:?}").contains("\"s\""));
}

#[test]
fn what_is_typed_answers_the_fields_declared() {
    let typed = |fields: serde_json::Value| serde_json::from_value::<Typed>(fields).unwrap();
    let asked = [AccountField::Email, AccountField::Password];
    let good = typed(json!({ "password": "s3cret", "email": "a@b" }));
    assert!(good.answers(&asked));
    assert!(!format!("{good:?}").contains("s3cret"));
    for bad in [
        json!({ "email": "a@b" }),
        json!({ "email": "a@b", "password": "" }),
        json!({ "email": "a@b", "password": "x".repeat(501) }),
        json!({ "email": "a@b", "password": "x", "code": "1" }),
    ] {
        assert!(!typed(bad.clone()).answers(&asked), "{bad}");
    }
    assert!(serde_json::from_value::<Typed>(json!({ "pin": "1" })).is_err());
}

#[test]
fn only_the_last_texts_are_hidden() {
    let mut hidden = Hidden::default();
    (0..513).for_each(|n| hidden.add(&format!("text-{n:03}")));
    assert_eq!(
        hidden.mask("text-000 text-001 text-512"),
        "text-000 ••• •••"
    );
}
