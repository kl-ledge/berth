use serde_json::{json, Value};

use super::tests::{core_with, monitor};
use super::*;
use crate::external::bar::{BadLine, BarLine, BarState};
use crate::external::parse_manifest;
use crate::snapshot::ExternalBar;

fn kind(id: &str) -> WidgetKind {
    WidgetKind::parse(id).unwrap()
}

/// A widget of the bar with these other `fields`.
fn found(folder: &str, revision: u32, fields: Value) -> Found {
    let mut manifest = json!({
        "format": 5, "id": folder, "name": folder, "description": "D.", "sizes": ["small"],
        "bar": { "hint": "Les jours" }
    });
    for (name, value) in fields.as_object().unwrap() {
        manifest[name] = value.clone();
    }
    let manifest = parse_manifest(folder, manifest.to_string().as_bytes());
    Found {
        folder: folder.into(),
        manifest: manifest.map_err(|e| e.to_string()),
        revision,
    }
}

/// « jours », installed and in the bar.
fn core() -> Core {
    let mut core = core_with(vec![monitor("a", 1920, 1080, 1.0, true)]);
    core.set_external(vec![found("jours", 1, json!({}))]);
    core.set_bar_widgets(vec![kind("jours")]);
    core
}

fn text(text: &str) -> Value {
    json!({ "parts": [{ "text": text }] })
}

fn flash(shown: &str) -> Value {
    let mut line = text(shown);
    line["flash"] = json!(true);
    line
}

fn bar(core: &Core) -> ExternalBar {
    core.snapshot().external[0].bar.clone().expect("a bar")
}

/// The text of the line shown.
fn shown(core: &Core) -> String {
    match bar(core).state {
        BarState::Shown(BarLine { parts, .. }) => serde_json::to_value(&parts[0]).unwrap()["text"]
            .as_str()
            .unwrap()
            .to_owned(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_line_is_shown_until_another_comes_and_an_equal_one_changes_nothing() {
    let (mut core, jours) = (core(), kind("jours"));
    let first = bar(&core);
    assert_eq!(
        (first.hint.as_str(), first.state),
        ("Les jours", BarState::Waiting)
    );
    assert_eq!(core.set_bar_line(&jours, &text("J-3")), Ok(true));
    assert_eq!(shown(&core), "J-3");
    let before = core.snapshot();
    assert_eq!(core.set_bar_line(&jours, &text("J-3")), Ok(false));
    assert_eq!(core.snapshot(), before);
    assert_eq!(core.set_bar_line(&jours, &text("J-2")), Ok(true));
    assert_eq!(shown(&core), "J-2");
}

#[test]
fn a_wrong_line_keeps_the_last_good_one() {
    let (mut core, jours) = (core(), kind("jours"));
    let bad = Err(BarError::Bad(BadLine { field: "parts" }));
    assert_eq!(core.set_bar_line(&jours, &json!({ "parts": [] })), bad);
    assert_eq!(bar(&core).state, BarState::Waiting);
    core.set_bar_line(&jours, &text("J-3")).unwrap();
    assert_eq!(core.set_bar_line(&jours, &json!({ "parts": [] })), bad);
    assert_eq!(shown(&core), "J-3");
}

#[test]
fn null_hides_it_until_the_next_line() {
    let (mut core, jours) = (core(), kind("jours"));
    assert_eq!(core.set_bar_line(&jours, &Value::Null), Ok(true));
    assert_eq!(bar(&core).state, BarState::Hidden);
    assert_eq!(core.set_bar_line(&jours, &Value::Null), Ok(false));
    assert_eq!(core.set_bar_line(&jours, &text("J-3")), Ok(true));
    assert_eq!(shown(&core), "J-3");
}

#[test]
fn it_flashes_for_a_new_line_and_not_for_the_first_one() {
    let (mut core, jours) = (core(), kind("jours"));
    let mut flashes = |line: Value| {
        core.set_bar_line(&jours, &line).unwrap();
        bar(&core).flashes
    };
    assert_eq!(flashes(flash("a")), 0, "the bar opens");
    assert_eq!(flashes(flash("a")), 0, "the same, a minute later");
    assert_eq!(flashes(flash("b")), 1);
    assert_eq!(flashes(flash("b")), 1);
    assert_eq!(flashes(text("c")), 1, "it does not ask for it");
    assert_eq!(flashes(Value::Null), 1);
    assert_eq!(flashes(flash("c")), 2, "it comes back");
}

#[test]
fn only_a_widget_that_the_bar_shows_gives_a_line() {
    let (mut core, jours) = (core(), kind("jours"));
    core.set_bar_widgets(Vec::new());
    let refused = Err(BarError::NotWanted);
    assert_eq!(core.set_bar_line(&jours, &text("J-3")), refused);
    assert_eq!(core.set_bar_line(&kind("absent"), &text("J-3")), refused);
    assert!(!core.bar_stopped(&jours) && !core.bar_reload(&jours));
    assert_eq!(bar(&core).state, BarState::Waiting);
}

#[test]
fn the_views_run_for_the_good_widgets_of_the_bar_in_its_order() {
    let mut core = core();
    let mut broken = found("casse", 1, json!({}));
    broken.manifest = Err("widget.json n’est pas lisible.".into());
    core.set_external(vec![
        found("aa", 1, json!({})),
        found("bb", 1, json!({})),
        found("ailleurs", 1, json!({})),
        found("sans", 1, json!({ "bar": { "hint": "" } })),
        found("clock", 1, json!({})),
        broken,
        Found {
            folder: "tuile".into(),
            manifest: parse_manifest(
                "tuile",
                br#"{ "id": "tuile", "name": "T", "description": "D.", "sizes": ["small"] }"#,
            )
            .map_err(|e| e.to_string()),
            revision: 1,
        },
    ]);
    let chosen = ["bb", "clock", "casse", "sans", "tuile", "absent", "aa"];
    core.set_bar_widgets(chosen.map(kind).to_vec());
    assert_eq!(core.bar_views(), [kind("bb"), kind("aa")]);
    let external = core.snapshot().external;
    let bars = external.iter().filter(|w| w.bar.is_some());
    let ids: Vec<_> = bars.map(|w| w.id.as_str()).collect();
    assert_eq!(ids, ["aa", "ailleurs", "bb"], "the page needs the hint");
}

#[test]
fn new_files_an_uninstall_or_leaving_the_bar_forget_the_line() {
    let (mut core, jours) = (core(), kind("jours"));
    let files = |revision| vec![found("jours", revision, json!({}))];
    let show = |core: &mut Core| {
        core.set_bar_line(&jours, &text("J-3")).unwrap();
        assert_eq!(shown(core), "J-3");
    };
    show(&mut core);
    core.set_external(files(1));
    assert_eq!(shown(&core), "J-3", "nothing changed");
    core.set_external(files(2));
    assert_eq!(bar(&core).state, BarState::Waiting);

    show(&mut core);
    core.set_external(Vec::new());
    core.set_external(files(2));
    assert_eq!(bar(&core).state, BarState::Waiting);

    show(&mut core);
    core.set_bar_widgets(Vec::new());
    core.set_bar_widgets(vec![jours.clone()]);
    assert_eq!(bar(&core).state, BarState::Waiting);
}

#[test]
fn one_that_stopped_shows_no_line_until_it_is_loaded_again() {
    let (mut core, jours) = (core(), kind("jours"));
    core.set_bar_line(&jours, &text("J-3")).unwrap();
    assert!(core.bar_stopped(&jours));
    assert!(!core.bar_stopped(&jours));
    assert_eq!(bar(&core).state, BarState::Stopped);
    // Sent before its process ended.
    assert_eq!(core.set_bar_line(&jours, &text("J-2")), Ok(false));
    assert_eq!(bar(&core).state, BarState::Stopped);

    assert!(core.bar_reload(&jours));
    let again = bar(&core);
    assert_eq!((again.state, again.attempt), (BarState::Waiting, 1));
    core.set_bar_line(&jours, &flash("J-2")).unwrap();
    assert_eq!((shown(&core).as_str(), bar(&core).flashes), ("J-2", 0));

    core.bar_stopped(&jours);
    core.set_external(vec![found("jours", 2, json!({}))]);
    assert_eq!(bar(&core).state, BarState::Waiting, "new files are loaded");
}

#[test]
fn the_counts_never_go_back() {
    let (mut core, jours) = (core(), kind("jours"));
    core.bar_reload(&jours);
    core.set_bar_line(&jours, &text("a")).unwrap();
    core.set_bar_line(&jours, &flash("b")).unwrap();
    core.set_bar_widgets(Vec::new());
    core.set_bar_widgets(vec![jours]);
    let bar = bar(&core);
    // A bar that saw one flash would miss the next if the count began again.
    assert_eq!((bar.flashes, bar.attempt), (1, 1));
}

#[test]
fn a_menu_needs_a_program_and_a_program_an_agreement() {
    let jours = kind("jours");
    let mut line = text("J-3");
    line["menu"] = json!([{ "label": "Relancer", "action": "restart" }]);
    let menu = |core: &Core| match bar(core).state {
        BarState::Shown(line) => line.menu.len(),
        other => panic!("{other:?}"),
    };
    let mut core = core();
    core.set_bar_line(&jours, &line).unwrap();
    assert_eq!(menu(&core), 0);

    core.set_external(vec![found("jours", 2, json!({ "program": "a.exe" }))]);
    assert_eq!(core.bar_views(), [], "its view waits for the agreement");
    assert_eq!(core.set_bar_line(&jours, &line), Err(BarError::NotWanted));
    let seen = core.snapshot().external[0].access.clone().unwrap();
    core.allow_external(&jours, &seen).unwrap();
    assert_eq!(core.bar_views(), std::slice::from_ref(&jours));
    core.set_bar_line(&jours, &line).unwrap();
    assert_eq!(menu(&core), 1);

    core.forbid_external(&jours);
    assert_eq!(bar(&core).state, BarState::Waiting);
}

#[test]
fn nothing_of_a_line_is_stored() {
    let mut core = core();
    core.set_bar_line(&kind("jours"), &text("secret")).unwrap();
    let stored = serde_json::to_string(core.settings()).unwrap();
    assert!(!stored.contains("secret"));
}
