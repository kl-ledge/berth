use serde_json::{json, Value};

use super::*;
use crate::external::{AccountField, Launcher, PlaceDefault, SettingKind};
use crate::layout::{Allowed, Size};

const FOLDER: &str = "compte-a-rebours";

fn countdown() -> Value {
    json!({
        "id": FOLDER,
        "name": "Compte à rebours",
        "description": "Les jours qui restent avant une date.",
        "version": "1.0.0",
        "author": "Camille",
        "sizes": ["small", "wide", "large"],
        "settings": [
            { "id": "titre", "label": "Titre", "type": "text", "default": "Vacances" },
            { "id": "date", "label": "Date", "type": "date", "default": "2027-02-13" }
        ]
    })
}

fn parse(value: &Value) -> Result<Manifest, ManifestError> {
    parse_manifest(FOLDER, value.to_string().as_bytes())
}

fn with(field: &str, value: Value) -> Result<Manifest, ManifestError> {
    let mut manifest = countdown();
    manifest[field] = value;
    parse(&manifest)
}

fn without(field: &str) -> Result<Manifest, ManifestError> {
    let mut manifest = countdown();
    manifest.as_object_mut().unwrap().remove(field);
    parse(&manifest)
}

fn line(result: Result<Manifest, ManifestError>) -> String {
    result.expect_err("an error").to_string()
}

#[test]
fn the_countdown_manifest_parses() {
    let manifest = parse(&countdown()).unwrap();
    assert_eq!(manifest.id.as_str(), FOLDER);
    assert_eq!(manifest.name, "Compte à rebours");
    assert_eq!(
        manifest.description,
        "Les jours qui restent avant une date."
    );
    assert_eq!(manifest.version.as_deref(), Some("1.0.0"));
    assert_eq!(manifest.author.as_deref(), Some("Camille"));
    assert_eq!(manifest.icon, None);
    assert_eq!(
        manifest.sizes,
        Allowed::List(vec![Size::SMALL, Size::WIDE, Size::LARGE])
    );
    let ids: Vec<_> = manifest.settings.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, ["titre", "date"]);
    assert_eq!(
        manifest.settings[1].kind,
        SettingKind::Date {
            default: "2027-02-13".into()
        }
    );
}

#[test]
fn a_byte_order_mark_is_skipped() {
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend(countdown().to_string().bytes());
    assert_eq!(parse_manifest(FOLDER, &bytes), parse(&countdown()));
}

#[test]
fn settings_may_be_absent() {
    assert_eq!(without("settings").unwrap().settings, []);
}

#[test]
fn a_missing_required_field_is_named() {
    for field in ["id", "name", "description", "sizes"] {
        assert_eq!(
            line(without(field)),
            format!("widget.json : « {field} » est absent.")
        );
    }
}

#[test]
fn a_wrong_name_or_description_is_named() {
    for field in ["name", "description"] {
        for bad in [json!(""), json!(3)] {
            assert_eq!(
                line(with(field, bad)),
                format!("widget.json : « {field} » n’est pas valide.")
            );
        }
    }
}

#[test]
fn an_empty_repeated_or_unknown_size_is_refused() {
    for bad in [
        json!([]),
        json!(["small", "small"]),
        json!(["huge"]),
        json!("small"),
    ] {
        assert_eq!(
            line(with("sizes", bad)),
            "widget.json : « sizes » n’est pas valide."
        );
    }
}

/// The countdown with these `sizes`, in this `format` when there is one.
fn sized(format: Option<u64>, sizes: &Value) -> Result<Allowed, ManifestError> {
    let mut manifest = countdown();
    manifest["sizes"] = sizes.clone();
    if let Some(format) = format {
        manifest["format"] = json!(format);
    }
    parse(&manifest).map(|m| m.sizes)
}

#[test]
fn sizes_in_cells_need_format_2() {
    let size = |cols, rows| Size::new(cols, rows).unwrap();
    for (sizes, allowed) in [
        (
            json!(["1x1", "2x1", "2x2", "1x4"]),
            Allowed::List(vec![size(1, 1), size(2, 1), size(2, 2), size(1, 4)]),
        ),
        (
            json!({ "min": "1x1", "max": "4x4" }),
            Allowed::Range {
                min: size(1, 1),
                max: size(4, 4),
            },
        ),
    ] {
        assert_eq!(sized(Some(2), &sizes), Ok(allowed));
        for format in [None, Some(1)] {
            assert_eq!(
                sized(format, &sizes).expect_err("an error").to_string(),
                "widget.json : ces tailles demandent « \"format\": 2 »."
            );
        }
    }
}

#[test]
fn the_old_size_names_need_no_format() {
    for format in [None, Some(1), Some(2)] {
        assert_eq!(
            sized(format, &json!(["small", "wide"])),
            Ok(Allowed::List(vec![Size::SMALL, Size::WIDE])),
            "{format:?}"
        );
    }
}

#[test]
fn bad_sizes_in_cells_are_refused() {
    for bad in [
        json!(["small", "1x1"]),
        json!([]),
        json!(["9x1"]),
        json!({ "min": "2x1", "max": "1x4" }),
        json!({ "min": "1x4", "max": "4x2" }),
        json!({ "max": "4x4" }),
        json!({ "min": "1x1" }),
        json!({ "min": "1x1", "max": 4 }),
        json!("1x1"),
    ] {
        assert_eq!(
            sized(Some(2), &bad),
            Err(ManifestError::Invalid("sizes")),
            "{bad}"
        );
    }
}

#[test]
fn the_id_has_the_shape_of_a_kind() {
    assert_eq!(
        line(with("id", json!("Mon Jeu"))),
        "widget.json : « id » n’est pas valide."
    );
}

#[test]
fn the_id_is_the_folder_name() {
    assert_eq!(
        line(with("id", json!("autre"))),
        "widget.json : « id » doit être le nom du dossier."
    );
}

#[test]
fn a_built_in_kind_is_refused() {
    let mut manifest = countdown();
    manifest["id"] = json!("clock");
    let result = parse_manifest("clock", manifest.to_string().as_bytes());
    assert_eq!(line(result), "« clock » est un widget de Berth.");
}

#[test]
fn a_newer_format_is_refused() {
    assert!(with("format", json!(1)).is_ok());
    assert!(with("format", json!(2)).is_ok());
    assert!(with("format", json!(3)).is_ok());
    assert!(with("format", json!(4)).is_ok());
    assert!(with("format", json!(5)).is_ok());
    assert_eq!(
        line(with("format", json!(6))),
        "Ce widget demande une version plus récente de Berth."
    );
    assert_eq!(
        line(with("format", json!("2"))),
        "widget.json : « format » n’est pas valide."
    );
}

#[test]
fn a_web_call_needs_a_newer_berth() {
    assert_eq!(
        line(with("web", json!({}))),
        "« web » demande une version plus récente de Berth."
    );
}

#[test]
fn what_is_not_a_small_json_object_is_unreadable() {
    let mut long = countdown();
    long["padding"] = json!("x".repeat(64 * 1024));
    for bytes in [
        b"{".to_vec(),
        b"[]".to_vec(),
        vec![0xFF],
        long.to_string().into_bytes(),
    ] {
        assert_eq!(
            line(parse_manifest(FOLDER, &bytes)),
            "widget.json n’est pas lisible."
        );
    }
}

#[test]
fn exactly_64_kib_is_read() {
    let mut bytes = countdown().to_string().into_bytes();
    bytes.resize(64 * 1024, b' ');
    assert!(parse_manifest(FOLDER, &bytes).is_ok());
}

#[test]
fn errors_follow_a_fixed_precedence() {
    let mut manifest = json!({ "format": 6, "web": {}, "id": 1 });
    assert_eq!(
        line(parse(&manifest)),
        "Ce widget demande une version plus récente de Berth."
    );
    manifest["format"] = json!(1);
    assert_eq!(
        line(parse(&manifest)),
        "« web » demande une version plus récente de Berth."
    );
    manifest.as_object_mut().unwrap().remove("web");
    assert_eq!(
        line(parse(&manifest)),
        "widget.json : « id » n’est pas valide."
    );
    manifest["id"] = json!(FOLDER);
    assert_eq!(line(parse(&manifest)), "widget.json : « name » est absent.");
}

/// The countdown in `format`, with these `settings`.
fn set(format: u64, settings: Value) -> Result<Manifest, ManifestError> {
    let mut manifest = countdown();
    manifest["format"] = json!(format);
    manifest["settings"] = settings;
    parse(&manifest)
}

/// A valid slider, « rayon », with `changes` made to it; `null` removes a field.
fn slider(changes: Value) -> Value {
    let mut entry = json!({ "id": "rayon", "label": "Rayon", "type": "number", "default": 10,
                            "min": 2, "max": 30, "slider": true });
    for (field, value) in changes.as_object().unwrap() {
        if value.is_null() {
            entry.as_object_mut().unwrap().remove(field);
        } else {
            entry[field] = value.clone();
        }
    }
    entry
}

/// Asserts that the slider with `changes` is refused because of `field`.
fn refuses(changes: Value, field: &str) {
    assert_eq!(
        line(set(3, json!([slider(changes.clone())]))),
        format!("widget.json : réglage « rayon » : « {field} » n’est pas valide."),
        "{changes}"
    );
}

#[test]
fn a_wrong_setting_is_named_with_its_field() {
    let text = json!({ "id": "a", "label": "A", "type": "text", "default": "" });
    let choice = json!({ "id": "c", "label": "C", "type": "choice", "default": "solo",
                         "options": [{ "value": "solo", "label": "Solo" }] });
    let but = |entry: &Value, field: &str, value: Value| {
        let mut entry = entry.clone();
        entry[field] = value;
        entry
    };
    for (entry, field) in [
        (but(&text, "menu", json!(true)), "menu"),
        (but(&text, "menu", json!("yes")), "menu"),
        (but(&text, "type", json!("colour")), "type"),
        (but(&text, "label", json!(" ")), "label"),
        (but(&text, "default", json!(1)), "default"),
        (but(&choice, "default", json!("flex")), "default"),
        (but(&choice, "options", json!([])), "options"),
    ] {
        let id = entry["id"].as_str().unwrap();
        assert_eq!(
            line(with("settings", json!([entry]))),
            format!("widget.json : réglage « {id} » : « {field} » n’est pas valide."),
            "{entry}"
        );
    }
    assert_eq!(
        line(with(
            "settings",
            json!([text, but(&choice, "id", json!("1c"))])
        )),
        "widget.json : réglage « 2 » : « id » n’est pas valide."
    );
    assert!(with("settings", json!([choice])).is_ok());
}

#[test]
fn settings_are_a_list_without_a_repeated_id() {
    let text = json!({ "id": "a", "label": "A", "type": "text", "default": "" });
    for bad in [json!([text, text]), json!({})] {
        assert_eq!(
            line(with("settings", bad.clone())),
            "widget.json : « settings » n’est pas valide.",
            "{bad}"
        );
    }
}

#[test]
fn the_bar_needs_format_5_and_a_hint() {
    let barred = |format: Option<u64>, bar: Value| {
        let mut manifest = countdown();
        manifest["bar"] = bar;
        if let Some(format) = format {
            manifest["format"] = json!(format);
        }
        parse(&manifest)
    };
    let good = json!({ "hint": "Les jours qui restent" });
    for format in [None, Some(1), Some(4)] {
        assert_eq!(
            line(barred(format, good.clone())),
            "widget.json : « bar » demande « \"format\": 5 »."
        );
    }
    let read = barred(Some(5), good).unwrap().bar.unwrap();
    assert_eq!(read.hint, "Les jours qui restent");
    assert_eq!(parse(&countdown()).unwrap().bar, None);
    assert!(barred(Some(5), json!({ "hint": "é".repeat(40), "later": 1 })).is_ok());
    for bad in [
        json!({ "hint": "é".repeat(41) }),
        json!({ "hint": " " }),
        json!({ "hint": "Les\u{202e}jours" }),
        json!({ "hint": 1 }),
        json!({}),
        json!("Les jours"),
        json!(true),
        Value::Null,
    ] {
        assert_eq!(
            line(barred(Some(5), bad)),
            "widget.json : « bar » n’est pas valide."
        );
    }
}

#[test]
fn the_new_fields_need_format_3() {
    let toggle = json!({ "id": "points", "label": "Points", "type": "toggle", "default": true });
    for (field, value) in [
        ("help", json!("Autour de la maison.")),
        ("when", json!({ "points": true })),
        ("slider", json!(true)),
        ("step", json!(2)),
        ("unit", json!("km")),
    ] {
        let mut entry = json!({ "id": "rayon", "label": "Rayon", "type": "number", "default": 10,
                                "min": 2, "max": 30 });
        entry[field] = value;
        let settings = json!([toggle, entry]);
        let refused = format!("widget.json : « {field} » demande « \"format\": 3 ».");
        assert_eq!(line(with("settings", settings.clone())), refused);
        assert_eq!(line(set(1, settings.clone())), refused);
        assert_eq!(line(set(2, settings.clone())), refused);
        assert!(set(3, settings).is_ok(), "{field}");
    }
    assert_eq!(
        line(with("note", json!("Rien ne part sur Internet."))),
        "widget.json : « note » demande « \"format\": 3 »."
    );
}

#[test]
fn a_note_is_kept_up_to_300_characters() {
    let noted = |note: Value| {
        let mut manifest = countdown();
        manifest["format"] = json!(3);
        manifest["note"] = note;
        parse(&manifest)
    };
    let long = "é".repeat(300);
    assert_eq!(noted(json!(long)).unwrap().note, Some(long));
    assert_eq!(parse(&countdown()).unwrap().note, None);
    for bad in [json!("é".repeat(301)), json!(" "), json!(1)] {
        assert_eq!(line(noted(bad)), "widget.json : « note » n’est pas valide.");
    }
}

#[test]
fn a_slider_has_both_ends_and_a_default_on_a_step() {
    for good in [
        json!({}),
        json!({ "step": 4 }),
        json!({ "min": 0, "max": 1, "step": 0.1, "default": 0.3 }),
        json!({ "slider": false, "default": 2.5 }),
        json!({ "slider": null, "min": null, "max": null, "step": 0.5 }),
    ] {
        assert!(set(3, json!([slider(good.clone())])).is_ok(), "{good}");
    }
    refuses(json!({ "min": null }), "min");
    refuses(json!({ "max": null }), "max");
    refuses(json!({ "max": 2, "default": 2 }), "max");
    refuses(json!({ "slider": "yes" }), "slider");
    refuses(json!({ "step": 0 }), "step");
    refuses(json!({ "step": -1 }), "step");
    refuses(json!({ "step": "1" }), "step");
    // The thumb could never reach 30, or 2.5.
    refuses(json!({ "step": 8 }), "step");
    refuses(json!({ "min": 0, "max": 2.5, "default": 1 }), "step");
    refuses(json!({ "step": 100, "default": 2 }), "step");
    refuses(json!({ "default": 10.5 }), "default");
    refuses(json!({ "default": 9, "step": 4 }), "default");
    refuses(json!({ "default": 31 }), "default");
    for (field, value) in [
        ("slider", json!(true)),
        ("step", json!(1)),
        ("unit", json!("km")),
    ] {
        let mut text = json!({ "id": "rayon", "label": "R", "type": "text", "default": "" });
        text[field] = value;
        assert_eq!(
            set(3, json!([text])),
            Err(ManifestError::BadSetting {
                setting: "rayon".into(),
                field
            })
        );
    }
}

#[test]
fn a_unit_and_a_help_line_are_short() {
    let both = json!({ "unit": "é".repeat(8), "help": "é".repeat(200) });
    let manifest = set(3, json!([slider(both)])).unwrap();
    assert_eq!(manifest.settings[0].help, Some("é".repeat(200)));
    assert!(matches!(
        &manifest.settings[0].kind,
        SettingKind::Number { slider: true, step: None, unit: Some(unit), .. } if unit.chars().count() == 8
    ));
    refuses(json!({ "unit": "é".repeat(9) }), "unit");
    refuses(json!({ "unit": " " }), "unit");
    refuses(json!({ "help": "é".repeat(201) }), "help");
    refuses(json!({ "help": "" }), "help");
}

#[test]
fn a_condition_names_settings_declared_before() {
    let toggle = json!({ "id": "points", "label": "Points", "type": "toggle", "default": true });
    let after = json!({ "id": "apres", "label": "Après", "type": "toggle", "default": true });
    let given = |when: Value| {
        let entry = slider(json!({ "when": when }));
        set(3, json!([toggle, entry, after]))
    };
    let when = given(json!({ "points": false })).unwrap().settings[1]
        .when
        .clone();
    assert_eq!(when.get("points"), Some(&json!(false)));
    for bad in [
        json!({}),
        json!(true),
        json!({ "points": "oui" }),
        json!({ "autre": true }),
        json!({ "rayon": 10 }),
        json!({ "apres": true }),
    ] {
        assert_eq!(
            line(given(bad.clone())),
            "widget.json : réglage « rayon » : « when » n’est pas valide.",
            "{bad}"
        );
    }
}

#[test]
fn the_trial_widgets_still_parse() {
    for bytes in [
        include_bytes!("../../../../../tools/win-test/calm/widget.json").as_slice(),
        include_bytes!("../../../../../tools/win-test/hostile/widget.json").as_slice(),
    ] {
        assert!(parse_packed(bytes).is_ok());
    }
}

#[test]
fn unknown_fields_are_ignored() {
    let mut manifest = countdown();
    manifest["colour"] = json!("red");
    manifest["settings"][0]["hint"] = json!("…");
    assert_eq!(parse(&manifest), parse(&countdown()));
}

#[test]
fn only_an_svg_path_is_kept_as_icon() {
    let path = "M4 4h16v16H4z M8,8 l2.5-1";
    assert_eq!(
        with("icon", json!(path)).unwrap().icon.as_deref(),
        Some(path)
    );
    for bad in [
        json!("<svg/>"),
        json!("M"),
        json!("L1 1"),
        json!("M1 1\"/>"),
        json!(4),
    ] {
        assert_eq!(with("icon", bad.clone()).unwrap().icon, None, "{bad}");
    }
}

#[test]
fn a_setting_id_is_a_short_ascii_key() {
    let toggle = |id: &str| json!([{ "id": id, "label": "A", "type": "toggle", "default": true }]);
    let longest = "a".repeat(32);
    for good in ["a", "showSeconds", "a_b-9", longest.as_str()] {
        assert!(with("settings", toggle(good)).is_ok(), "{good}");
    }
    let too_long = "a".repeat(33);
    for bad in ["", "A", "9a", "_a", "a b", "été", too_long.as_str()] {
        assert_eq!(
            line(with("settings", toggle(bad))),
            "widget.json : réglage « 1 » : « id » n’est pas valide.",
            "{bad}"
        );
    }
}

#[test]
fn a_choice_option_has_a_value_and_a_label() {
    for (value, label) in [("", "Solo"), (" ", "Solo"), ("solo", ""), ("solo", "  ")] {
        let choice = json!([{ "id": "c", "label": "C", "type": "choice", "default": value,
                              "options": [{ "value": value, "label": label }] }]);
        assert_eq!(
            line(with("settings", choice)),
            "widget.json : réglage « c » : « options » n’est pas valide.",
            "{value:?} {label:?}"
        );
    }
}

#[test]
fn a_toggle_and_a_choice_may_be_offered_in_the_menu() {
    let settings = json!([
        { "id": "t", "label": "T", "type": "toggle", "default": true, "menu": true },
        { "id": "c", "label": "C", "type": "choice", "default": "solo", "menu": true,
          "options": [{ "value": "solo", "label": "Solo" }] }
    ]);
    let manifest = with("settings", settings).unwrap();
    assert!(manifest.settings.iter().all(|s| s.menu));
}

#[test]
fn an_archive_s_manifest_names_its_own_folder() {
    let bytes = countdown().to_string().into_bytes();
    assert_eq!(parse_packed(&bytes), parse(&countdown()));
    let mut taken = countdown();
    taken["id"] = json!("clock");
    assert_eq!(
        line(parse_packed(taken.to_string().as_bytes())),
        "« clock » est un widget de Berth."
    );
}

#[test]
fn an_id_windows_cannot_name_a_folder_after_is_refused() {
    let mut device = countdown();
    device["id"] = json!("com1");
    assert_eq!(
        line(parse_packed(device.to_string().as_bytes())),
        "widget.json : « id » n’est pas valide."
    );
}

/// The countdown in `format`, with this `program`.
fn running(format: u64, program: Value) -> Result<Manifest, ManifestError> {
    let mut manifest = countdown();
    manifest["format"] = json!(format);
    manifest["program"] = program;
    parse(&manifest)
}

#[test]
fn a_program_needs_format_4() {
    for format in 1..=3 {
        assert_eq!(
            line(running(format, json!("jeu.exe"))),
            "widget.json : « program » demande « \"format\": 4 »."
        );
    }
    assert_eq!(parse(&countdown()).unwrap().program, None);
}

#[test]
fn a_program_is_a_file_of_the_folder_with_a_known_launcher() {
    for (path, launcher) in [
        ("jeu.exe", Launcher::Direct),
        ("Mon Jeu.EXE", Launcher::Direct),
        ("outils/lire.ps1", Launcher::PowerShell),
        ("lire.js", Launcher::Node),
        ("lire.mjs", Launcher::Node),
        ("lire.py", Launcher::Python),
        ("L’été (2) - d'Élise_v1.2, 天気.exe", Launcher::Direct),
    ] {
        let program = running(4, json!(path)).unwrap().program.unwrap();
        assert_eq!((program.path.as_str(), program.launcher), (path, launcher));
    }
}

#[test]
fn a_program_elsewhere_or_that_hides_its_name_is_refused() {
    let long = format!("{}.exe", "a".repeat(117));
    for bad in [
        json!("..\\a.exe"),
        json!("../a.exe"),
        json!("C:\\a.exe"),
        json!("/a.exe"),
        json!("outils//a.exe"),
        json!("a.bat"),
        json!("a.cmd"),
        json!("a"),
        json!("a.exe:x"),
        json!("a.exe."),
        json!("con.exe"),
        json!(".cache/a.exe"),
        json!(".exe"),
        json!("photo\u{202E}gpj.exe"),
        json!("a\u{200B}.exe"),
        json!("photo.jpg\u{3164}\u{3164}.exe"),
        json!("photo.jpg\u{115F}.exe"),
        json!("photo.jpg\u{1160}.exe"),
        json!("photo.jpg\u{FFA0}.exe"),
        json!("photo.jpg\u{2800}\u{2800}.exe"),
        json!("photo.jpg\u{A0}.exe"),
        json!("photo.jpg     .exe"),
        json!(long),
        json!(""),
        json!(null),
        json!(["a.exe"]),
    ] {
        assert_eq!(
            line(running(4, bad.clone())),
            "widget.json : « program » n’est pas valide.",
            "{bad}"
        );
    }
}

#[test]
fn only_python_tells_by_a_code_that_it_is_missing() {
    let missing = Some("Python n’est pas installé sur ce PC.");
    let python = |exe: &str, code| Launcher::Python.missing(exe, code, false);
    for exe in ["py.exe", "PY.EXE"] {
        assert_eq!((python(exe, 103), python(exe, 112)), (missing, missing));
        assert_eq!((python(exe, 9009), python(exe, 1)), (None, None));
    }
    assert_eq!(python("python.exe", 9009), missing);
    // A script's own codes.
    for code in [1, 103, 112] {
        assert_eq!(python("python.exe", code), None, "{code}");
    }
    for launcher in [Launcher::Direct, Launcher::PowerShell, Launcher::Node] {
        for (exe, code) in [("py.exe", 103), ("python.exe", 9009)] {
            assert_eq!(launcher.missing(exe, code, false), None);
        }
    }
}

#[test]
fn a_script_that_spoke_had_its_python() {
    for (exe, code) in [("py.exe", 103), ("py.exe", 112), ("python.exe", 9009)] {
        assert_eq!(Launcher::Python.missing(exe, code, true), None, "{exe}");
    }
}

/// `entry` with `value` in `field`.
fn but(entry: &Value, field: &str, value: Value) -> Value {
    let mut entry = entry.clone();
    entry[field] = value;
    entry
}

/// The settings of a widget of format 4, with a program when `program`.
fn live(program: bool, settings: Value) -> Result<Manifest, ManifestError> {
    let mut manifest = countdown();
    manifest["format"] = json!(4);
    manifest["settings"] = settings;
    if program {
        manifest["program"] = json!("a.exe");
    }
    parse(&manifest)
}

fn wrong(result: Result<Manifest, ManifestError>) -> &'static str {
    match result {
        Err(ManifestError::BadSetting { field, .. }) => field,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_place_a_list_and_a_line_of_the_program_need_format_4() {
    for (field, setting) in [
        ("place", json!({ "id": "k", "label": "K", "type": "place" })),
        (
            "info",
            json!({ "id": "k", "label": "K", "type": "info", "from": "a" }),
        ),
        (
            "optionsFrom",
            json!({ "id": "k", "label": "K", "type": "choice", "optionsFrom": "a" }),
        ),
    ] {
        for format in 1..=3 {
            assert_eq!(
                line(set(format, json!([setting.clone()]))),
                format!("widget.json : « {field} » demande « \"format\": 4 »."),
            );
        }
        assert!(live(true, json!([setting])).is_ok(), "{field}");
    }
}

#[test]
fn a_place_is_the_weathers_by_default_or_none() {
    let place = json!({ "id": "lieu", "label": "Lieu", "type": "place" });
    let kind = |entry: Value| live(false, json!([entry])).map(|m| m.settings[0].kind.clone());
    assert_eq!(
        kind(place.clone()),
        Ok(SettingKind::Place { default: None })
    );
    let weather = Some(PlaceDefault::Weather);
    assert_eq!(
        kind(but(&place, "default", json!("weather"))),
        Ok(SettingKind::Place { default: weather })
    );
    for bad in [
        json!("Lyon"),
        Value::Null,
        json!({ "name": "Lyon", "lat": 1, "lon": 2 }),
    ] {
        assert_eq!(
            wrong(live(false, json!([but(&place, "default", bad)]))),
            "default"
        );
    }
    assert_eq!(
        wrong(live(false, json!([but(&place, "menu", json!(true))]))),
        "menu"
    );
}

#[test]
fn what_the_program_gives_needs_one_and_a_name_and_no_default() {
    let list = json!({ "id": "car", "label": "Voiture", "type": "choice", "optionsFrom": "cars" });
    let info = json!({ "id": "last", "label": "Lu", "type": "info", "from": "lastReading" });
    assert_eq!(wrong(live(false, json!([list]))), "optionsFrom");
    assert_eq!(wrong(live(false, json!([info]))), "type");
    let read = live(true, json!([list, info])).unwrap();
    assert_eq!(
        read.settings[0].kind,
        SettingKind::Choice {
            default: None,
            options: Vec::new(),
            options_from: Some("cars".into())
        }
    );
    assert_eq!(
        read.settings[1].kind,
        SettingKind::Info {
            from: "lastReading".into()
        }
    );
    let options = json!([{ "value": "a", "label": "A" }]);
    let text = json!({ "id": "t", "label": "T", "type": "text", "default": "" });
    for (entry, field) in [
        (but(&list, "default", json!("a")), "default"),
        (but(&info, "default", json!("a")), "default"),
        (but(&list, "options", options), "options"),
        (but(&list, "menu", json!(true)), "menu"),
        (but(&info, "menu", json!(true)), "menu"),
        (but(&list, "optionsFrom", json!("Cars")), "optionsFrom"),
        (but(&list, "optionsFrom", json!(1)), "optionsFrom"),
        (but(&text, "optionsFrom", json!("cars")), "optionsFrom"),
        (but(&info, "from", json!("")), "from"),
        (
            json!({ "id": "last", "label": "Lu", "type": "info" }),
            "from",
        ),
    ] {
        assert_eq!(wrong(live(true, json!([entry]))), field, "{entry}");
    }
}

#[test]
fn a_condition_names_neither_a_place_nor_a_line() {
    let place = json!({ "id": "lieu", "label": "Lieu", "type": "place" });
    let info = json!({ "id": "last", "label": "Lu", "type": "info", "from": "a" });
    let list = json!({ "id": "car", "label": "V", "type": "choice", "optionsFrom": "cars" });
    let text = json!({ "id": "t", "label": "T", "type": "text", "default": "" });
    for (before, when) in [
        (&place, json!({ "lieu": "weather" })),
        (&info, json!({ "last": "a" })),
    ] {
        let entry = but(&text, "when", when);
        assert_eq!(wrong(live(true, json!([before, entry]))), "when");
    }
    // They may have one themselves, and wait for a value of the program's list.
    let when = json!({ "car": "zoe" });
    let (place, info) = (but(&place, "when", when.clone()), but(&info, "when", when));
    assert!(live(true, json!([list, place, info])).is_ok());
}

#[test]
fn a_widget_has_twenty_lists_and_twenty_lines_at_most() {
    let of = |count: usize, setting: &dyn Fn(usize) -> Value| {
        live(true, (0..count).map(setting).collect())
    };
    let list = |n: usize| {
        let (id, name) = (format!("c{n}"), format!("l{n}"));
        json!({ "id": id, "label": "C", "type": "choice", "optionsFrom": name })
    };
    let info = |n: usize| {
        let (id, name) = (format!("i{n}"), format!("l{n}"));
        json!({ "id": id, "label": "I", "type": "info", "from": name })
    };
    assert!(of(20, &list).is_ok() && of(20, &info).is_ok());
    assert_eq!(wrong(of(21, &list)), "optionsFrom");
    assert_eq!(wrong(of(21, &info)), "from");
    // Several settings may share one.
    let shared = |n: usize| but(&list(n), "optionsFrom", json!("cars"));
    assert!(of(30, &shared).is_ok());
}

#[test]
fn a_secret_and_an_account_are_read_from_format_4() {
    let secret = json!({ "id": "cle", "label": "Clé", "type": "secret", "optional": true });
    let account = json!({ "id": "compte", "label": "Compte", "type": "account", "fields": ["email", "password"] });
    let read = live(true, json!([secret, account])).unwrap();
    assert_eq!(
        read.settings[0].kind,
        SettingKind::Secret { optional: true }
    );
    let fields = vec![AccountField::Email, AccountField::Password];
    assert_eq!(read.settings[1].kind, SettingKind::Account { fields });
    for (kind, setting) in [("secret", &secret), ("account", &account)] {
        assert_eq!(wrong(live(false, json!([setting]))), "type");
        assert_eq!(
            line(set(3, json!([setting]))),
            format!("widget.json : « {kind} » demande « \"format\": 4 ».")
        );
    }
}

#[test]
fn a_secret_and_an_account_say_nothing_wrong() {
    let secret = json!({ "id": "cle", "label": "Clé", "type": "secret" });
    let account = json!({ "id": "c", "label": "C", "type": "account", "fields": ["email"] });
    for (entry, field, value) in [
        (&secret, "default", json!("x")),
        (&secret, "optional", json!("yes")),
        (&secret, "menu", json!(true)),
        (&account, "default", json!(false)),
        (&account, "optional", json!(true)),
        (&account, "fields", json!([])),
        (&account, "fields", json!(["pin"])),
        (&account, "fields", json!(["email", "email"])),
        (&account, "fields", json!("email")),
    ] {
        let bad = live(true, json!([but(entry, field, value.clone())]));
        assert_eq!(wrong(bad), field, "{value}");
    }
    let toggle = json!({ "id": "t", "label": "T", "type": "toggle", "default": true });
    assert_eq!(
        wrong(live(true, json!([but(&toggle, "optional", json!(true))]))),
        "optional"
    );
    assert_eq!(
        wrong(live(
            true,
            json!([but(&toggle, "fields", json!(["email"]))])
        )),
        "fields"
    );
}

#[test]
fn two_secrets_do_not_differ_only_by_case() {
    let secret = |id: &str| json!({ "id": id, "label": "Clé", "type": "secret" });
    let account = json!({ "id": "cLe", "label": "C", "type": "account", "fields": ["email"] });
    assert_eq!(wrong(live(true, json!([secret("cle"), account]))), "id");
    assert!(live(true, json!([secret("cle"), secret("cle2")])).is_ok());
    let text = json!({ "id": "cLe", "label": "T", "type": "text", "default": "" });
    assert!(live(true, json!([secret("cle"), text])).is_ok());
}

#[test]
fn a_condition_may_ask_for_an_account() {
    let account = json!({ "id": "c", "label": "C", "type": "account", "fields": ["email"] });
    let text = |wanted: Value| json!({ "id": "t", "label": "T", "type": "text", "default": "", "when": { "c": wanted } });
    assert!(live(true, json!([account, text(json!(true))])).is_ok());
    assert_eq!(
        wrong(live(true, json!([account, text(json!("x"))]))),
        "when"
    );
}
