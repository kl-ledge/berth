//! The manifests written out in `docs/external-widgets.md`: whoever copies one must get a widget
//! that Berth accepts.

use berth_core::external::{bar, parse_packed, Manifest, SettingKind};

const GUIDE: &str = include_str!("../../../docs/external-widgets.md");

/// The whole manifests of the guide; its other JSON blocks show one field alone.
fn manifests() -> Vec<Manifest> {
    let blocks = GUIDE.split("```json\n").skip(1);
    blocks
        .filter_map(|rest| rest.split("```").next())
        .filter(|json| json.starts_with('{'))
        .map(|json| parse_packed(json.as_bytes()).unwrap_or_else(|line| panic!("{line}\n{json}")))
        .collect()
}

#[test]
fn every_manifest_of_the_guide_is_accepted() {
    assert!(manifests().len() >= 3);
}

#[test]
fn one_of_them_uses_every_field_of_format_3() {
    let full = |manifest: &Manifest| {
        let settings = &manifest.settings;
        manifest.note.is_some()
            && settings.iter().any(|setting| setting.help.is_some())
            && settings.iter().any(|setting| !setting.when.is_empty())
            && settings.iter().any(|setting| {
                matches!(
                    &setting.kind,
                    SettingKind::Number {
                        slider: true,
                        step: Some(_),
                        unit: Some(_),
                        ..
                    }
                )
            })
    };
    assert!(manifests().iter().any(full));
}

#[test]
fn one_of_them_runs_a_program() {
    assert!(manifests()
        .iter()
        .any(|manifest| manifest.program.is_some()));
}

/// Whoever copies an example from the guide gets the one that was tried.
#[test]
fn the_examples_are_written_out_as_their_files_are() {
    let examples = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/widgets");
    for name in [
        "compte-a-rebours/widget.json",
        "compte-a-rebours/view.js",
        "disque/widget.json",
        "disque/disque.ps1",
        "disque/view.js",
    ] {
        let file = std::fs::read_to_string(format!("{examples}/{name}")).unwrap();
        // Git may have written the files with Windows' line ends, the guide too.
        let [file, guide] = [&file, GUIDE].map(|text| text.replace("\r\n", "\n"));
        let block = format!("\n{}\n```", file.trim());
        assert!(guide.contains(&block), "{name} is not as in the guide");
    }
}

/// The line that the countdown's `bar` returns: `exampleLine.test.ts` checks that it still does.
#[test]
fn the_line_of_the_countdown_is_read() {
    let line = include_str!("fixtures/countdown-line.json");
    let read = bar::read(&serde_json::from_str(line).unwrap());
    let line = read.unwrap().expect("a line to show").line;
    assert_eq!(line.parts.len(), 2);
    assert_eq!(line.title.as_deref(), Some("Vacances : samedi 13 février"));
}

/// The line that the disks' `bar` returns, checked by `exampleLine.test.ts` too.
#[test]
fn the_line_of_the_disks_is_read_with_its_menu() {
    let line = include_str!("fixtures/disks-line.json");
    let read = bar::read(&serde_json::from_str(line).unwrap());
    let line = read.unwrap().expect("a line to show").line;
    assert_eq!(line.parts.len(), 3);
    assert_eq!(line.menu[0].action, "measure");
}

#[test]
fn the_widget_of_the_bar_s_acceptance_list_is_accepted() {
    let manifest = include_str!("../../../docs/recette/essai-barre/widget.json");
    let read = parse_packed(manifest.as_bytes()).unwrap_or_else(|line| panic!("{line}"));
    assert!(read.bar.is_some());
}
