use serde_json::{json, Value};

use super::*;

fn spec(id: &str, kind: SettingKind) -> SettingSpec {
    SettingSpec {
        id: id.into(),
        label: id.to_uppercase(),
        menu: false,
        help: None,
        when: Values::new(),
        kind,
    }
}

fn specs() -> Vec<SettingSpec> {
    vec![
        spec(
            "text",
            SettingKind::Text {
                default: "a".into(),
            },
        ),
        spec(
            "number",
            SettingKind::Number {
                default: 5.0,
                min: Some(1.0),
                max: Some(10.0),
                slider: false,
                step: None,
                unit: None,
            },
        ),
        spec(
            "date",
            SettingKind::Date {
                default: "2027-02-13".into(),
            },
        ),
        spec("toggle", SettingKind::Toggle { default: false }),
        spec(
            "choice",
            SettingKind::Choice {
                default: Some("solo".into()),
                options_from: None,
                options: ["solo", "flex"]
                    .map(|v| ChoiceOption {
                        value: v.into(),
                        label: v.into(),
                    })
                    .to_vec(),
            },
        ),
    ]
}

fn values(value: Value) -> Values {
    serde_json::from_value(value).unwrap()
}

fn accepts(id: &str, value: Value) -> bool {
    let specs = specs();
    accept(specs.iter().find(|s| s.id == id).unwrap(), &value)
}

#[test]
fn effective_gives_the_defaults() {
    assert_eq!(
        effective(&specs(), &Values::new()),
        values(json!({ "text": "a", "number": 5.0, "date": "2027-02-13",
                       "toggle": false, "choice": "solo" }))
    );
}

#[test]
fn effective_keeps_stored_values_of_the_right_type() {
    let stored = values(json!({ "text": "b", "number": 7, "date": "2028-02-29",
                                "toggle": true, "choice": "flex" }));
    assert_eq!(effective(&specs(), &stored), stored);
}

#[test]
fn effective_ignores_unknown_keys_and_wrong_types() {
    let stored = values(json!({ "text": 1, "number": "7", "date": true,
                                "toggle": "yes", "choice": "trio", "other": 1 }));
    assert_eq!(
        effective(&specs(), &stored),
        effective(&specs(), &Values::new())
    );
}

#[test]
fn a_text_holds_500_characters() {
    assert!(accepts("text", json!("é".repeat(500))));
    assert!(!accepts("text", json!("é".repeat(501))));
}

#[test]
fn a_number_stays_within_its_bounds() {
    assert!(accepts("number", json!(1)));
    assert!(accepts("number", json!(10)));
    assert!(!accepts("number", json!(0.5)));
    assert!(!accepts("number", json!(11)));
    let open = spec(
        "n",
        SettingKind::Number {
            default: 0.0,
            min: None,
            max: None,
            slider: false,
            step: None,
            unit: None,
        },
    );
    assert!(accept(&open, &json!(-1e12)));
}

#[test]
fn a_date_exists_in_the_calendar() {
    for good in ["2027-02-28", "2028-02-29", "2000-02-29", "2027-12-31"] {
        assert!(accepts("date", json!(good)), "{good}");
    }
    for bad in [
        "2027-02-30",
        "2100-02-29",
        "2027-04-31",
        "2027-13-01",
        "2027-00-10",
        "2027-01-00",
        "2027-1-01",
        "+027-01-01",
        "2027-01-01T00",
        "",
    ] {
        assert!(!accepts("date", json!(bad)), "{bad}");
    }
}

#[test]
fn a_choice_is_one_of_the_options() {
    assert!(accepts("choice", json!("flex")));
    assert!(!accepts("choice", json!("trio")));
}

#[test]
fn a_spec_is_serialized_flat_with_its_type() {
    assert_eq!(
        serde_json::to_value(&specs()[1]).unwrap(),
        json!({ "id": "number", "label": "NUMBER", "menu": false, "type": "number",
                "default": 5.0, "min": 1.0, "max": 10.0 })
    );
    let open = spec(
        "n",
        SettingKind::Number {
            default: 0.0,
            min: None,
            max: None,
            slider: false,
            step: None,
            unit: None,
        },
    );
    assert_eq!(
        serde_json::to_value(open).unwrap(),
        json!({ "id": "n", "label": "N", "menu": false, "type": "number", "default": 0.0 })
    );
    assert_eq!(
        serde_json::to_value(&specs()[4]).unwrap()["options"][1],
        json!({ "value": "flex", "label": "flex" })
    );
}

#[test]
fn what_a_setting_does_not_say_is_left_out() {
    let mut slider = spec(
        "n",
        SettingKind::Number {
            default: 0.0,
            min: Some(0.0),
            max: Some(1.0),
            slider: true,
            step: Some(0.1),
            unit: Some("km".into()),
        },
    );
    slider.help = Some("Aide".into());
    slider.when = values(json!({ "toggle": true }));
    let written = json!({ "id": "n", "label": "N", "menu": false, "help": "Aide",
                          "when": { "toggle": true }, "type": "number", "default": 0.0,
                          "min": 0.0, "max": 1.0, "slider": true, "step": 0.1, "unit": "km" });
    assert_eq!(serde_json::to_value(&slider).unwrap(), written);
    let read: SettingSpec = serde_json::from_value(written).unwrap();
    assert_eq!(read, slider);
}

#[test]
fn a_setting_is_hidden_until_all_its_conditions_hold() {
    let mut specs = specs();
    specs[3].when = values(json!({ "number": 1 }));
    specs[4].when = values(json!({ "number": 1, "toggle": true }));
    let hidden_with = |stored| hidden(&specs, &effective(&specs, &values(stored)));
    assert_eq!(hidden_with(json!({})), ["toggle", "choice"]);
    assert_eq!(hidden_with(json!({ "number": 1.0 })), ["choice"]);
    // The value counts, even the one a hidden setting keeps.
    assert_eq!(hidden_with(json!({ "toggle": true })), ["toggle", "choice"]);
    assert!(hidden_with(json!({ "number": 1, "toggle": true })).is_empty());
}

#[test]
fn a_value_out_of_the_new_bounds_gives_way_to_the_default() {
    let stored = values(json!({ "number": 50 }));
    assert_eq!(effective(&specs(), &stored)["number"], json!(5.0));
}

fn place(default: Option<PlaceDefault>) -> SettingSpec {
    spec("lieu", SettingKind::Place { default })
}

fn from_program() -> SettingSpec {
    let kind = SettingKind::Choice {
        default: None,
        options: Vec::new(),
        options_from: Some("cars".into()),
    };
    spec("car", kind)
}

#[test]
fn a_place_is_the_weathers_or_a_name_and_a_point() {
    let spec = place(None);
    let at = |lat: Value, lon: Value| json!({ "name": "Lyon", "lat": lat, "lon": lon });
    let named = |name: Value| json!({ "name": name, "lat": 1, "lon": 2 });
    for good in [
        json!("weather"),
        at(json!(45.75), json!(4.85)),
        at(json!(-90), json!(180)),
        at(json!(90), json!(-180.0)),
        named(json!("é".repeat(100))),
    ] {
        assert!(accept(&spec, &good), "{good}");
    }
    let mut more = at(json!(1), json!(2));
    more["street"] = json!("1, rue");
    for bad in [
        Value::Null,
        json!("Lyon"),
        json!({}),
        more,
        at(json!(90.1), json!(0)),
        at(json!(-90.1), json!(0)),
        at(json!(0), json!(180.1)),
        at(json!(0), json!(-180.1)),
        at(json!("1"), json!(0)),
        named(json!("")),
        named(json!(" ")),
        named(json!("é".repeat(101))),
        named(json!(1)),
    ] {
        assert!(!accept(&spec, &bad), "{bad}");
    }
}

#[test]
fn a_place_not_chosen_is_none_or_the_weathers() {
    let none = Values::new();
    assert_eq!(effective(&[place(None)], &none)["lieu"], Value::Null);
    let weather = place(Some(PlaceDefault::Weather));
    assert_eq!(effective(&[weather], &none)["lieu"], json!("weather"));
}

#[test]
fn a_value_of_the_programs_list_is_kept_whatever_the_list_says_now() {
    let spec = from_program();
    assert!(accept(&spec, &json!("zoe")) && accept(&spec, &json!("é".repeat(200))));
    for bad in [json!(""), json!("é".repeat(201)), json!(1), Value::Null] {
        assert!(!accept(&spec, &bad), "{bad}");
    }
    let stored = values(json!({ "car": "gone" }));
    let spec = [spec];
    assert_eq!(effective(&spec, &stored)["car"], json!("gone"));
    assert_eq!(effective(&spec, &Values::new())["car"], Value::Null);
}

#[test]
fn a_line_of_the_program_has_no_value() {
    let info = spec("last", SettingKind::Info { from: "a".into() });
    assert!(!accept(&info, &json!("a")) && !accept(&info, &Value::Null));
    let stored = values(json!({ "last": "a" }));
    assert!(effective(&[info], &stored).is_empty());
}

/// The same as in `externalGuards.test.ts`, which reads them.
#[test]
fn a_place_a_list_and_a_line_are_written_as_the_views_read_them() {
    let written = |kind| {
        let mut spec = serde_json::to_value(spec("a", kind)).unwrap();
        let fields = spec.as_object_mut().unwrap();
        fields.retain(|name, _| !["id", "label", "menu"].contains(&name.as_str()));
        spec
    };
    let place = |default| written(SettingKind::Place { default });
    assert_eq!(place(None), json!({ "type": "place", "default": null }));
    assert_eq!(
        place(Some(PlaceDefault::Weather)),
        json!({ "type": "place", "default": "weather" })
    );
    assert_eq!(
        written(from_program().kind),
        json!({ "type": "choice", "default": null, "options": [], "optionsFrom": "cars" })
    );
    let info = SettingKind::Info {
        from: "last".into(),
    };
    assert_eq!(written(info), json!({ "type": "info", "from": "last" }));
}
