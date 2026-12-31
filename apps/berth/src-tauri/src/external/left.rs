//! The widgets whose secrets Windows refused to delete, in a file of their own: the settings may
//! be lost or put back, and a widget without agreement there proves nothing.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::PathBuf;

use berth_core::fs::write_atomic;
use berth_core::layout::WidgetKind;

/// See the module. Whoever changes it holds the vault's lock.
pub struct Left(PathBuf);

impl Left {
    /// The list kept in the file `path`, made when there is something to write.
    pub fn new(path: PathBuf) -> Self {
        Self(path)
    }

    /// The widgets listed; none when the file cannot be read.
    pub fn all(&self) -> BTreeSet<WidgetKind> {
        let read = fs::read(&self.0).unwrap_or_default();
        let ids: Vec<String> = serde_json::from_slice(&read).unwrap_or_default();
        ids.iter().filter_map(|id| WidgetKind::parse(id)).collect()
    }

    /// Adds `kind`, or takes it away. A failure is logged: an agreement given anew to a widget
    /// of that name deletes its secrets all the same.
    pub fn set(&self, kind: &WidgetKind, listed: bool) {
        let mut all = self.all();
        let changed = if listed {
            all.insert(kind.clone())
        } else {
            all.remove(kind)
        };
        if changed {
            if let Err(e) = self.write(&all) {
                crate::log::line(&format!("external widgets: secrets left: {e}"));
            }
        }
    }

    fn write(&self, all: &BTreeSet<WidgetKind>) -> io::Result<()> {
        let ids: Vec<_> = all.iter().map(WidgetKind::as_str).collect();
        write_atomic(&self.0, &serde_json::to_vec(&ids)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_read_again_and_a_broken_file_lists_nothing() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("run").join("left.json");
        let kind = |id| WidgetKind::parse(id).unwrap();
        let left = Left::new(path.clone());
        assert!(left.all().is_empty());
        left.set(&kind("jeu"), false);
        assert!(!path.exists(), "nothing to say");
        left.set(&kind("jeu"), true);
        left.set(&kind("autre"), true);
        left.set(&kind("jeu"), true);
        let all = Left::new(path.clone()).all();
        assert_eq!(all, [kind("autre"), kind("jeu")].into());
        left.set(&kind("jeu"), false);
        assert_eq!(left.all(), [kind("autre")].into());
        fs::write(&path, "[").unwrap();
        assert!(left.all().is_empty());
        left.set(&kind("jeu"), true);
        assert_eq!(left.all(), [kind("jeu")].into());
    }
}
