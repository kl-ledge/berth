//! The Bluetooth radio: read, switched, and watched for changes.
//!
//! It goes through `Windows.Devices.Radios`, as the quick settings do; it does not list or
//! connect Bluetooth devices. The `Radio` object is created and used on the status thread
//! (MTA); its `StateChanged` handler runs on a WinRT thread-pool thread and only posts a
//! notice.

use std::sync::Arc;

use windows::core::{IInspectable, Result};
use windows::Devices::Radios::{Radio, RadioAccessStatus, RadioKind, RadioState};
use windows::Foundation::TypedEventHandler;

use crate::log::log_line;

/// The Bluetooth radio and its `StateChanged` registration.
struct Watched {
    radio: Radio,
    token: i64,
}

/// The radio side of the watcher; it holds no radio when access is refused or the machine
/// has no Bluetooth.
pub(super) struct Radios(Option<Watched>);

impl Radios {
    /// Asks for access to the radios, keeps the Bluetooth one and registers `notice` for its
    /// changes. A refused access or a machine without Bluetooth gives a watcher that reads
    /// `None`.
    ///
    /// It waits for Windows' answers on the calling thread.
    ///
    /// # Errors
    /// Fails when the radio calls fail.
    pub(super) fn new(notice: Arc<dyn Fn() + Send + Sync>) -> Result<Radios> {
        let access = Radio::RequestAccessAsync()?.join()?;
        if access != RadioAccessStatus::Allowed {
            log_line(&format!("status: radio access {access:?}"));
            return Ok(Radios(None));
        }
        let Some(radio) = Radio::GetRadiosAsync()?
            .join()?
            .into_iter()
            .find(|radio| radio.Kind() == Ok(RadioKind::Bluetooth))
        else {
            return Ok(Radios(None));
        };
        let handler = TypedEventHandler::<Radio, IInspectable>::new(move |_, _| {
            notice();
            Ok(())
        });
        let token = radio.StateChanged(&handler)?;
        Ok(Radios(Some(Watched { radio, token })))
    }

    /// Whether the Bluetooth radio is on; `None` without one or when its state is unknown.
    pub(super) fn read(&self) -> Option<bool> {
        let state = self.0.as_ref()?.radio.State().ok()?;
        bluetooth_on(state)
    }

    /// Switches the Bluetooth radio on or off; `false`, logged, when there is none or
    /// Windows refuses.
    ///
    /// It blocks the status thread until Windows has switched the radio, about a second;
    /// the watcher has nothing more urgent to do meanwhile.
    pub(super) fn set(&self, on: bool) -> bool {
        let Some(watched) = &self.0 else {
            log_line("status: Bluetooth not set, no radio");
            return false;
        };
        let state = if on { RadioState::On } else { RadioState::Off };
        match watched.radio.SetStateAsync(state).and_then(|op| op.join()) {
            Ok(RadioAccessStatus::Allowed) => true,
            Ok(access) => {
                log_line(&format!("status: Bluetooth not set: {access:?}"));
                false
            }
            Err(error) => {
                log_line(&format!("status: Bluetooth not set: {error}"));
                false
            }
        }
    }
}

impl Drop for Radios {
    fn drop(&mut self) {
        if let Some(watched) = &self.0 {
            let _ = watched.radio.RemoveStateChanged(watched.token);
        }
    }
}

/// Whether a radio in `state` counts as on: `Disabled` (turned off by airplane mode or the
/// hardware) counts as off, `Unknown` as not read.
fn bluetooth_on(state: RadioState) -> Option<bool> {
    match state {
        RadioState::On => Some(true),
        RadioState::Off | RadioState::Disabled => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_on_is_on_and_unknown_is_not_read() {
        assert_eq!(bluetooth_on(RadioState::On), Some(true));
        assert_eq!(bluetooth_on(RadioState::Off), Some(false));
        assert_eq!(bluetooth_on(RadioState::Disabled), Some(false));
        assert_eq!(bluetooth_on(RadioState::Unknown), None);
    }
}
