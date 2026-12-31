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
        self.read().unwrap_or_default()
    }

    /// The widgets listed; none without a file, or when it holds something else.
    fn read(&self) -> io::Result<BTreeSet<WidgetKind>> {
        let read = match fs::read(&self.0) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Vec::new(),
            read => read?,
        };
        let ids: Vec<String> = serde_json::from_slice(&read).unwrap_or_default();
        Ok(ids.iter().filter_map(|id| WidgetKind::parse(id)).collect())
    }

    /// Adds `kind`, or takes it away. A failure is logged: an agreement given anew to a widget
    /// of that name deletes its secrets all the same.
    pub fn set(&self, kind: &WidgetKind, listed: bool) {
        if let Err(e) = self.change(kind, listed) {
            crate::log::line(&format!("external widgets: secrets left: {e}"));
        }
    }

    /// Writes nothing over a list that it could not read: the others in it would be lost.
    fn change(&self, kind: &WidgetKind, listed: bool) -> io::Result<()> {
        let mut all = self.read()?;
        let changed = if listed {
            all.insert(kind.clone())
        } else {
            all.remove(kind)
        };
        if changed {
            self.write(&all)?;
        }
        Ok(())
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

    /// Has `then` run while the file at `path` cannot be read.
    #[cfg(unix)]
    fn unreadable(path: &std::path::Path, then: impl FnOnce()) {
        use std::os::unix::fs::PermissionsExt;
        let allow = |mode| fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
        allow(0);
        then();
        allow(0o600);
    }

    /// As above: another program holds it, and would let it be replaced.
    #[cfg(windows)]
    fn unreadable(path: &std::path::Path, then: impl FnOnce()) {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_SHARE_DELETE: u32 = 4;
        let mut options = fs::OpenOptions::new();
        let held = options.read(true).share_mode(FILE_SHARE_DELETE).open(path);
        let held = held.unwrap();
        then();
        drop(held);
    }

    #[test]
    fn a_file_held_for_a_moment_loses_no_widget() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("left.json");
        let kind = |id| WidgetKind::parse(id).unwrap();
        let left = Left::new(path.clone());
        left.set(&kind("jeu"), true);
        unreadable(&path, || {
            assert!(fs::read(&path).is_err());
            left.set(&kind("autre"), true);
        });
        assert_eq!(left.all(), [kind("jeu")].into());
        left.set(&kind("autre"), true);
        assert_eq!(left.all(), [kind("autre"), kind("jeu")].into());
    }
}
