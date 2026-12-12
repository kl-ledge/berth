//! The last profile read, kept on disk so the tile has something to show
//! while the League client is closed.

use std::fs;
use std::io;
use std::path::Path;

use super::LolView;

const FILE: &str = "profile.json";

/// Reads `dir/profile.json`; `None` when it is missing or unreadable.
pub fn load(dir: &Path) -> Option<LolView> {
    let text = fs::read_to_string(dir.join(FILE)).ok()?;
    serde_json::from_str(&text).ok()
}

/// Writes `dir/profile.json`, creating `dir`; goes through a temp file and a rename.
pub fn save(dir: &Path, view: &LolView) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let text = serde_json::to_string(view).map_err(io::Error::other)?;
    let tmp = dir.join(format!("{FILE}.tmp"));
    fs::write(&tmp, text)?;
    fs::rename(&tmp, dir.join(FILE))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_round_trips() {
        let dir = tempfile::tempdir().unwrap();
        let sub = dir.path().join("lol");
        let view = LolView::unset();
        save(&sub, &view).unwrap();
        assert_eq!(load(&sub), Some(view));
    }

    #[test]
    fn cache_ignores_a_corrupt_file() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join(FILE), "{\"state\":").unwrap();
        assert_eq!(load(dir.path()), None);
    }

    #[test]
    fn cache_of_an_old_shape_is_none() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join(FILE), r#"{"state":"profile"}"#).unwrap();
        assert_eq!(load(dir.path()), None);
    }

    #[test]
    fn cache_missing_dir_is_none() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(load(&dir.path().join("nope")), None);
    }
}
