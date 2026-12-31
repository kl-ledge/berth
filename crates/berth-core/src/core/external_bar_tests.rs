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

/// The line that the view loaded now gives.
fn give(core: &mut Core, kind: &WidgetKind, line: &Value) -> Result<bool, BarError> {
    let (revision, attempt) = loaded(core, kind);
    core.set_bar_line(kind, revision, attempt, line)
}

/// The revision and the attempt that the bar loads the view of `kind` with.
fn loaded(core: &Core, kind: &WidgetKind) -> (u32, u32) {
    let external = core.snapshot().external;
    let widget = external.iter().find(|w| w.id == kind.as_str());
    widget.map_or((0, 0), |w| {
        (w.revision, w.bar.as_ref().map_or(0, |bar| bar.attempt))
    })
}

/// Ends the view of `kind` that the bar runs now.
fn stop(core: &mut Core, kind: &WidgetKind) -> bool {
    let (revision, attempt) = core.bar_view(kind).expect("the bar runs it");
    core.bar_stopped(kind, revision, attempt)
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
    assert_eq!(give(&mut core, &jours, &text("J-3")), Ok(true));
    assert_eq!(shown(&core), "J-3");
    let before = core.snapshot();
    assert_eq!(give(&mut core, &jours, &text("J-3")), Ok(false));
    assert_eq!(core.snapshot(), before);
    assert_eq!(give(&mut core, &jours, &text("J-2")), Ok(true));
    assert_eq!(shown(&core), "J-2");
}

#[test]
fn a_wrong_line_keeps_the_last_good_one() {
    let (mut core, jours) = (core(), kind("jours"));
    let bad = Err(BarError::Bad(BadLine { field: "parts" }));
    assert_eq!(give(&mut core, &jours, &json!({ "parts": [] })), bad);
    assert_eq!(bar(&core).state, BarState::Waiting);
    give(&mut core, &jours, &text("J-3")).unwrap();
    assert_eq!(give(&mut core, &jours, &json!({ "parts": [] })), bad);
    assert_eq!(shown(&core), "J-3");
}

#[test]
fn null_hides_it_until_the_next_line() {
    let (mut core, jours) = (core(), kind("jours"));
    assert_eq!(give(&mut core, &jours, &Value::Null), Ok(true));
    assert_eq!(bar(&core).state, BarState::Hidden);
    assert_eq!(give(&mut core, &jours, &Value::Null), Ok(false));
    assert_eq!(give(&mut core, &jours, &text("J-3")), Ok(true));
    assert_eq!(shown(&core), "J-3");
}

#[test]
fn it_flashes_for_a_new_line_and_not_for_the_first_one() {
    let (mut core, jours) = (core(), kind("jours"));
    let mut flashes = |line: Value| {
        give(&mut core, &jours, &line).unwrap();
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
    assert_eq!(give(&mut core, &jours, &text("J-3")), refused);
    assert_eq!(give(&mut core, &kind("absent"), &text("J-3")), refused);
    assert_eq!(core.bar_view(&jours), None);
    assert!(!core.bar_stopped(&jours, 1, 0) && !core.bar_reload(&jours));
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
        give(core, &jours, &text("J-3")).unwrap();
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
    give(&mut core, &jours, &text("J-3")).unwrap();
    assert!(stop(&mut core, &jours));
    assert!(!stop(&mut core, &jours));
    assert_eq!(bar(&core).state, BarState::Stopped);
    // Sent before its process ended.
    assert_eq!(give(&mut core, &jours, &text("J-2")), Ok(false));
    assert_eq!(bar(&core).state, BarState::Stopped);

    assert!(core.bar_reload(&jours));
    let again = bar(&core);
    assert_eq!((again.state, again.attempt), (BarState::Waiting, 1));
    give(&mut core, &jours, &flash("J-2")).unwrap();
    assert_eq!((shown(&core).as_str(), bar(&core).flashes), ("J-2", 0));

    stop(&mut core, &jours);
    core.set_external(vec![found("jours", 2, json!({}))]);
    assert_eq!(bar(&core).state, BarState::Waiting, "new files are loaded");
}

#[test]
fn the_counts_never_go_back() {
    let (mut core, jours) = (core(), kind("jours"));
    core.bar_reload(&jours);
    give(&mut core, &jours, &text("a")).unwrap();
    give(&mut core, &jours, &flash("b")).unwrap();
    core.set_bar_widgets(Vec::new());
    core.set_bar_widgets(vec![jours]);
    let bar = bar(&core);
    // A bar that saw one flash would miss the next if the count began again.
    // One for the reload, one for the return in the bar.
    assert_eq!((bar.flashes, bar.attempt), (1, 2));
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
    give(&mut core, &jours, &line).unwrap();
    assert_eq!(menu(&core), 0);

    core.set_external(vec![found("jours", 2, json!({ "program": "a.exe" }))]);
    assert_eq!(core.bar_views(), [], "its view waits for the agreement");
    assert_eq!(give(&mut core, &jours, &line), Err(BarError::NotWanted));
    let seen = core.snapshot().external[0].access.clone().unwrap();
    core.allow_external(&jours, &seen).unwrap();
    assert_eq!(core.bar_views(), std::slice::from_ref(&jours));
    give(&mut core, &jours, &line).unwrap();
    assert_eq!(menu(&core), 1);

    core.forbid_external(&jours);
    assert_eq!(bar(&core).state, BarState::Waiting);
}

#[test]
fn nothing_of_a_line_is_stored() {
    let mut core = core();
    give(&mut core, &kind("jours"), &text("secret")).unwrap();
    let stored = serde_json::to_string(core.settings()).unwrap();
    assert!(!stored.contains("secret"));
}

#[test]
fn a_line_of_a_former_view_is_refused() {
    let jours = kind("jours");
    let late = |core: &mut Core, (revision, attempt): (u32, u32)| {
        let before = core.snapshot();
        let answer = core.set_bar_line(&jours, revision, attempt, &text("old"));
        assert_eq!(answer, Err(BarError::NotWanted));
        assert_eq!(core.snapshot(), before);
    };

    let mut core = core();
    let first = loaded(&core, &jours);
    core.set_external(vec![found("jours", 2, json!({}))]);
    late(&mut core, first);
    assert_eq!(bar(&core).state, BarState::Waiting);

    let second = loaded(&core, &jours);
    core.bar_reload(&jours);
    late(&mut core, second);

    // It never spoke, left the bar and came back.
    let third = loaded(&core, &jours);
    core.set_bar_widgets(Vec::new());
    core.set_bar_widgets(vec![jours.clone()]);
    late(&mut core, third);

    // Uninstalled, then installed with the same files.
    let fourth = loaded(&core, &jours);
    core.set_external(Vec::new());
    core.set_external(vec![found("jours", 2, json!({}))]);
    late(&mut core, fourth);

    give(&mut core, &jours, &text("new")).unwrap();
    assert_eq!(shown(&core), "new");
}

#[test]
fn a_line_from_before_the_agreement_came_back_is_refused() {
    let (mut core, jours) = (core(), kind("jours"));
    core.set_external(vec![found("jours", 2, json!({ "program": "a.exe" }))]);
    let seen = core.snapshot().external[0].access.clone().unwrap();
    core.allow_external(&jours, &seen).unwrap();
    let before = loaded(&core, &jours);
    core.forbid_external(&jours);
    core.allow_external(&jours, &seen).unwrap();
    let late = core.set_bar_line(&jours, before.0, before.1, &text("old"));
    assert_eq!(late, Err(BarError::NotWanted));

    // Said again, the agreement loads nothing again.
    let now = loaded(&core, &jours);
    core.allow_external(&jours, &seen).unwrap();
    assert_eq!(loaded(&core, &jours), now);
}

#[test]
fn a_program_installed_again_gives_no_line_before_the_new_agreement() {
    let (mut core, jours) = (core(), kind("jours"));
    core.set_external(vec![found("jours", 1, json!({ "program": "a.ps1" }))]);
    let access = core.snapshot().external[0].access.clone().unwrap();
    core.allow_external(&jours, &access).unwrap();
    give(&mut core, &jours, &text("J-3")).unwrap();
    let stood = core.ask_external_again(&jours).unwrap();
    assert_eq!(bar(&core).state, BarState::Waiting);
    assert_eq!(
        give(&mut core, &jours, &text("J-2")),
        Err(BarError::NotWanted)
    );
    core.allow_external(&jours, &access).unwrap();
    give(&mut core, &jours, &text("J-1")).unwrap();
    assert_eq!(shown(&core), "J-1");
    // The install failed: its former folder is back, and its view is loaded again.
    let folder = found("jours", 1, json!({ "program": "a.ps1" })).manifest;
    let (_, former) = loaded(&core, &jours);
    core.ask_external_again(&jours);
    core.undo_asking(&jours, &stood, folder.ok().as_ref());
    assert_ne!(loaded(&core, &jours).1, former);
    give(&mut core, &jours, &text("J-0")).unwrap();
    assert_eq!(shown(&core), "J-0");
}

#[test]
fn a_dead_page_takes_every_line_with_it() {
    let (mut core, jours) = (core(), kind("jours"));
    give(&mut core, &jours, &text("J-3")).unwrap();
    let former = loaded(&core, &jours);
    assert!(core.is_bar_view(&jours, former.0, former.1));
    assert!(core.bar_views_gone());
    assert_eq!(bar(&core).state, BarState::Waiting);
    assert!(!core.is_bar_view(&jours, former.0, former.1));
    // One that was stopped has a new page to run in too.
    stop(&mut core, &jours);
    assert!(core.bar_views_gone());
    assert_eq!(bar(&core).state, BarState::Waiting);
    core.set_bar_widgets(Vec::new());
    assert!(!core.bar_views_gone(), "nothing runs");
    let (revision, attempt) = loaded(&core, &jours);
    assert!(!core.is_bar_view(&jours, revision, attempt));
}

#[test]
fn a_line_read_for_the_settings_is_kept_nowhere() {
    let (mut core, jours) = (core(), kind("jours"));
    core.set_bar_widgets(Vec::new());
    let mut line = text("J-3");
    line["menu"] = json!([{ "label": "Ouvrir", "action": "open" }]);
    let read = core.read_bar_line(&jours, &line).unwrap().unwrap();
    assert!(read.parts.len() == 1 && read.menu.is_empty(), "no program");
    assert_eq!(core.read_bar_line(&jours, &Value::Null), Ok(None));
    let wrong = core.read_bar_line(&jours, &json!({ "parts": [] }));
    assert_eq!(wrong, Err(BadLine { field: "parts" }));
    assert_eq!(
        serde_json::to_value(wrong.unwrap_err()).unwrap(),
        json!({ "field": "parts" })
    );
    assert_eq!(bar(&core).state, BarState::Waiting);
    core.set_external(vec![found("jours", 2, json!({ "program": "a.ps1" }))]);
    let read = core.read_bar_line(&jours, &line).unwrap().unwrap();
    assert_eq!(read.menu.len(), 1);
}

#[test]
fn only_the_view_that_was_stuck_is_taken_for_ended() {
    let (mut core, jours) = (core(), kind("jours"));
    let former = core.bar_view(&jours).unwrap();
    assert_eq!(former, loaded(&core, &jours));
    // Loaded again, then its files changed, while the process was being ended.
    core.bar_reload(&jours);
    assert!(!core.bar_stopped(&jours, former.0, former.1));
    let former = core.bar_view(&jours).unwrap();
    core.set_external(vec![found("jours", 2, json!({}))]);
    assert!(!core.bar_stopped(&jours, former.0, former.1));
    assert_eq!(bar(&core).state, BarState::Waiting);
    give(&mut core, &jours, &text("J-3")).unwrap();
    assert_eq!(shown(&core), "J-3");
}

#[test]
fn a_view_that_stopped_needs_the_window_until_it_leaves_the_bar() {
    let (mut core, jours) = (core(), kind("jours"));
    stop(&mut core, &jours);
    assert_eq!(core.bar_views(), [jours]);
    core.set_bar_widgets(Vec::new());
    assert!(core.bar_views().is_empty());
}

#[test]
fn a_view_that_gave_nothing_yet_is_not_known_to_run() {
    let (mut core, jours) = (core(), kind("jours"));
    let view = core.bar_view(&jours);
    assert_eq!(core.bar_running(&jours), None, "maybe not loaded yet");
    give(&mut core, &jours, &Value::Null).unwrap();
    assert_eq!(core.bar_running(&jours), view, "it answered");
    give(&mut core, &jours, &text("J-3")).unwrap();
    assert_eq!(core.bar_running(&jours), view);
    core.bar_views_gone();
    assert_eq!(core.bar_running(&jours), None, "its window waits");
}

/// Agrees to all that « jours » asks for.
fn agree(core: &mut Core) {
    let seen = core.snapshot().external[0].access.clone().unwrap();
    core.allow_external(&kind("jours"), &seen).unwrap();
}

#[test]
fn a_program_is_wanted_for_the_bar_without_a_tile() {
    let (mut core, jours) = (core(), kind("jours"));
    let wanted = |core: &Core| core.external_programs()[0].placed;
    core.set_external(vec![found("jours", 1, json!({ "program": "a.exe" }))]);
    agree(&mut core);
    assert!(wanted(&core));
    core.set_bar_widgets(Vec::new());
    assert!(!wanted(&core));

    // Chosen for the bar, it no longer has anything to show there.
    core.set_bar_widgets(vec![jours]);
    let without = json!({
        "format": 4, "id": "jours", "name": "Jours", "description": "D.", "sizes": ["small"],
        "program": "a.exe",
    });
    let manifest = parse_manifest("jours", without.to_string().as_bytes()).unwrap();
    core.set_external(vec![Found {
        manifest: Ok(manifest),
        ..found("jours", 2, json!({}))
    }]);
    assert!(!wanted(&core));
}

#[test]
fn only_an_action_that_the_menu_offers_may_be_asked_for() {
    let (mut core, jours) = (core(), kind("jours"));
    core.set_external(vec![found("jours", 1, json!({ "program": "a.exe" }))]);
    agree(&mut core);
    let mut line = text("J-3");
    line["menu"] = json!([
        { "label": "Un", "action": "open", "payload": { "a": 1, "b": 2 } },
        { "label": "Deux", "action": "open", "payload": 2, "disabled": true },
        { "label": "Relancer", "action": "restart" },
    ]);
    assert!(!core.offers_bar_action(&jours, "restart", &Value::Null));
    give(&mut core, &jours, &line).unwrap();
    let offers = |core: &Core, action: &str, payload: Value| {
        core.offers_bar_action(&kind("jours"), action, &payload)
    };
    assert!(offers(&core, "open", json!({ "b": 2, "a": 1 })));
    assert!(offers(&core, "restart", Value::Null));
    assert!(!offers(&core, "open", json!(2)), "disabled");
    assert!(!offers(&core, "open", json!(3)), "another payload");
    assert!(!offers(&core, "delete", Value::Null));
    assert!(!core.offers_bar_action(&kind("autre"), "restart", &Value::Null));

    give(&mut core, &jours, &text("J-2")).unwrap();
    assert!(!offers(&core, "restart", Value::Null), "the last line only");
    give(&mut core, &jours, &line).unwrap();
    stop(&mut core, &jours);
    assert!(!offers(&core, "restart", Value::Null), "its view was ended");
    core.bar_reload(&jours);
    give(&mut core, &jours, &line).unwrap();
    assert!(offers(&core, "restart", Value::Null));
    core.forbid_external(&jours);
    assert!(!offers(&core, "restart", Value::Null));
}
