//! How many requests of one widget are answered at once.
//!
//! Each answer may hold a file of 10 MiB, and a thread for as long as the disk takes. The
//! limit is per widget, so a view that asks without end, or whose drive does not answer,
//! holds back only itself.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use tokio::sync::{OwnedSemaphorePermit, Semaphore};

/// Files of one widget read at once.
const READS: usize = 4;
/// Requests of one widget accepted at once, waiting ones included.
const PENDING: usize = 256;

/// The requests being answered, by widget.
#[derive(Default)]
pub struct Limits(Mutex<HashMap<String, Widget>>);

struct Widget {
    pending: Arc<Semaphore>,
    reads: Arc<Semaphore>,
}

/// A request accepted, that may have to wait to be read.
pub struct Accepted {
    pending: OwnedSemaphorePermit,
    reads: Arc<Semaphore>,
}

/// The right to read one file and hold it; given back when dropped.
pub struct Reading {
    _pending: OwnedSemaphorePermit,
    _read: OwnedSemaphorePermit,
}

impl Limits {
    /// Accepts a request of widget `id`; `None` when too many are pending.
    pub fn accept(&self, id: &str) -> Option<Accepted> {
        let mut widgets = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        // A widget with no request left takes no room.
        widgets.retain(|_, widget| Arc::strong_count(&widget.pending) > 1);
        let widget = widgets.entry(id.to_owned()).or_insert_with(|| Widget {
            pending: Arc::new(Semaphore::new(PENDING)),
            reads: Arc::new(Semaphore::new(READS)),
        });
        Some(Accepted {
            pending: Arc::clone(&widget.pending).try_acquire_owned().ok()?,
            reads: Arc::clone(&widget.reads),
        })
    }
}

impl Accepted {
    /// Waits for one of the widget's reads to end, if they are all taken.
    pub async fn turn(self) -> Reading {
        let read = self.reads.acquire_owned().await;
        Reading {
            _pending: self.pending,
            _read: read.expect("the semaphore is never closed"),
        }
    }
}

#[cfg(test)]
mod tests;
