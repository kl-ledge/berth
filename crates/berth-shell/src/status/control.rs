//! Actions on the machine's status, run on the status thread that owns the COM objects.
//!
//! It only performs the action; the watcher reads the result back and reports it like any
//! other change.

use super::audio::Audio;
use super::radio::Radios;
use super::theme;
use crate::log::log_line;

/// An action asked of the status watcher.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Control {
    /// Sets the default output's volume, in percent (over 100 counts as 100); raising a
    /// muted output also unmutes it.
    SetVolume(u8),
    /// Makes the output with this endpoint id the default one; an unknown id is ignored.
    SetOutput(String),
    /// Switches the Bluetooth radio on or off.
    SetBluetooth(bool),
    /// Switches apps and the system to the dark theme or back.
    SetDarkMode(bool),
}

/// Runs `control` on the status thread; `audio` and `radios` are `None` when they could
/// not start.
pub(super) fn execute(control: Control, audio: Option<&mut Audio>, radios: Option<&Radios>) {
    match (control, audio, radios) {
        (Control::SetVolume(percent), Some(audio), _) => audio.set_volume(percent),
        (Control::SetOutput(id), Some(audio), _) => audio.set_output(&id),
        (Control::SetVolume(_) | Control::SetOutput(_), None, _) => {
            log_line("status: audio control ignored, audio not available");
        }
        (Control::SetBluetooth(on), _, Some(radios)) => {
            // Failures are logged by `set`; the read that follows shows the real state.
            let _ = radios.set(on);
        }
        (Control::SetBluetooth(_), _, None) => {
            log_line("status: Bluetooth control ignored, radios not available");
        }
        (Control::SetDarkMode(dark), _, _) => theme::set(dark),
    }
}
