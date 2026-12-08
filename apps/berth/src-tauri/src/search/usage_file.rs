//! `usage.json`: the opening counters of the search, on disk.
//!
//! It reads and writes the file; it neither counts nor ranks, which [`Usage`] does.
//! Saves go through one mutex of their own, never the search state's, so that two
//! openings in a row cannot write the shared temporary file at the same time.

use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

use berth_core::fs::write_atomic;
use berth_core::search::Usage;

use crate::log;

/// The counters file, behind the mutex that serializes its saves.
pub struct UsageFile {
    path: Mutex<PathBuf>,
}

impl UsageFile {
    /// The counters file at `path`.
    pub fn new(path: PathBuf) -> UsageFile {
        UsageFile {
            path: Mutex::new(path),
        }
    }

    /// Reads the counters; a missing file is a first start, and an unreadable one starts
    /// from zero too, but the run log says so.
    pub fn load(&self) -> Usage {
        let path = self.path.lock().unwrap_or_else(PoisonError::into_inner);
        let unreadable = match fs::read_to_string(&*path) {
            Ok(text) => match Usage::from_json(&text) {
                Some(usage) => return usage,
                None => String::from("unreadable"),
            },
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Usage::default(),
            Err(e) => e.to_string(),
        };
        log::line(&format!("search: usage.json: {unreadable}, counters reset"));
        Usage::default()
    }

    /// Waits for any other save to end, then writes the JSON `count` gives, if any.
    ///
    /// `count` runs under the save mutex, so that the count and its JSON are taken in
    /// the order of the writes and the file never goes back to an older count.
    ///
    /// # Errors
    /// When the folder, the temporary file or the rename fails.
    pub fn save(&self, count: impl FnOnce() -> Option<String>) -> io::Result<()> {
        let path = self.path.lock().unwrap_or_else(PoisonError::into_inner);
        match count() {
            Some(json) => write_atomic(&path, json.as_bytes()),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn concurrent_saves_leave_a_readable_file() {
        let dir = std::env::temp_dir().join(format!("berth-usage-{}", std::process::id()));
        let file = UsageFile::new(dir.join("usage.json"));
        assert_eq!(file.load(), Usage::default());
        thread::scope(|scope| {
            let saves: Vec<_> = (0..8)
                .map(|i| {
                    let file = &file;
                    scope.spawn(move || {
                        let mut usage = Usage::default();
                        usage.record(&format!("app:{i}"));
                        file.save(|| Some(usage.to_json()))
                    })
                })
                .collect();
            for save in saves {
                save.join().unwrap().unwrap();
            }
        });
        assert_eq!(file.load().counts.len(), 1);
        assert!(!dir.join("usage.json.tmp").exists());
        let _ = fs::remove_dir_all(&dir);
    }
}
