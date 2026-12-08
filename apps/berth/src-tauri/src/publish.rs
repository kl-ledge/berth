//! Broadcast of the core snapshot to every window.
//!
//! Views render what they receive here and keep no state of their own; a new
//! window asks for the current snapshot with the `get_snapshot` command.

use berth_core::snapshot::Snapshot;
use tauri::{AppHandle, Emitter};

/// Event carrying a [`Snapshot`], sent to every window after each change.
pub const SNAPSHOT_EVENT: &str = "berth://snapshot";

/// Sends `snapshot` to every window.
pub fn publish(app: &AppHandle, snapshot: &Snapshot) {
    if let Err(e) = app.emit(SNAPSHOT_EVENT, snapshot) {
        crate::log::line(&format!("publish: {e}"));
    }
}
