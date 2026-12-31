//! The manifests written out in `docs/external-widgets.md`: whoever copies one must get a widget
//! that Berth accepts.

use berth_core::external::{parse_packed, Manifest, SettingKind};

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
