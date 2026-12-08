//! Which icon a call names beyond its window: the identity shared by the same icon across
//! windows, and whether a `NIM_ADD` may reuse what is known of a window handle.
//!
//! No window and no process. The shell measures both and passes them in.

use super::TrayCommand;
use crate::bar::TrayKey;

/// What names an icon whatever its window: its GUID when it has one, else its executable
/// and `uID`. The same string as [`TrayKey::new`].
pub fn identity(guid: Option<&str>, exe_path: &str, uid: u32) -> String {
    TrayKey::new(guid, exe_path, uid).0
}

/// Whether a call `command` for an icon already known, of the executable `stored_exe`, goes
/// on with that entry. A `NIM_ADD` whose window now belongs to another executable
/// (`exe_now`) comes from a recycled window handle: the old entry is stale.
pub fn reuses_entry(command: TrayCommand, stored_exe: &str, exe_now: Option<&str>) -> bool {
    command != TrayCommand::Add
        || !matches!(exe_now, Some(now) if now.to_lowercase() != stored_exe.to_lowercase())
}

#[cfg(test)]
#[path = "rules_tests.rs"]
mod tests;
