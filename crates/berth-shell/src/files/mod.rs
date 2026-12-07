//! Files of the user's profile found by name in the Windows Search index, with a timeout.
//!
//! Only the index is asked: a file outside it is not found, and nothing walks the disk.
//! This module does not normalize the words (they arrive lowercase, accents kept), rank
//! the files or open them.

mod aqs;
mod index;

use std::io;
use std::path::Path;
use std::time::Duration;

use crate::worker::{with_timeout, Slots};

/// A file found in the index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundFile {
    /// Full path.
    pub path: String,
    /// File name, extension included.
    pub name: String,
    /// Path of the containing folder.
    pub folder: String,
}

/// Queries to the index that may run at once. A query past its timeout keeps its thread
/// until the index answers; with the index stuck, typing would otherwise start a thread at
/// every pause.
static QUERIES: Slots = Slots::new(2);

/// Files of the user's profile whose name contains every word, from the Windows Search index
/// only, most recently modified first, at most `limit`, giving up after `timeout`.
///
/// No word (or only blank ones), a word holding `"` (no Windows file name holds one) or a
/// `limit` of 0 gives no file without asking the index. The query runs on a thread of its
/// own; past the timeout that thread finishes its query alone and its answer is dropped.
///
/// # Errors
/// [`io::ErrorKind::TimedOut`] past the timeout, and at once, without asking the index,
/// while two earlier queries are still running; another error when the thread cannot start
/// or the index cannot be queried (Windows Search stopped, for one).
pub fn find_files(words: &[String], limit: usize, timeout: Duration) -> io::Result<Vec<FoundFile>> {
    let Some(filter) = aqs::name_filter(words) else {
        return Ok(Vec::new());
    };
    if limit == 0 {
        return Ok(Vec::new());
    }
    let limit = u32::try_from(limit).unwrap_or(u32::MAX);
    // The cancellation of the WinRT operation is not attempted: the query is three awaited
    // operations in a row on the worker, and cancelling the one in flight from the caller
    // would need a shared slot for it; the cap already bounds what a stuck index costs.
    let slot = QUERIES.take().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::TimedOut,
            "two earlier file queries are still waiting for the index",
        )
    })?;
    with_timeout("berth-files", timeout, move || {
        let _slot = slot;
        index::query(&filter, limit)
    })
}

/// The folder part of a full path; empty when it has none.
fn folder_of(path: &str) -> String {
    Path::new(path)
        .parent()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// The tests that ask the index run one at a time, so that their queries stay under
    /// the cap (a timed-out one may still hold a slot).
    static INDEX: Mutex<()> = Mutex::new(());

    #[test]
    fn files_query_times_out() {
        let _index = INDEX.lock().unwrap_or_else(|e| e.into_inner());
        let r = find_files(&["berth".into()], 5, Duration::from_millis(1));
        assert_eq!(r.unwrap_err().kind(), io::ErrorKind::TimedOut);
    }

    #[test]
    fn quotes_in_words_do_not_break_the_query() {
        let _index = INDEX.lock().unwrap_or_else(|e| e.into_inner());
        // A filter the index cannot parse fails at once; a slow index (busy indexing a tree
        // just copied into the profile, as the bench's sync does) only times out.
        let r = find_files(&["l'été".into(), "100%".into()], 5, Duration::from_secs(10));
        let timed_out = matches!(&r, Err(e) if e.kind() == io::ErrorKind::TimedOut);
        assert!(r.is_ok() || timed_out, "{r:?}");
    }

    #[test]
    fn found_files_hold_every_word_and_respect_the_limit() {
        let _index = INDEX.lock().unwrap_or_else(|e| e.into_inner());
        let words = vec!["e".to_owned()];
        let found = find_files(&words, 3, Duration::from_secs(30)).unwrap();
        assert!(found.len() <= 3);
        for file in &found {
            assert!(file.name.to_lowercase().contains('e'), "{file:?}");
            assert_eq!(
                Path::new(&file.folder).join(&file.name),
                Path::new(&file.path)
            );
        }
    }

    #[test]
    fn no_word_finds_nothing_without_asking_the_index() {
        assert_eq!(
            find_files(&["a\"b".into()], 5, Duration::ZERO).unwrap(),
            Vec::new()
        );
        assert_eq!(find_files(&[], 5, Duration::ZERO).unwrap(), Vec::new());
        assert_eq!(
            find_files(&["  ".into()], 5, Duration::ZERO).unwrap(),
            Vec::new()
        );
        assert_eq!(
            find_files(&["a".into()], 0, Duration::ZERO).unwrap(),
            Vec::new()
        );
    }

    #[test]
    fn the_folder_is_the_path_without_its_name() {
        assert_eq!(
            folder_of(r"C:\Users\u\Documents\a.txt"),
            r"C:\Users\u\Documents"
        );
        assert_eq!(folder_of(r"C:\a.txt"), r"C:\");
    }
}
