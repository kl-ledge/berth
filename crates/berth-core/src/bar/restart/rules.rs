//! Which icon a call names beyond its window: the identity shared by the same icon across
//! windows, and whether a later call keeps the entry already stored for that window.
//!
//! Keeping the entry depends on the owner process id, which the shell reads on every call.
//! No window and no process live here: the shell measures both and passes them in.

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

/// Whether a call from process `now_pid` may keep the entry stored for `stored_pid`.
///
/// A different process under the same window handle recycled it, so the old entry is
/// stale. `None` (the window is gone, or its owner cannot be read) never drops an entry.
pub fn reuses_entry(stored_pid: u32, now_pid: Option<u32>) -> bool {
    !matches!(now_pid, Some(pid) if pid != stored_pid)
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

/// How recently an icon must have been re-added, before the restart was seen, to be held
/// out. A starting value: the restart trace shows the largest lead of `NIM_ADD` over
/// `TaskbarCreated`, and this should grow if a bench measures a larger one.
pub const EARLY_WINDOW_MS: u64 = 3_000;

/// One icon known when a restart is seen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Known {
    /// The icon.
    pub id: IconId,
    /// [`identity`] of the icon.
    pub identity: String,
    /// Whether a click can reach it.
    pub clickable: bool,
    /// When the entry was created, on the tray thread's clock, in milliseconds.
    pub first_ms: u64,
    /// When it last received `NIM_ADD` with a callback, on that same clock.
    pub added_ms: Option<u64>,
}

/// Icons re-added with a callback just before the restart was seen.
///
/// `icon` is held only when it is clickable, its last `NIM_ADD` with a callback is at
/// most [`EARLY_WINDOW_MS`] before `now_ms`, and a silent twin of the same identity was
/// created earlier than that add. A clickable icon that has been listed for longer is
/// kept, whatever its twin.
pub fn early_re_adds(known: &[Known], now_ms: u64) -> Vec<IconId> {
    known
        .iter()
        .filter(|icon| {
            let Some(added) = icon.added_ms else {
                return false;
            };
            icon.clickable
                && now_ms.saturating_sub(added) <= EARLY_WINDOW_MS
                && known.iter().any(|twin| {
                    !twin.clickable && twin.identity == icon.identity && twin.first_ms < added
                })
        })
        .map(|icon| icon.id)
        .collect()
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
