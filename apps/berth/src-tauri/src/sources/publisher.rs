//! The handle a source publishes its widget data through.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use berth_core::layout::WidgetKind;
use berth_core::publish_gate::{Gate, PublishGate};
use tauri::{AppHandle, Manager};

use crate::app::{publish_snapshot_later, Shared};

/// At most one publication per this gap, for all the sources together: each gives every window
/// the whole snapshot.
const MIN_GAP: Duration = Duration::from_secs(1);

/// How often [`Publisher::wait_wanted`] looks again for a tile of the kind.
const WANT_STEP: Duration = Duration::from_secs(1);

/// Asks the gate what to do with a publication at `now`; a `Now` answer is
/// recorded as fired under the same lock, so two clones of a publisher on two
/// threads cannot both be told to publish inside one gap.
fn offer(gate: &Mutex<PublishGate>, now: Instant) -> Gate {
    let mut gate = gate.lock().unwrap_or_else(PoisonError::into_inner);
    let offered = gate.offer(now);
    if offered == Gate::Now {
        gate.fired(now);
    }
    offered
}

/// What a source publishes through: stores the data in the core and, when it changed, sends the
/// snapshot, at most once a second, without resyncing any window.
#[derive(Clone)]
pub struct Publisher {
    app: AppHandle,
    kind: WidgetKind,
    gate: Arc<Mutex<PublishGate>>,
}

impl Publisher {
    /// A publisher for widget kind `kind`, with a gate of its own.
    pub(crate) fn new(app: AppHandle, kind: WidgetKind) -> Publisher {
        Publisher {
            app,
            kind,
            gate: Arc::new(Mutex::new(PublishGate::new(MIN_GAP))),
        }
    }

    /// A publisher for `kind` that goes through the same gate.
    pub(crate) fn beside(&self, kind: WidgetKind) -> Publisher {
        Publisher {
            kind,
            ..self.clone()
        }
    }

    /// Keeps `value` as the latest data of the kind (the last one wins) and
    /// publishes the snapshot, delayed when one just went out; nothing when the kind had it.
    pub fn publish(&self, value: serde_json::Value) {
        let stored = self
            .app
            .state::<Shared>()
            .lock()
            .set_widget_data(&self.kind, value);
        match stored {
            Ok(true) => {}
            Ok(false) => return,
            Err(berth_core::core::WidgetDataError::TooLarge { bytes }) => {
                crate::log::line(&format!(
                    "source {}: data too large ({bytes} bytes)",
                    self.kind.as_str()
                ));
                return;
            }
        }
        match offer(&self.gate, Instant::now()) {
            Gate::Now => publish_snapshot_later(&self.app),
            Gate::After(delay) => {
                let this = self.clone();
                let spawned = std::thread::Builder::new()
                    .name(format!("berth-publish-{}", self.kind.as_str()))
                    .spawn(move || {
                        std::thread::sleep(delay);
                        this.lock_gate().fired(Instant::now());
                        publish_snapshot_later(&this.app);
                    });
                if let Err(e) = spawned {
                    // Free the gate, or no later publication would ever go out.
                    self.lock_gate().fired(Instant::now());
                    crate::log::line(&format!("source {}: {e}", self.kind.as_str()));
                }
            }
            Gate::AlreadyPending => {}
        }
    }

    /// Drops the kind's data from the core and publishes the snapshot, so that no view shows
    /// the value of a measure that stopped.
    pub fn clear(&self) {
        self.app
            .state::<Shared>()
            .lock()
            .clear_widget_data(&self.kind);
        publish_snapshot_later(&self.app);
    }

    /// The app handle, for sources that read the core's state.
    pub(crate) fn app(&self) -> &AppHandle {
        &self.app
    }

    /// Whether the kind is wanted ([`berth_core::core::Core::wants`]): a tile of it placed,
    /// a bar widget of it, or for the network, the status bubble showing it.
    pub fn wanted(&self) -> bool {
        self.app.state::<Shared>().lock().wants(&self.kind)
    }

    /// Sleeps, a second at a time, until the kind is wanted ([`Self::wanted`]).
    pub fn wait_wanted(&self) {
        while !self.wanted() {
            std::thread::sleep(WANT_STEP);
        }
    }

    fn lock_gate(&self) -> std::sync::MutexGuard<'_, PublishGate> {
        self.gate.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    #[test]
    fn two_threads_offering_together_get_one_now() {
        for _ in 0..200 {
            let gate = Arc::new(Mutex::new(PublishGate::new(MIN_GAP)));
            let now = Instant::now();
            let nows = Arc::new(AtomicUsize::new(0));
            let threads: Vec<_> = (0..2)
                .map(|_| {
                    let (gate, nows) = (Arc::clone(&gate), Arc::clone(&nows));
                    std::thread::spawn(move || {
                        if offer(&gate, now) == Gate::Now {
                            nows.fetch_add(1, Ordering::SeqCst);
                        }
                    })
                })
                .collect();
            for t in threads {
                t.join().expect("thread");
            }
            assert_eq!(nows.load(Ordering::SeqCst), 1);
        }
    }
}
