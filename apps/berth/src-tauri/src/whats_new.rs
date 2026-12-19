//! When the « Quoi de neuf » window opens and what closing it records (spec 2026-12-18,
//! « Quand la fenêtre s'ouvre », « Rouvrir depuis À propos »). The notes that ship are
//! listed by `build.rs` ([`RELEASES`]); the decisions are the core's; the window itself
//! is in `windows::whats_new`.
//!
//! [`start`] gives the core the notes and opens the window when an update has some;
//! while a fullscreen window covers the primary monitor it waits, and the system events
//! post [`try_open_later`] once the core has it due.

use std::sync::atomic::{AtomicBool, Ordering};

use berth_core::whats_new::{at_start, Release, WhatsNewView};
use tauri::{AppHandle, Manager};

use crate::app::{self, Shared};
use crate::{log, windows};

include!(concat!(env!("OUT_DIR"), "/whats_new.rs"));

/// Whether the window is shown; set and cleared on the main thread, read by any.
static SHOWN: AtomicBool = AtomicBool::new(false);

/// Whether the window is shown now. Any thread.
pub(crate) fn shown() -> bool {
    SHOWN.load(Ordering::Relaxed)
}

/// The notes that ship, as the core takes them.
fn releases() -> Vec<Release> {
    RELEASES
        .iter()
        .map(|&(version, video)| Release {
            version: version.to_string(),
            video,
        })
        .collect()
}

/// Gives the core the notes that ship (saving when nothing is to be shown and the seen
/// version moved), then opens the window if it is due. Main thread, at the end of setup.
pub(crate) fn start(app: &AppHandle) {
    let releases = releases();
    let mut waiting = false;
    app::change(app, |core| {
        let pending = at_start(
            env!("CARGO_PKG_VERSION"),
            core.settings().last_seen_version.as_deref(),
            &releases,
        )
        .is_some();
        let changed = core.set_releases(releases);
        waiting = pending && core.whats_new_due().is_none();
        changed
    });
    if waiting {
        log::line("whats new: waiting for fullscreen");
    }
    try_open(app);
}

/// Opens the window on the core's due view, unless it is shown already or nothing is
/// due. Main thread only, without the core lock.
pub(crate) fn try_open(app: &AppHandle) {
    if shown() {
        return;
    }
    let due = app.state::<Shared>().lock().whats_new_due();
    if let Some(view) = due {
        show(app, &view);
    }
}

/// Shows the window on `view`; it counts as shown only once it exists, so that a failed
/// creation is tried again at the next due event. Main thread only.
fn show(app: &AppHandle, view: &WhatsNewView) {
    log::line(&format!("whats new: open {}", view.versions.join(",")));
    let opened = windows::open_whats_new(app, view);
    SHOWN.store(opened, Ordering::Relaxed);
}

/// Posts [`try_open`] to the main thread.
pub(crate) fn try_open_later(app: &AppHandle) {
    windows::later(app, "whats new", try_open);
}

/// Opens the window on the notes « Voir » shows, changing nothing in the settings.
/// Any thread, without the core lock.
pub(crate) fn open_on_demand(app: &AppHandle) {
    let view = app.state::<Shared>().lock().whats_new_on_demand();
    let Some(view) = view else { return };
    windows::later(app, "whats new", move |app| show(app, &view));
}

/// Hides the window (unloading its view, so its video stops) and tells the core it was
/// closed: a pending startup view counts as seen (saved when the seen version moved),
/// whichever way it was opened. Main thread only, without the core lock.
pub(crate) fn close(app: &AppHandle) {
    windows::hide_whats_new(app);
    SHOWN.store(false, Ordering::Relaxed);
    app::change(app, |core| core.whats_new_closed());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_notes_are_listed_by_file_name() {
        let versions: Vec<&str> = RELEASES.iter().map(|&(v, _)| v).collect();
        assert!(versions.contains(&"0.17.0"), "{versions:?}");
        assert!(versions.windows(2).all(|w| w[0] <= w[1]), "{versions:?}");
        // One video ships: the newest notes'. An older release keeps its notes, not its video.
        assert_eq!(
            RELEASES.iter().filter(|&&(_, video)| video).count(),
            1,
            "{RELEASES:?}"
        );
        assert!(
            RELEASES.last().is_some_and(|&(_, video)| video),
            "{RELEASES:?}"
        );
    }
}
