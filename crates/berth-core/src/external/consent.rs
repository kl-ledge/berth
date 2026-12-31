//! What a widget needs the person's agreement for, and what an agreement given covers.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::{Manifest, SettingKind, SettingSpec};

/// What a widget asks to be allowed, and what the person agreed to.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Access {
    /// The program it runs, as its manifest names it.
    pub program: Option<String>,
    /// The settings that give something away: `place:<id>`, `secret:<id>` and
    /// `account:<id>:<fields>`, whatever the order of the fields.
    pub settings: BTreeSet<String>,
    /// The version of the widget, as its manifest writes it.
    #[serde(default)]
    pub version: Option<String>,
}

/// The agreement that the person gave a widget, until they withdraw it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Agreement {
    /// What they were shown.
    #[serde(flatten)]
    pub access: Access,
    /// Whether it still stands, when it names a program. Not once the widget was installed
    /// again, even without its program, nor for one given before versions were kept: it is
    /// asked again, and nothing of the widget's is lost meanwhile.
    #[serde(default)]
    pub confirmed: bool,
}

impl Agreement {
    /// Whether the widget may run with this agreement, now that it asks for `wanted`.
    pub fn covers(&self, wanted: &Access) -> bool {
        let program = self.access.program.is_some() || wanted.program.is_some();
        (self.confirmed || !program) && self.access.covers(wanted)
    }
}

impl Access {
    /// What the widget asks; `None` when it needs no agreement.
    pub fn of(manifest: &Manifest) -> Option<Self> {
        let given_away = |spec: &SettingSpec| match &spec.kind {
            SettingKind::Place { .. } => Some(format!("place:{}", spec.id)),
            SettingKind::Secret { .. } => Some(format!("secret:{}", spec.id)),
            SettingKind::Account { fields } => {
                let fields: BTreeSet<_> = fields.iter().map(|field| field.name()).collect();
                let fields: Vec<_> = fields.into_iter().collect();
                Some(format!("account:{}:{}", spec.id, fields.join(",")))
            }
            _ => None,
        };
        // A view can leak its settings through the names it has Windows look up (ADR 0022), and
        // a place may be the person's home.
        let access = Self {
            program: manifest.program.as_ref().map(|p| p.path.clone()),
            settings: manifest.settings.iter().filter_map(given_away).collect(),
            version: manifest.version.clone(),
        };
        (access.program.is_some() || !access.settings.is_empty()).then_some(access)
    }

    /// Whether an agreement to this holds for `wanted`: no program, or the same in the same
    /// version, and no setting it did not name.
    pub fn covers(&self, wanted: &Self) -> bool {
        let same = || wanted.program == self.program && wanted.version == self.version;
        (wanted.program.is_none() || same()) && wanted.settings.is_subset(&self.settings)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::external::parse_manifest;

    fn access(program: Option<&str>, settings: &[&str]) -> Access {
        Access {
            program: program.map(str::to_owned),
            settings: settings.iter().map(|&s| s.to_owned()).collect(),
            version: Some("1.0".into()),
        }
    }

    #[test]
    fn a_place_asks_for_an_agreement_even_without_a_program() {
        let asked = |settings: serde_json::Value| {
            let manifest = serde_json::json!({
                "format": 4, "id": "meteo", "name": "M", "description": "D.", "sizes": ["small"],
                "version": "1.0", "settings": settings
            });
            Access::of(&parse_manifest("meteo", manifest.to_string().as_bytes()).unwrap())
        };
        let place = serde_json::json!([{ "id": "lieu", "label": "Lieu", "type": "place" }]);
        assert_eq!(asked(place), Some(access(None, &["place:lieu"])));
        assert_eq!(asked(serde_json::json!([])), None);
    }

    #[test]
    fn an_agreement_covers_what_was_seen_and_less() {
        let given = access(Some("a.exe"), &["place:lieu", "secret:cle"]);
        assert!(given.covers(&given));
        assert!(given.covers(&access(Some("a.exe"), &["place:lieu"])));
        assert!(given.covers(&access(None, &["place:lieu"])));
    }

    #[test]
    fn installed_again_without_the_program_it_had_it_asks_again() {
        let given = |program, confirmed| Agreement {
            access: access(program, &["place:lieu"]),
            confirmed,
        };
        let without = access(None, &["place:lieu"]);
        assert!(!given(Some("a.exe"), false).covers(&without));
        assert!(given(Some("a.exe"), true).covers(&without));
        assert!(given(None, false).covers(&without), "it never had one");
    }

    #[test]
    fn an_agreement_does_not_cover_anything_new() {
        let given = access(Some("a.exe"), &["account:compte:email"]);
        for wanted in [
            access(Some("b.exe"), &["account:compte:email"]),
            access(Some("a.exe"), &["account:compte:email", "place:lieu"]),
            access(Some("a.exe"), &["account:compte:email", "secret:cle"]),
            access(Some("a.exe"), &["account:compte:email,password"]),
            access(Some("a.exe"), &["account:autre:email"]),
        ] {
            assert!(!given.covers(&wanted), "{wanted:?}");
        }
        assert!(!access(None, &[]).covers(&access(Some("a.exe"), &[])));
    }

    #[test]
    fn an_agreement_is_written_in_one_way() {
        let given = Agreement {
            access: access(Some("a.exe"), &["secret:cle", "place:lieu"]),
            confirmed: true,
        };
        let written = r#"{"program":"a.exe","settings":["place:lieu","secret:cle"],"version":"1.0","confirmed":true}"#;
        assert_eq!(serde_json::to_string(&given).unwrap(), written);
        assert_eq!(serde_json::from_str::<Agreement>(written).unwrap(), given);
    }
}
