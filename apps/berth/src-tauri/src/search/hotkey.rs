//! The Alt+Space hotkey of the search: the setting, and the registration that follows it.
//!
//! It decides nothing about a press: the press toggles the panel through [`window`].

use std::sync::PoisonError;

use berth_core::core::Refusal;
use berth_core::snapshot::HotkeyState;
use berth_shell::{Hotkey, HotkeyError};
use tauri::{AppHandle, Manager};

use super::{window, SearchState};
use crate::app::{self, Shared};
use crate::log;

/// Turns the Alt+Space setting on or off, then registers or releases the hotkey off the
/// calling thread.
///
/// # Errors
/// None in practice: the setting always changes.
pub async fn set_hotkey(app: AppHandle, on: bool) -> Result<(), Refusal> {
    app::intent(&app, |core| {
        core.set_search_hotkey(on);
        Ok(())
    })?;
    tauri::async_runtime::spawn_blocking(move || align(&app))
        .await
        .unwrap_or_else(|e| log::line(&format!("search: hotkey: {e}")));
    Ok(())
}

/// Registers or releases Alt+Space as the setting says, then publishes the state.
/// Blocks while the hotkey thread starts or ends; never call it from a hotkey press.
///
/// A failure other than [`HotkeyError::Taken`] publishes off; the run log holds its reason.
pub(super) fn align(app: &AppHandle) {
    let state = app.state::<SearchState>();
    let mut hotkey = state.hotkey.lock().unwrap_or_else(PoisonError::into_inner);
    let on = app.state::<Shared>().lock().settings().search_hotkey;
    let hotkey_state = if !on {
        *hotkey = None;
        HotkeyState::Off
    } else if hotkey.is_some() {
        HotkeyState::Active
    } else {
        let handle = app.clone();
        match Hotkey::alt_space(move || window::later(&handle, window::toggle)) {
            Ok(registered) => {
                *hotkey = Some(registered);
                HotkeyState::Active
            }
            Err(e) => {
                log::line(&format!("search: {e}"));
                if e == HotkeyError::Taken {
                    HotkeyState::Taken
                } else {
                    HotkeyState::Off
                }
            }
        }
    };
    // Still under the hotkey mutex, so that a later change cannot be overwritten by
    // this one's older state.
    app.state::<Shared>().lock().set_hotkey_state(hotkey_state);
    drop(hotkey);
    app::sync_and_publish_later(app);
}
