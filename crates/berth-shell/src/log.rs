//! Run log at `run_dir()/berth.log`, shared by the app and its guard process: one line
//! per event, prefixed with the Unix time in seconds.
//!
//! A line that would take the file past [`LOG_CAP`] first renames it `berth.log.1`,
//! replacing the previous one. Logging never fails the caller: a line that cannot be
//! written is dropped.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::paths::run_dir;

/// Size in bytes past which the log starts a new file.
pub const LOG_CAP: u64 = 1024 * 1024;

/// Appends `message` to the run log.
pub fn log_line(message: &str) {
    let dir = log_dir();
    let _ = fs::create_dir_all(&dir);
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    append(
        &dir.join("berth.log"),
        &format!("{secs} {message}\n"),
        LOG_CAP,
    );
}

/// Where the run log is: `run_dir()`, except in this crate's tests, which write to a
/// folder of their own under the temporary folder.
fn log_dir() -> PathBuf {
    if cfg!(test) {
        std::env::temp_dir().join("berth-shell-tests")
    } else {
        run_dir()
    }
}

/// Appends `line` to `path` in a single write, so that the app and the guard never
/// interleave within a line; rotates first when the file would pass `cap`.
fn append(path: &Path, line: &str, cap: u64) {
    let full = fs::metadata(path).is_ok_and(|m| m.len() + line.len() as u64 > cap);
    if full {
        let _ = fs::rename(path, rotated(path));
    }
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = file.write_all(line.as_bytes());
    }
}

fn rotated(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".1");
    PathBuf::from(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tests_never_write_the_real_run_log() {
        // A test that makes the marker unreadable logs it; the owner's run log must not
        // get those lines (bench: "marker unreadable … os error 32" from test runs).
        assert_ne!(log_dir(), run_dir());
    }

    fn read(path: &Path) -> String {
        fs::read_to_string(path).unwrap_or_default()
    }

    #[test]
    fn lines_are_appended_one_per_call() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("berth.log");
        append(&path, "1 a\n", 100);
        append(&path, "2 b\n", 100);
        assert_eq!(read(&path), "1 a\n2 b\n");
    }

    #[test]
    fn a_line_past_the_cap_starts_a_new_file_and_keeps_the_old_one() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("berth.log");
        append(&path, "first line\n", 16);
        append(&path, "second line\n", 16);
        assert_eq!(read(&rotated(&path)), "first line\n");
        assert_eq!(read(&path), "second line\n");
    }

    #[test]
    fn rotation_replaces_the_previous_old_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("berth.log");
        for line in ["one line\n", "two line\n", "six line\n"] {
            append(&path, line, 12);
        }
        assert_eq!(read(&rotated(&path)), "two line\n");
        assert_eq!(read(&path), "six line\n");
    }
}
