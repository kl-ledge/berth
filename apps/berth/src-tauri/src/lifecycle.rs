//! Berth's life cycle around the core: the marker and guard at start, start with
//! Windows, and the clean exit. See ADR 0003.

use std::sync::atomic::{AtomicBool, Ordering};

use crate::log;

/// Environment variable that lets a debug build register itself to start with
/// Windows, for the autostart bench only.
pub const AUTOSTART_DEBUG_VAR: &str = "BERTH_AUTOSTART_DEBUG";

/// Applies and removes a marker left by a Berth that no longer runs (it ended without
/// a clean exit and its guard did not act). A marker of a Berth still running (quitting
/// while this one starts) is left to that Berth and its guard.
pub fn restore_previous_run() {
    if let Some(actions) = berth_shell::pending_marker() {
        let restored = berth_shell::restore(&actions);
        if let Err(e) = berth_shell::clear_pending_marker() {
            log::line(&format!("start: cannot remove the guard marker: {e}"));
        }
        log::line(&format!(
            "start: previous run did not exit cleanly, restored {restored} action(s)"
        ));
    }
}

/// Writes the marker, then starts the guard. In this order, a crash between the two
/// leaves the marker for the next start; the reverse could let the guard find no
/// marker for a run that then crashed.
pub fn arm_guard() {
    if let Err(e) = berth_shell::write_marker(&[]) {
        log::line(&format!("guard: cannot write the marker, no guard: {e}"));
        return;
    }
    if let Err(e) = berth_shell::spawn_guard() {
        log::line(&format!("guard: cannot start: {e}"));
    }
}

/// Whether to write the Run value, given the setting, the build and the opt-in: a
/// debug build never registers its temporary path unless the bench asks for it.
/// `false` means the value is deleted.
pub fn registers(on: bool, debug_build: bool, debug_opt_in: bool) -> bool {
    on && (!debug_build || debug_opt_in)
}

/// Brings the registry in line with the setting `on` (see [`registers`]); a failure is
/// logged and the setting keeps its value.
pub fn align_autostart(on: bool) {
    let opt_in = std::env::var_os(AUTOSTART_DEBUG_VAR).is_some_and(|v| v == "1");
    let register = registers(on, cfg!(debug_assertions), opt_in);
    if on && !register {
        log::line("autostart: not registered from a debug build");
    }
    if let Err(e) = berth_shell::set_autostart(register) {
        log::line(&format!(
            "autostart: cannot turn {}: {e}",
            if register { "on" } else { "off" }
        ));
    }
}

static EXITED: AtomicBool = AtomicBool::new(false);

/// Undoes what Berth changed and removes its own marker, so that its guard ends
/// without doing anything. Runs once, on the first of the app's exit and the
/// session's end.
pub fn clean_exit() {
    if EXITED.swap(true, Ordering::SeqCst) {
        return;
    }
    berth_shell::restore(&berth_shell::own_marker().unwrap_or_default());
    if let Err(e) = berth_shell::clear_marker() {
        log::line(&format!("quit: cannot remove the guard marker: {e}"));
    }
    log::line("quit: clean exit");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_build_follows_the_setting() {
        assert!(registers(true, false, false));
        assert!(!registers(false, false, false));
    }

    #[test]
    fn debug_build_never_registers_without_the_opt_in() {
        assert!(!registers(true, true, false));
        assert!(!registers(false, true, false));
    }

    #[test]
    fn debug_build_registers_with_the_opt_in() {
        assert!(registers(true, true, true));
        assert!(!registers(false, true, true));
    }
}
