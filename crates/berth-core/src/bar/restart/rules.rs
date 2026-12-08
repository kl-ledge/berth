//! Which icon a call names beyond its window: the identity shared by the same icon across
//! windows, and whether a `NIM_ADD` may reuse what is known of a window handle.
//!
//! No window and no process. The shell measures both and passes them in.

use super::sweep::Phase;
use super::{IconId, TrayCommand};
use crate::bar::TrayKey;

/// Restart-trace lines kept for one sweep. The run log's own cap is the shell's
/// `LOG_CAP`; this only bounds one sweep's `tray: restart call` lines.
pub const RESTART_CALL_LOG_CAP: usize = 200;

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

/// One icon call while a sweep is under way, as the restart trace prints it.
#[derive(Debug, Clone, Copy)]
pub struct RestartCall<'a> {
    /// `NIM_ADD`, `NIM_MODIFY` or `NIM_DELETE`.
    pub command: TrayCommand,
    /// The icon's window.
    pub window: isize,
    /// The icon's `uID`.
    pub uid: u32,
    /// The owning executable, empty when it is not known.
    pub exe: &'a str,
    /// Whether this call carried a callback message.
    pub callback: bool,
    /// `NIS_HIDDEN` when the call set it.
    pub hidden: Option<bool>,
    /// Where the call sat in the sweep.
    pub phase: Phase,
}

/// Icons of `ids` whose owner window is gone, sorted by window then `uID`.
///
/// `owner_alive` is the caller's measurement. The sweep and the periodic purge share
/// this rule, so an icon is dropped for the same reason in both places.
pub fn stale(
    ids: impl IntoIterator<Item = IconId>,
    owner_alive: impl Fn(&IconId) -> bool,
) -> Vec<IconId> {
    let mut gone: Vec<IconId> = ids.into_iter().filter(|id| !owner_alive(id)).collect();
    gone.sort_by_key(|id| (id.window, id.uid));
    gone
}

/// One restart-trace line for `call`, `elapsed_ms` after the sweep began.
/// `explorer_answer` is what Explorer returned, when it did.
pub fn restart_call_line(
    call: &RestartCall<'_>,
    elapsed_ms: u64,
    explorer_answer: Option<isize>,
) -> String {
    let RestartCall {
        command,
        window,
        uid,
        exe,
        callback,
        hidden,
        phase,
    } = *call;
    let window = window as u32;
    format!(
        "tray: restart call {command:?} window=0x{window:x} uid={uid} exe={exe} \
         callback={callback} hidden={hidden:?} phase={phase:?} +{elapsed_ms} \
         explorer_answer={explorer_answer:?}"
    )
}

#[cfg(test)]
#[path = "rules_tests.rs"]
mod tests;
