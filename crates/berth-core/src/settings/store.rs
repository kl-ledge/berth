//! Reading and writing the settings file.
//!
//! `load` never modifies a readable file except to move a corrupt one aside;
//! `save` is atomic.

use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use super::migrate::migrate;
use super::schema::{Settings, SettingsError};
use crate::SETTINGS_VERSION;

/// What `load` found on disk.
///
/// `Recovered` and `Newer` carry no settings: the caller decides what to run
/// with (normally [`Settings::first_run`]) and decides whether to save.
#[derive(Debug)]
pub enum LoadOutcome {
    /// A valid file, migrated and clamped.
    Loaded(Settings),
    /// No file exists yet.
    FirstRun,
    /// The file was unreadable as settings and has been renamed to `backup`;
    /// the original name no longer exists.
    Recovered {
        /// Where the corrupt file now lives.
        backup: PathBuf,
    },
    /// The file was written by a newer Berth and is left untouched.
    Newer {
        /// Schema version found in the file.
        found: u32,
    },
}

/// Loads settings from `path`.
///
/// # Errors
///
/// [`SettingsError::Io`] when the file cannot be read or a corrupt file cannot
/// be moved aside. Content problems are not errors: they yield `Recovered`.
pub fn load(path: &Path) -> Result<LoadOutcome, SettingsError> {
    let text = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(LoadOutcome::FirstRun),
        Err(e) => return Err(e.into()),
    };
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(&text) else {
        return recover(path);
    };
    let version = match value.get("version") {
        None => SETTINGS_VERSION,
        Some(v) => match v.as_u64().and_then(|n| u32::try_from(n).ok()) {
            Some(n) => n,
            None => return recover(path),
        },
    };
    if version > SETTINGS_VERSION {
        return Ok(LoadOutcome::Newer { found: version });
    }
    match migrate(value, version) {
        Ok(settings) => Ok(LoadOutcome::Loaded(settings)),
        Err(SettingsError::Io(e)) => Err(e.into()),
        Err(_) => recover(path),
    }
}

/// Moves the unreadable file to `<name>.bad-<unix seconds>` beside it.
fn recover(path: &Path) -> Result<LoadOutcome, SettingsError> {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let base = sibling(path, &format!(".bad-{secs}"));
    let mut backup = base.clone();
    let mut n = 1;
    while backup.exists() {
        backup = sibling(&base, &format!("-{n}"));
        n += 1;
    }
    fs::rename(path, &backup)?;
    Ok(LoadOutcome::Recovered { backup })
}

/// `path` with `suffix` appended to its file name.
fn sibling(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

/// Writes `settings` to `path` through a temporary file and a rename.
///
/// # Errors
///
/// [`SettingsError::Io`] on any filesystem failure, [`SettingsError::Json`]
/// if serialization fails.
pub fn save(path: &Path, settings: &Settings) -> Result<(), SettingsError> {
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        fs::create_dir_all(dir)?;
    }
    let tmp = sibling(path, ".tmp");
    let mut file = fs::File::create(&tmp)?;
    file.write_all(&serde_json::to_vec_pretty(settings)?)?;
    file.sync_all()?;
    drop(file);
    fs::rename(&tmp, path).inspect_err(|_| {
        let _ = fs::remove_file(&tmp);
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::layout::MonitorId;
    use crate::settings::Surface;

    fn file() -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        (dir, path)
    }

    fn backups(dir: &Path) -> Vec<PathBuf> {
        fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| {
                p.file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with("settings.json.bad-")
            })
            .collect()
    }

    #[test]
    fn save_then_load_round_trips() {
        let (_d, path) = file();
        let mut s = Settings::first_run(&MonitorId("m".into()));
        s.surface = Surface::Liquid;
        s.locked = true;
        save(&path, &s).unwrap();
        match load(&path).unwrap() {
            LoadOutcome::Loaded(got) => assert_eq!(got, s),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn missing_file_is_first_run() {
        let (_d, path) = file();
        assert!(matches!(load(&path).unwrap(), LoadOutcome::FirstRun));
    }

    #[test]
    fn missing_fields_take_defaults() {
        let (_d, path) = file();
        fs::write(&path, r#"{"version":1}"#).unwrap();
        match load(&path).unwrap() {
            LoadOutcome::Loaded(s) => {
                assert_eq!(s.surface, Surface::Opaque);
                assert_eq!(s.widget_pct, 100);
                assert!(s.instances.is_empty());
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn out_of_range_scale_is_clamped_on_load() {
        let (_d, path) = file();
        fs::write(&path, r#"{"version":1,"widgetPct":20}"#).unwrap();
        match load(&path).unwrap() {
            LoadOutcome::Loaded(s) => assert_eq!(s.widget_pct, 75),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn garbage_is_backed_up_and_recovered() {
        let (d, path) = file();
        fs::write(&path, "{{{").unwrap();
        let LoadOutcome::Recovered { backup } = load(&path).unwrap() else {
            panic!("expected Recovered");
        };
        assert_eq!(fs::read_to_string(&backup).unwrap(), "{{{");
        assert!(!path.exists());
        assert_eq!(backups(d.path()), vec![backup]);
    }

    #[test]
    fn truncated_file_is_recovered() {
        let (d, path) = file();
        let full = serde_json::to_string(&Settings::first_run(&MonitorId("m".into()))).unwrap();
        fs::write(&path, &full[..full.len() / 2]).unwrap();
        assert!(matches!(
            load(&path).unwrap(),
            LoadOutcome::Recovered { .. }
        ));
        assert_eq!(backups(d.path()).len(), 1);
    }

    #[test]
    fn wrongly_typed_field_is_recovered() {
        let (d, path) = file();
        fs::write(&path, r#"{"version":1,"widgetPct":"big"}"#).unwrap();
        assert!(matches!(
            load(&path).unwrap(),
            LoadOutcome::Recovered { .. }
        ));
        assert_eq!(backups(d.path()).len(), 1);
    }

    #[test]
    fn newer_version_is_reported_not_rewritten() {
        let (d, path) = file();
        let text = r#"{"version":99,"future":true}"#;
        fs::write(&path, text).unwrap();
        assert!(matches!(
            load(&path).unwrap(),
            LoadOutcome::Newer { found: 99 }
        ));
        assert_eq!(fs::read_to_string(&path).unwrap(), text);
        assert!(backups(d.path()).is_empty());
    }

    #[test]
    fn save_is_atomic() {
        let (d, path) = file();
        save(&path, &Settings::default()).unwrap();
        save(&path, &Settings::default()).unwrap();
        let names: Vec<_> = fs::read_dir(d.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, vec!["settings.json".to_string()]);
    }

    #[test]
    fn v1_file_loads_as_v3_without_being_rewritten() {
        let (_d, path) = file();
        let text = r#"{"version":1,"widgetPct":120}"#;
        fs::write(&path, text).unwrap();
        match load(&path).unwrap() {
            LoadOutcome::Loaded(s) => assert_eq!(s.version, 3),
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(fs::read_to_string(&path).unwrap(), text);
    }

    #[test]
    fn version_4_is_newer() {
        let (_d, path) = file();
        fs::write(&path, r#"{"version":4}"#).unwrap();
        assert!(matches!(
            load(&path).unwrap(),
            LoadOutcome::Newer { found: 4 }
        ));
    }

    #[test]
    fn v2_file_loads_as_v3_without_being_rewritten() {
        let (_d, path) = file();
        let text = r#"{"version":2,"barPct":120}"#;
        fs::write(&path, text).unwrap();
        match load(&path).unwrap() {
            LoadOutcome::Loaded(s) => assert_eq!(s.version, 3),
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(fs::read_to_string(&path).unwrap(), text);
    }
}
