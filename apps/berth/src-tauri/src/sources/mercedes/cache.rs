//! The Mercedes widget's disk cache: `last.json`, the view last read (or the
//! reauth one), and nothing else: no id, no e-mail, no token.

use std::io;
use std::path::{Path, PathBuf};

use berth_core::mercedes::MercedesView;

/// Where the view is kept.
pub(super) fn path() -> PathBuf {
    berth_shell::cache_dir("mercedes").join("last.json")
}

/// The view stored at `path`; `None` when there is none or it cannot be read.
pub(super) fn load(path: &Path) -> Option<MercedesView> {
    serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()
}

/// Stores `view` at `path`, its folder created when needed, through a
/// temporary file so that a crash never leaves half a file.
///
/// # Errors
///
/// The folder or the file cannot be written.
pub(super) fn save(path: &Path, view: &MercedesView) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let text = serde_json::to_string(view).map_err(io::Error::other)?;
    let partial = path.with_extension("json.part");
    std::fs::write(&partial, text)?;
    std::fs::rename(&partial, path)
}

/// Deletes the view at `path`; nothing to delete is not an error.
///
/// # Errors
///
/// The file exists and cannot be deleted.
pub(super) fn remove(path: &Path) -> io::Result<()> {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        done => done,
    }
}

#[cfg(test)]
mod tests {
    use berth_core::mercedes::{reauth, unset_view, Charge, ViewState};

    use super::*;

    fn read_view() -> MercedesView {
        MercedesView {
            state: ViewState::Ready,
            car: "EQA 250+".to_owned(),
            soc: Some(72),
            charge: Some(Charge::Charging),
            end_time: Some("10:49".to_owned()),
            fetched_at: Some(1_766_000_000_000),
            ..unset_view()
        }
    }

    #[test]
    fn a_view_survives_a_restart() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("mercedes").join("last.json");
        assert_eq!(load(&path), None);
        save(&path, &read_view()).unwrap();
        assert_eq!(load(&path), Some(read_view()));
        save(&path, &reauth(read_view())).unwrap();
        assert_eq!(load(&path).map(|v| v.state), Some(ViewState::Reauth));
    }

    #[test]
    fn the_file_holds_the_view_only() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("last.json");
        save(&path, &read_view()).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&text).unwrap(),
            serde_json::to_value(read_view()).unwrap()
        );
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn a_bad_file_is_no_view_and_removing_nothing_is_fine() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("last.json");
        std::fs::write(&path, "{not json").unwrap();
        assert_eq!(load(&path), None);
        remove(&path).unwrap();
        assert!(!path.exists());
        remove(&path).unwrap();
    }
}
