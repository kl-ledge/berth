//! The marker file on disk: reading it (with retries), writing it atomically, removing it.
//!
//! Says nothing of whose marker it is or what to do with it; that is [`super`]'s.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use super::{Marker, RestoreAction, MARKER_VERSION};
use crate::log::log_line;
use crate::process::ProcessStamp;

/// What the file at `path` holds. A marker that cannot be parsed is removed here; one
/// that cannot be read is left in place. Both are reported as unreadable.
pub(super) enum Read {
    Missing,
    Unreadable,
    Found(Marker),
}

/// Attempts at reading the marker, and the pause between two: an antivirus scanner or
/// the indexer may hold the file for a moment (sharing violation).
const READ_ATTEMPTS: u32 = 5;
const READ_PAUSE: Duration = Duration::from_millis(40);

pub(super) fn read_at(path: &Path) -> Read {
    let bytes = match read_retrying(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Read::Missing,
        Err(e) => {
            log_line(&format!("guard: marker unreadable, left in place: {e}"));
            return Read::Unreadable;
        }
    };
    match serde_json::from_slice::<Marker>(&bytes) {
        Ok(marker) if marker.version == MARKER_VERSION => Read::Found(marker),
        _ => {
            if let Err(e) = remove_at(path) {
                log_line(&format!("guard: cannot remove an unparsable marker: {e}"));
            }
            Read::Unreadable
        }
    }
}

/// Reads `path`, again after a pause on any error but a missing file.
fn read_retrying(path: &Path) -> io::Result<Vec<u8>> {
    read_retrying_with(path, || {})
}

/// [`read_retrying`], calling `before_retry` before each new attempt.
pub(super) fn read_retrying_with(
    path: &Path,
    mut before_retry: impl FnMut(),
) -> io::Result<Vec<u8>> {
    let mut attempt = 1;
    loop {
        match fs::read(path) {
            Err(e) if e.kind() != io::ErrorKind::NotFound && attempt < READ_ATTEMPTS => {
                attempt += 1;
                thread::sleep(READ_PAUSE);
                before_retry();
            }
            result => return result,
        }
    }
}

pub(crate) fn write_at(
    path: &Path,
    owner: ProcessStamp,
    actions: &[RestoreAction],
) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let marker = Marker {
        version: MARKER_VERSION,
        owner,
        actions: actions.to_vec(),
    };
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    fs::write(&tmp, serde_json::to_vec(&marker)?)?;
    fs::rename(&tmp, path).inspect_err(|_| {
        let _ = fs::remove_file(&tmp);
    })
}

pub(super) fn remove_at(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}
