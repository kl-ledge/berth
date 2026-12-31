//! When the widgets folder is read again, and how its first reading is waited for.

use std::collections::BTreeMap;
use std::io;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use berth_core::layout::WidgetKind;

use super::scan::Scan;

/// What the last scan saw, to tell whether another one is needed.
pub struct Last {
    revisions: BTreeMap<String, u32>,
    unread: BTreeMap<String, String>,
    /// The widgets with an agreement whose folder is absent, and since which look.
    missing: BTreeMap<WidgetKind, Instant>,
}

impl Last {
    /// The state before any scan.
    pub const fn new() -> Last {
        Last {
            revisions: BTreeMap::new(),
            unread: BTreeMap::new(),
            missing: BTreeMap::new(),
        }
    }

    /// Whether the folder must be scanned again, `seen` being its revisions now. A file that
    /// could not be read is tried again even unchanged: a lock leaves no trace once released.
    /// So is a widget that seems to have left.
    pub fn is_stale(&self, seen: &BTreeMap<String, u32>) -> bool {
        !self.unread.is_empty() || !self.missing.is_empty() || *seen != self.revisions
    }

    /// Which of the widgets `gone` at `now` have left for good: they already were `wait` ago.
    /// One look may fall while a person puts another folder in place of the former.
    pub fn left(&mut self, gone: Vec<WidgetKind>, now: Instant, wait: Duration) -> Vec<WidgetKind> {
        let former = std::mem::take(&mut self.missing);
        let mut left = Vec::new();
        for kind in gone {
            let since = former.get(&kind).copied().unwrap_or(now);
            if now.saturating_duration_since(since) >= wait {
                left.push(kind);
            } else {
                self.missing.insert(kind, since);
            }
        }
        left
    }

    /// Remembers `scan` and returns the lines to log: a read error that appears, changes or
    /// ends is told once, not at every scan.
    pub fn follow(&mut self, scan: &Scan) -> Vec<String> {
        self.revisions = scan
            .found
            .iter()
            .map(|found| (found.folder.clone(), found.revision))
            .collect();
        let new = scan
            .unread
            .iter()
            .filter(|(folder, error)| self.unread.get(*folder) != Some(*error))
            .map(|(folder, error)| format!("external widget {folder}: {error}"));
        let over = self
            .unread
            .keys()
            .filter(|folder| !scan.unread.contains_key(*folder))
            .map(|folder| format!("external widget {folder}: read error over"));
        let lines = new.chain(over).collect();
        self.unread.clone_from(&scan.unread);
        lines
    }
}

/// Runs `first` then `rest` on a thread of their own, and waits for `first` at most `bound`:
/// a disk that does not answer must not hold the caller. Returns whether `first` ended in time.
///
/// # Errors
///
/// The thread could not be created; nothing runs then.
pub fn spawn(
    bound: Duration,
    first: impl FnOnce() + Send + 'static,
    rest: impl FnOnce() + Send + 'static,
) -> io::Result<bool> {
    let (done, ended) = mpsc::channel();
    thread::Builder::new()
        .name("berth-external".into())
        .spawn(move || {
            first();
            // Nobody listens any more once the bound has passed.
            let _ = done.send(());
            rest();
        })?;
    Ok(ended.recv_timeout(bound).is_ok())
}

#[cfg(test)]
mod tests;
