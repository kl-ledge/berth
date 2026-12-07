//! Which icon a call names beyond its window: the identity shared by the same icon across
//! windows, and whether a `NIM_ADD` may reuse what is known of a window handle. Pure.

use super::data::Command;

/// What names an icon whatever its window: its GUID when it has one, else its executable
/// and `uID`, lowercased. Mirrors the key the settings use (`berth_core::bar::TrayKey`).
pub(super) fn identity(guid: Option<&str>, exe_path: &str, uid: u32) -> String {
    match guid {
        Some(guid) => format!("guid:{}", guid.to_lowercase()),
        None => format!("exe:{}#{uid}", exe_path.to_lowercase()),
    }
}

/// Whether a call `command` for an icon already known, of the executable `stored_exe`, goes
/// on with that entry. A `NIM_ADD` whose window now belongs to another executable
/// (`exe_now`) comes from a recycled window handle: the old entry is stale.
pub(super) fn reuses_entry(command: Command, stored_exe: &str, exe_now: Option<&str>) -> bool {
    command != Command::Add
        || !matches!(exe_now, Some(now) if now.to_lowercase() != stored_exe.to_lowercase())
}
