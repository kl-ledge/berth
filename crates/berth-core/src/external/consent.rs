//! What a widget needs the person's agreement for, and what an agreement given covers.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::Manifest;

/// What a widget asks to be allowed, and what the person agreed to.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Access {
    /// The program it runs, as its manifest names it.
    pub program: Option<String>,
    /// The settings that give something away: `place:<id>`, `secret:<id>` and
    /// `account:<id>:<fields>`.
    pub settings: BTreeSet<String>,
}

impl Access {
    /// What the widget asks; `None` when it needs no agreement.
    pub fn of(manifest: &Manifest) -> Option<Self> {
        let program = manifest.program.as_ref()?;
        Some(Self {
            program: Some(program.path.clone()),
            settings: BTreeSet::new(),
        })
    }

    /// Whether this agreement holds for `wanted`: the same program or none, and no setting
    /// it did not name.
    pub fn covers(&self, wanted: &Self) -> bool {
        (wanted.program.is_none() || wanted.program == self.program)
            && wanted.settings.is_subset(&self.settings)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn access(program: Option<&str>, settings: &[&str]) -> Access {
        Access {
            program: program.map(str::to_owned),
            settings: settings.iter().map(|&s| s.to_owned()).collect(),
        }
    }

    #[test]
    fn an_agreement_covers_what_was_seen_and_less() {
        let given = access(Some("a.exe"), &["place:lieu", "secret:cle"]);
        assert!(given.covers(&given));
        assert!(given.covers(&access(Some("a.exe"), &["place:lieu"])));
        assert!(given.covers(&access(None, &["place:lieu"])));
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
        let given = access(Some("a.exe"), &["secret:cle", "place:lieu"]);
        let written = r#"{"program":"a.exe","settings":["place:lieu","secret:cle"]}"#;
        assert_eq!(serde_json::to_string(&given).unwrap(), written);
        assert_eq!(serde_json::from_str::<Access>(written).unwrap(), given);
    }
}
