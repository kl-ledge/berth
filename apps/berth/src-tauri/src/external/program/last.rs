//! The last data of each program, for a view that opens.

use std::collections::BTreeMap;

use berth_core::layout::WidgetKind;
use serde_json::Value;

/// The last data of each program, with the revision of the files that the program came from.
#[derive(Debug, Default)]
pub struct Last(BTreeMap<WidgetKind, (u32, Value)>);

impl Last {
    /// Keeps `data`, given by the program of `kind` in its files' `revision`.
    pub fn keep(&mut self, kind: &WidgetKind, revision: u32, data: Value) {
        self.0.insert(kind.clone(), (revision, data));
    }

    /// The last data of the program of `kind`, if its files are still those of `revision`. The
    /// core knows of new files before the programs do.
    pub fn of(&self, kind: &WidgetKind, revision: u32) -> Option<Value> {
        let (of, data) = self.0.get(kind)?;
        (*of == revision).then(|| data.clone())
    }

    /// Forgets what the program of `kind` gave.
    pub fn forget(&mut self, kind: &WidgetKind) {
        self.0.remove(kind);
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn data_is_given_only_for_the_files_it_came_from() {
        let mut last = Last::default();
        let kind = |id: &str| WidgetKind::parse(id).unwrap();
        last.keep(&kind("jeu"), 1, json!(1));
        assert_eq!(last.of(&kind("jeu"), 1), Some(json!(1)));
        assert_eq!(last.of(&kind("jeu"), 2), None, "new files");
        assert_eq!(last.of(&kind("autre"), 1), None);
        last.keep(&kind("jeu"), 2, json!(2));
        assert_eq!(last.of(&kind("jeu"), 2), Some(json!(2)));
        last.forget(&kind("jeu"));
        assert_eq!(last.of(&kind("jeu"), 2), None);
    }
}
