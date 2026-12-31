use serde_json::{json, Value};

use super::tests::{core_with, monitor};
use super::*;
use crate::external::life::State;
use crate::external::{parse_manifest, Access, Values};

fn core() -> Core {
    core_with(vec![monitor("a", 1920, 1080, 1.0, true)])
}

fn kind(id: &str) -> WidgetKind {
    WidgetKind::parse(id).unwrap()
}

/// A good widget called `name`, with a toggle and a text setting.
fn found(folder: &str, name: &str) -> Found {
    let manifest = json!({
        "id": folder, "name": name, "description": "D.", "sizes": ["large"],
        "settings": [
            { "id": "on", "label": "Actif", "type": "toggle", "default": false },
            { "id": "title", "label": "Titre", "type": "text", "default": "Vacances" }
        ]
    });
    Found {
        folder: folder.into(),
        manifest: parse_manifest(folder, manifest.to_string().as_bytes())
            .map_err(|e| e.to_string()),
        revision: 1,
    }
}

fn broken(folder: &str) -> Found {
    Found {
        folder: folder.into(),
        manifest: Err("widget.json n’est pas lisible.".into()),
        revision: 2,
    }
}

fn values(value: Value) -> Values {
    serde_json::from_value(value).unwrap()
}

#[test]
fn set_external_says_whether_the_list_changed() {
    let mut core = core();
    assert!(!core.set_external(Vec::new()));
    assert!(core.set_external(vec![found("alpha", "A"), found("beta", "B")]));
    assert!(!core.set_external(vec![found("beta", "B"), found("alpha", "A")]));
    let mut touched = found("alpha", "A");
    touched.revision = 3;
    assert!(core.set_external(vec![touched, found("beta", "B")]));
}

#[test]
fn widgets_are_listed_by_name_without_case_nor_accents_errors_last() {
    let mut core = core();
    core.set_external(vec![
        broken("Zed"),
        found("one", "zèbre"),
        broken("abc"),
        found("two", "Âne"),
        found("three", "Beta"),
        found("four", "alpha"),
        broken("Éclair"),
        found("five", "Échecs"),
        found("six", "œuvre"),
    ]);
    let ids: Vec<_> = core.snapshot().external.into_iter().map(|w| w.id).collect();
    assert_eq!(
        ids,
        ["four", "two", "three", "five", "six", "one", "abc", "Éclair", "Zed"]
    );
}

#[test]
fn a_folder_in_error_is_listed_under_its_name() {
    let mut core = core();
    core.set_external(vec![broken("Mon Jeu")]);
    let view = core.snapshot().external.remove(0);
    assert_eq!(
        (view.id.as_str(), view.name.as_str()),
        ("Mon Jeu", "Mon Jeu")
    );
    assert_eq!(
        view.error.as_deref(),
        Some("widget.json n’est pas lisible.")
    );
    assert_eq!(view.revision, 2);
    assert!(view.sizes.is_empty() && view.settings.is_empty() && view.values.is_empty());
}

#[test]
fn an_error_keeps_the_tiles_and_the_stored_values() {
    let mut core = core();
    core.set_external(vec![found("alpha", "A")]);
    core.add(kind("alpha"), Size::LARGE, None).unwrap();
    core.set_external_value(&kind("alpha"), "on", json!(true))
        .unwrap();
    let before = core.settings().clone();

    core.set_external(vec![broken("alpha")]);
    assert_eq!(core.settings(), &before);
    assert_eq!(core.snapshot().tiles.len(), 1);
    assert!(core.snapshot().external[0].values.is_empty());

    core.set_external(vec![found("alpha", "A")]);
    assert_eq!(
        core.snapshot().external[0].values,
        values(json!({ "on": true, "title": "Vacances" }))
    );
}

#[test]
fn a_value_is_refused_or_stored() {
    let mut core = core();
    core.set_external(vec![found("alpha", "A"), broken("beta")]);
    let before = core.settings().clone();
    for (id, key, value, refusal) in [
        ("gamma", "on", json!(true), Refusal::BadKind),
        ("beta", "on", json!(true), Refusal::BadKind),
        ("alpha", "off", json!(true), Refusal::BadValue),
        ("alpha", "on", json!("yes"), Refusal::BadValue),
    ] {
        assert_eq!(
            core.set_external_value(&kind(id), key, value),
            Err(refusal),
            "{id} {key}"
        );
    }
    assert_eq!(core.settings(), &before);
    assert_eq!(
        core.set_external_value(&kind("alpha"), "title", json!("Ski")),
        Ok(())
    );
    assert_eq!(
        core.settings().external["alpha"],
        values(json!({ "title": "Ski" }))
    );
}

#[test]
fn forgetting_drops_the_values_and_leaves_the_tiles() {
    let mut core = core();
    core.set_external(vec![found("alpha", "A")]);
    core.add(kind("alpha"), Size::LARGE, None).unwrap();
    core.set_external_value(&kind("alpha"), "on", json!(true))
        .unwrap();
    core.forget_external(&kind("alpha"));
    assert!(core.settings().external.is_empty());
    assert_eq!(core.settings().instances.len(), 1);
}

#[test]
fn the_smallest_size_comes_from_the_manifest() {
    let mut core = core();
    core.set_external(vec![found("alpha", "A"), broken("beta")]);
    assert_eq!(core.smallest_size(&kind("clock")), Size::SMALL);
    assert_eq!(core.smallest_size(&kind("beta")), Size::SMALL);
    assert_eq!(core.smallest_size(&kind("alpha")), Size::LARGE);
}

#[test]
fn an_installed_widget_is_looked_up_by_its_folder_good_or_in_error() {
    let mut core = core();
    core.set_external(vec![found("alpha", "A"), broken("beta"), broken("Mon Jeu")]);
    assert_eq!(core.installed(&kind("alpha")), Some(&found("alpha", "A")));
    assert_eq!(core.installed(&kind("beta")), Some(&broken("beta")));
    assert_eq!(core.installed(&kind("mon-jeu")), None);
}

/// The countdown, from 1×1 to 4×4, whose « points » show « couleur » when they are on.
fn paged() -> Found {
    let manifest = json!({
        "format": 3, "id": "countdown", "name": "Compte à rebours", "description": "D.",
        "sizes": { "min": "1x1", "max": "4x4" }, "note": "Rien ne part sur Internet.",
        "settings": [
            { "id": "points", "label": "Points", "type": "toggle", "default": true },
            { "id": "couleur", "label": "Couleur", "type": "text", "default": "rouge",
              "when": { "points": true } }
        ]
    });
    Found {
        folder: "countdown".into(),
        manifest: parse_manifest("countdown", manifest.to_string().as_bytes())
            .map_err(|e| e.to_string()),
        revision: 1,
    }
}

#[test]
fn the_view_gives_what_the_settings_page_shows() {
    let mut core = core();
    core.set_external(vec![paged(), found("list", "Liste"), broken("zed")]);
    let views = core.snapshot().external;
    assert_eq!(views[0].note.as_deref(), Some("Rien ne part sur Internet."));
    let written = serde_json::to_value(&views[0]).unwrap();
    assert_eq!(written["sizeRange"], json!({ "min": "1x1", "max": "4x4" }));
    assert_eq!(
        written["sizes"],
        json!(["1x1", "2x1", "2x2", "1x4", "2x4", "4x2"])
    );
    for view in &views[1..] {
        assert_eq!((&view.note, view.size_range), (&None, None), "{}", view.id);
        assert!(view.hidden.is_empty(), "{}", view.id);
    }
}

#[test]
fn a_hidden_setting_follows_the_others_and_keeps_its_value() {
    let mut core = core();
    core.set_external(vec![paged()]);
    let countdown = kind("countdown");
    assert!(core.snapshot().external[0].hidden.is_empty());

    core.set_external_value(&countdown, "points", json!(false))
        .unwrap();
    assert_eq!(core.snapshot().external[0].hidden, ["couleur"]);
    core.set_external_value(&countdown, "couleur", json!("bleu"))
        .unwrap();
    assert_eq!(core.snapshot().external[0].values["couleur"], json!("bleu"));

    core.set_external_value(&countdown, "points", json!(true))
        .unwrap();
    let view = core.snapshot().external.remove(0);
    assert!(view.hidden.is_empty());
    assert_eq!(view.values["couleur"], json!("bleu"));
}

#[test]
fn a_new_tile_takes_the_smallest_size_of_a_widget_that_is_there() {
    let mut core = core();
    core.set_external(vec![paged(), found("list", "Liste"), broken("zed")]);
    let screen = MonitorId("a".into());
    for (id, size) in [
        ("countdown", Size::SMALL),
        ("list", Size::LARGE),
        ("clock", Size::SMALL),
    ] {
        let new = core.add_smallest(&kind(id), &screen).unwrap();
        let tile = core.settings().instances.iter().find(|i| i.id == new);
        assert_eq!(tile.map(|t| t.size), Some(size), "{id}");
    }
    for id in ["zed", "absent"] {
        assert_eq!(
            core.add_smallest(&kind(id), &screen),
            Err(Refusal::BadKind),
            "{id}"
        );
    }
    assert_eq!(core.settings().instances.len(), 3);
}

#[test]
fn a_tile_added_from_a_page_never_goes_to_another_screen() {
    let mut core = core();
    let gone = MonitorId("gone".into());
    assert_eq!(
        core.add_smallest(&kind("clock"), &gone),
        Err(Refusal::NoRoom)
    );
    assert!(core.settings().instances.is_empty());
}

/// A widget that runs `program`.
fn runs(folder: &str, program: &str) -> Found {
    let manifest = json!({
        "format": 4, "id": folder, "name": folder, "description": "D.", "sizes": ["small"],
        "program": program
    });
    Found {
        folder: folder.into(),
        manifest: parse_manifest(folder, manifest.to_string().as_bytes())
            .map_err(|e| e.to_string()),
        revision: 1,
    }
}

#[test]
fn a_program_waits_for_the_agreement_to_what_was_shown() {
    let mut core = core();
    let game = kind("jeu");
    core.set_external(vec![runs("jeu", "a.exe")]);
    let view = core.snapshot().external.remove(0);
    let seen = view.access.unwrap();
    assert_eq!(seen.program.as_deref(), Some("a.exe"));
    assert!(!view.allowed && !core.is_allowed(&game));

    // The folder changed while the question was open.
    core.set_external(vec![runs("jeu", "b.exe")]);
    assert_eq!(core.allow_external(&game, &seen), Err(Refusal::BadValue));
    assert!(!core.is_allowed(&game));

    core.set_external(vec![runs("jeu", "a.exe")]);
    core.allow_external(&game, &seen).unwrap();
    assert!(core.is_allowed(&game) && core.snapshot().external[0].allowed);
}

#[test]
fn an_agreement_falls_with_another_program_an_error_or_the_person() {
    let mut core = core();
    let game = kind("jeu");
    core.set_external(vec![runs("jeu", "a.exe")]);
    let seen = core.snapshot().external[0].access.clone().unwrap();
    core.allow_external(&game, &seen).unwrap();

    core.set_external(vec![runs("jeu", "b.exe")]);
    assert!(!core.is_allowed(&game));
    core.set_external(vec![broken("jeu")]);
    assert!(!core.is_allowed(&game));
    // Kept while the author mends the folder.
    core.set_external(vec![runs("jeu", "a.exe")]);
    assert!(core.is_allowed(&game));

    core.forbid_external(&game);
    assert!(!core.is_allowed(&game));
    core.allow_external(&game, &seen).unwrap();
    core.forget_external(&game);
    assert!(!core.is_allowed(&game));
}

#[test]
fn a_widget_that_asks_nothing_is_allowed_and_one_not_there_is_not() {
    let mut core = core();
    core.set_external(vec![found("alpha", "A"), broken("zed")]);
    let views = core.snapshot().external;
    assert_eq!((&views[0].access, views[0].allowed), (&None, true));
    assert_eq!((&views[1].access, views[1].allowed), (&None, false));
    assert!(core.is_allowed(&kind("alpha")));
    assert!(!core.is_allowed(&kind("absent")) && !core.is_allowed(&kind("clock")));
    let nothing = Access::default();
    for id in ["zed", "absent", "clock"] {
        let refused = core.allow_external(&kind(id), &nothing);
        assert_eq!(refused, Err(Refusal::BadKind), "{id}");
    }
    let refused = core.allow_external(&kind("alpha"), &nothing);
    assert_eq!(refused, Err(Refusal::BadValue));
}

#[test]
fn the_agreements_given_are_listed_even_for_a_widget_that_left() {
    let mut core = core();
    let game = kind("jeu");
    core.set_external(vec![runs("jeu", "a.exe"), runs("autre", "a.exe")]);
    assert_eq!(core.external_agreements(), []);
    let seen = core.snapshot().external[0].access.clone().unwrap();
    core.allow_external(&game, &seen).unwrap();
    core.set_external(vec![]);
    assert_eq!(core.external_agreements(), [game]);
}

#[test]
fn the_views_know_the_state_of_a_program() {
    let mut core = core();
    let game = kind("jeu");
    core.set_external(vec![runs("jeu", "a.exe"), found("alpha", "A")]);
    let state = |core: &Core, id: &str| {
        let views = core.snapshot().external;
        views.into_iter().find(|v| v.id == id).unwrap().program
    };
    assert_eq!(state(&core, "jeu"), Some(State::Idle));
    assert_eq!(state(&core, "alpha"), None);
    assert!(core.set_external_state(&game, State::Running));
    assert!(!core.set_external_state(&game, State::Running));
    assert_eq!(state(&core, "jeu"), Some(State::Running));
    core.set_external(vec![broken("jeu")]);
    assert_eq!(state(&core, "jeu"), None);
}

#[test]
fn the_app_reads_what_each_program_needs() {
    let mut core = core();
    core.set_external(vec![
        runs("jeu", "a.exe"),
        found("alpha", "A"),
        broken("zed"),
    ]);
    let programs = core.external_programs();
    assert_eq!(programs.len(), 1);
    let game = &programs[0];
    assert_eq!((&game.kind, game.revision), (&kind("jeu"), 1));
    assert_eq!(game.access.program.as_deref(), Some("a.exe"));
    assert!(!game.allowed && !game.placed);

    core.allow_external(&kind("jeu"), &programs[0].access)
        .unwrap();
    core.add(kind("jeu"), Size::SMALL, None).unwrap();
    let game = core.external_programs().remove(0);
    assert!(game.allowed && game.placed);
}

/// A widget with a place, and a program when `program`.
fn placed(program: bool, default: Option<&str>) -> Found {
    let mut manifest = json!({
        "format": 4, "id": "ciel", "name": "Ciel", "description": "D.", "sizes": ["large"],
        "settings": [
            { "id": "lieu", "label": "Lieu", "type": "place" },
            { "id": "title", "label": "Titre", "type": "text", "default": "Vacances" }
        ]
    });
    if let Some(default) = default {
        manifest["settings"][0]["default"] = json!(default);
    }
    if program {
        manifest["program"] = json!("a.exe");
        let info = json!({ "id": "last", "label": "Lu", "type": "info", "from": "a" });
        manifest["settings"].as_array_mut().unwrap().push(info);
    }
    Found {
        folder: "ciel".into(),
        manifest: Ok(parse_manifest("ciel", manifest.to_string().as_bytes()).unwrap()),
        revision: 1,
    }
}

fn city(name: &str, latitude: f64) -> crate::settings::Place {
    crate::settings::Place {
        name: name.into(),
        region: "France".into(),
        latitude,
        longitude: 4.85,
    }
}

fn agree(core: &mut Core, id: &str) {
    let external = core.snapshot().external;
    let widget = external.iter().find(|w| w.id == id).unwrap();
    let seen = widget.access.clone().unwrap();
    core.allow_external(&kind(id), &seen).unwrap();
}

#[test]
fn a_place_is_given_only_once_agreed_to() {
    let ciel = kind("ciel");
    for program in [false, true] {
        let mut core = core();
        core.set_place(Some(city("Lyon", 45.75)));
        core.set_external(vec![placed(program, Some("weather"))]);
        let own = json!({ "name": "Maison", "lat": 48.1, "lon": 2.2 });
        core.set_external_value(&ciel, "lieu", own.clone()).unwrap();

        let before = &core.snapshot().external[0];
        assert!(!before.allowed);
        assert_eq!(before.values["lieu"], own, "the settings show the choice");
        let nothing = values(json!({ "lieu": null, "title": "Vacances" }));
        assert_eq!(before.given, nothing);
        assert_eq!(core.given_values(&ciel), nothing);
        assert!(core.external_programs().iter().all(|p| p.values == nothing));

        agree(&mut core, "ciel");
        let given = values(json!({ "lieu": own, "title": "Vacances" }));
        assert_eq!(core.snapshot().external[0].given, given);
        assert_eq!(core.given_values(&ciel), given);
        assert!(core.external_programs().iter().all(|p| p.values == given));

        core.forbid_external(&ciel);
        assert_eq!(core.given_values(&ciel), nothing);
    }
}

#[test]
fn the_weathers_place_is_given_as_it_is_now() {
    let (mut core, ciel) = (core(), kind("ciel"));
    core.set_external(vec![placed(true, Some("weather"))]);
    agree(&mut core, "ciel");
    let given = |core: &Core| core.external_programs()[0].values["lieu"].clone();
    assert_eq!(given(&core), Value::Null, "the weather has none");
    core.set_place(Some(city("Lyon", 45.75)));
    let lyon = json!({ "name": "Lyon", "lat": 45.75, "lon": 4.85 });
    assert_eq!(given(&core), lyon);
    core.set_place(Some(city("Nice", 43.7)));
    assert_eq!(given(&core)["name"], json!("Nice"));
    assert_eq!(core.snapshot().external[0].values["lieu"], json!("weather"));

    core.set_external(vec![placed(true, None)]);
    assert_eq!(given(&core), Value::Null, "none is chosen");
    core.set_external_value(&ciel, "lieu", json!("weather"))
        .unwrap();
    assert_eq!(given(&core)["name"], json!("Nice"));
}

#[test]
fn a_place_that_is_not_one_and_a_line_of_the_program_are_not_stored() {
    let (mut core, ciel) = (core(), kind("ciel"));
    core.set_external(vec![placed(true, None)]);
    let far = json!({ "name": "Loin", "lat": 91, "lon": 0 });
    for (setting, value) in [("lieu", far), ("last", json!("a"))] {
        let refused = core.set_external_value(&ciel, setting, value);
        assert_eq!(refused, Err(Refusal::BadValue));
    }
}

#[test]
fn a_place_or_a_value_of_the_programs_list_can_be_taken_back() {
    let (mut core, ciel) = (core(), kind("ciel"));
    let mut widget = placed(true, None);
    let mut manifest = json!({
        "format": 4, "id": "ciel", "name": "Ciel", "description": "D.", "sizes": ["large"],
        "program": "a.exe",
        "settings": [
            { "id": "lieu", "label": "Lieu", "type": "place" },
            { "id": "car", "label": "Voiture", "type": "choice", "optionsFrom": "cars" },
            { "id": "title", "label": "Titre", "type": "text", "default": "Vacances" }
        ]
    });
    widget.manifest = Ok(parse_manifest("ciel", manifest.to_string().as_bytes()).unwrap());
    core.set_external(vec![widget.clone()]);
    let own = json!({ "name": "Maison", "lat": 48.1, "lon": 2.2 });
    for (setting, value) in [("lieu", own.clone()), ("car", json!("zoe"))] {
        core.set_external_value(&ciel, setting, value).unwrap();
        core.set_external_value(&ciel, setting, Value::Null)
            .unwrap();
        assert_eq!(core.snapshot().external[0].values[setting], Value::Null);
    }
    let stored = serde_json::to_string(core.settings()).unwrap();
    assert!(!stored.contains("Maison") && !stored.contains("zoe"));
    let refused = core.set_external_value(&ciel, "title", Value::Null);
    assert_eq!(refused, Err(Refusal::BadValue));

    // No place stays no place, even where the weather's is the default.
    manifest["settings"][0]["default"] = json!("weather");
    widget.manifest = Ok(parse_manifest("ciel", manifest.to_string().as_bytes()).unwrap());
    core.set_external(vec![widget]);
    core.set_external_value(&ciel, "lieu", own).unwrap();
    core.settings.place = Some(crate::settings::Place {
        name: "Ville".into(),
        region: "Région".into(),
        latitude: 48.0,
        longitude: 2.0,
    });
    let access = core.snapshot().external[0].access.clone().unwrap();
    core.allow_external(&ciel, &access).unwrap();
    assert_eq!(core.snapshot().external[0].given["lieu"]["name"], "Maison");
    core.set_external_value(&ciel, "lieu", Value::Null).unwrap();
    let view = &core.snapshot().external[0];
    assert_eq!(
        (&view.values["lieu"], &view.given["lieu"]),
        (&Value::Null, &Value::Null)
    );
    assert_eq!(core.external_programs()[0].values["lieu"], Value::Null);
    let stored = serde_json::to_string(core.settings()).unwrap();
    assert!(!stored.contains("Maison"));
    // The weather's can be chosen again.
    core.set_external_value(&ciel, "lieu", json!("weather"))
        .unwrap();
    assert_eq!(core.snapshot().external[0].given["lieu"]["name"], "Ville");
}

#[test]
fn a_secret_is_only_known_to_be_there() {
    let (mut core, coffre) = (core(), kind("coffre"));
    let manifest = json!({
        "format": 4, "id": "coffre", "name": "C", "description": "D.", "sizes": ["large"],
        "program": "a.exe",
        "settings": [
            { "id": "cle", "label": "Clé", "type": "secret" },
            { "id": "compte", "label": "Compte", "type": "account", "fields": ["password", "email"] },
            { "id": "t", "label": "T", "type": "toggle", "default": false, "when": { "compte": true } }
        ]
    });
    core.set_external(vec![Found {
        folder: "coffre".into(),
        manifest: Ok(parse_manifest("coffre", manifest.to_string().as_bytes()).unwrap()),
        revision: 1,
    }]);
    let access = core.snapshot().external[0].access.clone().unwrap();
    let asked: Vec<_> = access.settings.iter().map(String::as_str).collect();
    assert_eq!(asked, ["account:compte:email,password", "secret:cle"]);
    let filled = |core: &Core| {
        let view = &core.snapshot().external[0];
        assert_eq!(view.values, view.given);
        (
            view.values["cle"].clone(),
            view.values["compte"].clone(),
            view.hidden.clone(),
        )
    };
    assert_eq!(
        filled(&core),
        (json!(false), json!(false), vec!["t".to_owned()])
    );

    // Never through the settings, which are on the disk.
    for value in [json!("s3cret"), json!(true), Value::Null] {
        assert_eq!(
            core.set_external_value(&coffre, "cle", value),
            Err(Refusal::BadValue)
        );
    }
    core.settings
        .external
        .insert("coffre".into(), [("cle".to_owned(), json!(true))].into());
    assert_eq!(filled(&core).0, json!(false));

    let compte = std::collections::BTreeSet::from(["compte".to_owned()]);
    assert!(core.set_external_filled(&coffre, compte.clone()));
    assert!(!core.set_external_filled(&coffre, compte));
    assert_eq!(filled(&core), (json!(false), json!(true), vec![]));
    let program = &core.external_programs()[0];
    assert_eq!(program.values["compte"], json!(true));
    assert_eq!(
        program.names.secrets,
        ["cle".to_owned(), "compte".to_owned()].into()
    );
    assert_eq!(program.names.accounts, ["compte".to_owned()].into());

    assert!(core.set_external_filled(&coffre, [].into()));
    assert_eq!(filled(&core).1, json!(false));
}

#[test]
fn a_text_that_became_a_secret_leaves_the_settings() {
    let with = |mut key: Value| {
        key["id"] = json!("cle");
        key["label"] = json!("Clé");
        let manifest = json!({
            "format": 4, "id": "jeu", "name": "Jeu", "description": "D.", "sizes": ["small"],
            "program": "a.ps1",
            "settings": [
                key,
                { "id": "ville", "label": "Ville", "type": "text", "default": "" },
            ],
        });
        let manifest = parse_manifest("jeu", manifest.to_string().as_bytes());
        vec![Found {
            folder: "jeu".into(),
            manifest: Ok(manifest.unwrap()),
            revision: 1,
        }]
    };
    let (mut core, jeu) = (core(), WidgetKind::parse("jeu").unwrap());
    core.set_external(with(json!({ "type": "text", "default": "" })));
    for id in ["cle", "ville"] {
        core.set_external_value(&jeu, id, json!("s3cret")).unwrap();
    }
    assert!(!core.drop_former_texts());
    core.set_external(with(json!({ "type": "secret" })));
    assert!(core.drop_former_texts());
    let stored = core.settings().external.get("jeu").unwrap();
    assert_eq!(stored.keys().collect::<Vec<_>>(), ["ville"]);
    assert!(!core.drop_former_texts(), "once");
}

/// The widget « jeu », with a program and a place, in `version`.
fn in_version(version: Value, revision: u32) -> Vec<Found> {
    let mut manifest = json!({
        "format": 4, "id": "jeu", "name": "Jeu", "description": "D.", "sizes": ["small"],
        "program": "a.ps1",
        "settings": [
            { "id": "cle", "label": "Clé", "type": "secret" },
            { "id": "lieu", "label": "Lieu", "type": "place" },
        ],
    });
    if !version.is_null() {
        manifest["version"] = version;
    }
    let manifest = parse_manifest("jeu", manifest.to_string().as_bytes());
    vec![Found {
        folder: "jeu".into(),
        manifest: Ok(manifest.unwrap()),
        revision,
    }]
}

/// Whether « jeu » runs, and whether it did in another version.
fn stands(core: &Core) -> (bool, bool) {
    let view = &core.snapshot().external[0];
    assert_eq!(view.allowed, core.external_programs()[0].allowed);
    (view.allowed, view.allowed_before)
}

#[test]
fn another_version_of_a_program_asks_again_and_keeps_what_it_had() {
    let (mut core, jeu) = (core(), kind("jeu"));
    core.set_external(in_version(json!("1.1"), 1));
    assert_eq!(stands(&core), (false, false));
    agree(&mut core, "jeu");
    assert_eq!(stands(&core), (true, false));
    let home = json!({ "name": "Maison", "lat": 50.0, "lon": 4.0 });
    core.set_external_value(&jeu, "lieu", home.clone()).unwrap();
    core.set_external_filled(&jeu, ["cle".to_owned()].into());
    // Newer, older, or none any more.
    for (n, version) in [json!("1.2"), json!("1.0"), Value::Null].iter().enumerate() {
        let seen = core.snapshot().external[0].access.clone().unwrap();
        core.set_external(in_version(version.clone(), 2 + n as u32));
        assert_eq!(stands(&core), (false, true), "{version}");
        let view = &core.snapshot().external[0];
        assert!(!view.replaced, "another version");
        assert_eq!(view.values["lieu"], home);
        assert_eq!(view.values["cle"], json!(true));
        assert_eq!(
            view.given["lieu"],
            Value::Null,
            "nothing is given meanwhile"
        );
        assert!(core.has_agreement(&jeu), "waiting is not withdrawing");
        let old = core.allow_external(&jeu, &seen);
        assert_eq!(old, Err(Refusal::BadValue), "the question was for another");
        agree(&mut core, "jeu");
        assert_eq!(stands(&core), (true, false));
        assert_eq!(core.snapshot().external[0].given["lieu"], home);
    }
    core.set_external(in_version(json!("2"), 9));
    core.forbid_external(&jeu);
    assert_eq!(stands(&core), (false, false), "withdrawn by the person");
}

#[test]
fn a_program_installed_again_asks_again_even_in_the_same_version() {
    let (mut core, jeu) = (core(), kind("jeu"));
    core.ask_external_again(&jeu);
    assert!(!core.has_agreement(&jeu));
    core.set_external(in_version(json!("1"), 1));
    agree(&mut core, "jeu");
    assert!(!core.snapshot().external[0].replaced);
    core.ask_external_again(&jeu);
    assert_eq!(stands(&core), (false, true));
    assert!(core.snapshot().external[0].replaced);
    core.forbid_external(&jeu);
    assert_eq!(stands(&core), (false, false));
    assert!(!core.snapshot().external[0].replaced);
    agree(&mut core, "jeu");
    assert_eq!(stands(&core), (true, false));
}

#[test]
fn an_agreement_kept_without_its_version_is_asked_once() {
    let mut core = core();
    let kept = json!({ "jeu": { "program": "a.ps1", "settings": ["place:lieu", "secret:cle"] } });
    core.settings.external_access = serde_json::from_value(kept).unwrap();
    // A widget that says no version is asked too.
    core.set_external(in_version(Value::Null, 1));
    assert_eq!(stands(&core), (false, true));
    agree(&mut core, "jeu");
    let kept = serde_json::to_value(&core.settings.external_access).unwrap();
    core.settings.external_access = serde_json::from_value(kept).unwrap();
    assert_eq!(stands(&core), (true, false));
}

#[test]
fn a_widget_without_a_program_is_asked_only_for_something_new() {
    let mut core = core();
    let without = |version: &str, settings: Value| {
        let manifest = json!({
            "format": 4, "id": "jeu", "name": "Jeu", "description": "D.", "sizes": ["small"],
            "version": version, "settings": settings,
        });
        let manifest = parse_manifest("jeu", manifest.to_string().as_bytes());
        vec![Found {
            folder: "jeu".into(),
            manifest: Ok(manifest.unwrap()),
            revision: 1,
        }]
    };
    let place = |id: &str| json!({ "id": id, "label": "Lieu", "type": "place" });
    core.set_external(without("1", json!([place("a")])));
    agree(&mut core, "jeu");
    core.ask_external_again(&kind("jeu"));
    core.set_external(without("2", json!([place("a")])));
    let view = &core.snapshot().external[0];
    assert_eq!((view.allowed, view.allowed_before), (true, false));
    core.set_external(without("2", json!([place("a"), place("b")])));
    let view = &core.snapshot().external[0];
    assert_eq!((view.allowed, view.allowed_before), (false, true));
}

#[test]
fn an_install_that_failed_gives_the_agreement_back_to_the_same_version_only() {
    let (mut core, jeu) = (core(), kind("jeu"));
    let folder = |version: &str| in_version(json!(version), 1).remove(0).manifest.unwrap();
    core.set_external(in_version(json!("1"), 1));
    assert_eq!(core.ask_external_again(&jeu), None, "never allowed");
    agree(&mut core, "jeu");
    let stood = core.ask_external_again(&jeu).expect("it was allowed");
    assert_eq!(core.ask_external_again(&jeu), None, "asked already");
    core.undo_asking(&jeu, &stood, None);
    assert_eq!(stands(&core), (false, true), "its folder did not come back");
    core.undo_asking(&jeu, &stood, Some(&folder("2")));
    assert_eq!(stands(&core), (false, true), "another came");
    core.undo_asking(&jeu, &stood, Some(&folder("1")));
    assert_eq!(stands(&core), (true, false));
    let stood = core.ask_external_again(&jeu).unwrap();
    core.forbid_external(&jeu);
    core.undo_asking(&jeu, &stood, Some(&folder("1")));
    assert_eq!(
        stands(&core),
        (false, false),
        "withdrawn by the person meanwhile"
    );
}

#[test]
fn a_secret_kept_is_said_even_when_the_widget_declares_none() {
    let (mut core, jeu) = (core(), kind("jeu"));
    let keeps = |core: &Core| core.snapshot().external[0].keeps_secrets;
    core.set_external(in_version(json!("1"), 1));
    assert!(!keeps(&core));
    assert!(core.set_external_filled(&jeu, ["ancienne".to_owned()].into()));
    assert!(keeps(&core));
    assert!(!core.snapshot().external[0].values.contains_key("ancienne"));
    let broken = Found {
        folder: "jeu".into(),
        manifest: Err("non".into()),
        revision: 2,
    };
    core.set_external(vec![broken]);
    assert!(
        keeps(&core),
        "its folder is in error, the key is still there"
    );
    core.set_external_filled(&jeu, [].into());
    assert!(!keeps(&core));
}

#[test]
fn the_data_of_a_program_is_for_the_files_there_now_and_only_once_agreed_to() {
    let (mut core, jeu) = (core(), kind("jeu"));
    assert_eq!(core.data_revision(&jeu), None, "not installed");
    core.set_external(in_version(json!("1"), 4));
    assert_eq!(core.data_revision(&jeu), None, "no agreement");
    agree(&mut core, "jeu");
    assert_eq!(core.data_revision(&jeu), Some(4));
    core.set_external(in_version(json!("1"), 5));
    assert_eq!(core.data_revision(&jeu), Some(5));
    core.ask_external_again(&jeu);
    assert_eq!(core.data_revision(&jeu), None);
}
