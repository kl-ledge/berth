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
