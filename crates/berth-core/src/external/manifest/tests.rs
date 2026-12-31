use serde_json::{json, Value};

use super::*;
use crate::external::SettingKind;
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
    assert_eq!(
        line(with("format", json!(3))),
        "Ce widget demande une version plus récente de Berth."
    );
    assert_eq!(
        line(with("format", json!("2"))),
        "widget.json : « format » n’est pas valide."
    );
}

#[test]
fn a_program_a_web_call_and_a_secret_need_a_newer_berth() {
    assert_eq!(
        line(with("program", json!("jeu.exe"))),
        "« program » demande une version plus récente de Berth."
    );
    assert_eq!(
        line(with("web", json!({}))),
        "« web » demande une version plus récente de Berth."
    );
    assert_eq!(
        line(with(
            "settings",
            json!([{ "id": "k", "label": "Clé", "type": "secret" }])
        )),
        "« secret » demande une version plus récente de Berth."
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
    let mut manifest = json!({ "format": 3, "program": "a.exe", "id": 1 });
    assert_eq!(
        line(parse(&manifest)),
        "Ce widget demande une version plus récente de Berth."
    );
    manifest["format"] = json!(1);
    assert_eq!(
        line(parse(&manifest)),
        "« program » demande une version plus récente de Berth."
    );
    manifest.as_object_mut().unwrap().remove("program");
    assert_eq!(
        line(parse(&manifest)),
        "widget.json : « id » n’est pas valide."
    );
    manifest["id"] = json!(FOLDER);
    assert_eq!(line(parse(&manifest)), "widget.json : « name » est absent.");
}

#[test]
fn a_bad_setting_reports_the_settings_line() {
    let text = json!({ "id": "a", "label": "A", "type": "text", "default": "" });
    let choice = |default: &str| {
        json!({ "id": "c", "label": "C", "type": "choice", "default": default,
                "options": [{ "value": "solo", "label": "Solo" }] })
    };
    let mut menu_on_text = text.clone();
    menu_on_text["menu"] = json!(true);
    for bad in [
        json!([menu_on_text]),
        json!([text, text]),
        json!([choice("flex")]),
        json!({}),
    ] {
        assert_eq!(
            line(with("settings", bad.clone())),
            "widget.json : « settings » n’est pas valide.",
            "{bad}"
        );
    }
    assert!(with("settings", json!([choice("solo")])).is_ok());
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
            "widget.json : « settings » n’est pas valide.",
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
            "widget.json : « settings » n’est pas valide.",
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
