//! Tauri commands: each validates its arguments, calls the core (through [`app::intent`])
//! or the module that owns the state, and returns the result.
//!
//! Commands are `async` so that they run off the main thread: the window work they trigger
//! is posted to it, never waited for. One that may block (another application's windows,
//! the session) runs on a blocking task, never under the core lock.
//!
//! Here: the snapshot, the settings window, the « Quoi de neuf » window, start with
//! Windows, quitting, and looking for and installing Berth's own update. The tiles are
//! in [`widgets`], the context menus in [`menu`], the widget gallery in [`gallery`], the size pill in [`pill`], the resize handle in [`grip`], the bar in [`bar`], its panel window in [`panel`], the control center in
//! [`control`], the status bubble in [`status_tip`], the dock in [`dock`], its window previews
//! in [`preview`], the file manager
//! in [`files`], the notification area and the active application in [`tray`], the session
//! in [`session`], the search panel in [`search`], the window placement in [`placement`], the external widgets in
//! [`external`] and their programs in [`program`], the aircraft settings in
//! [`aircraft`], the League of Legends settings in [`lol`], the Mercedes sign-in in [`mercedes`], the About page's web links in
//! [`links`].
//!
//! [`app::intent`]: crate::app::intent

pub mod aircraft;
pub mod bar;
pub mod control;
pub mod dock;
pub mod external;
pub mod external_bar;
pub mod files;
pub mod gallery;
pub mod grip;
pub mod links;
pub mod lol;
pub mod menu;
pub mod mercedes;
pub mod panel;
pub mod pill;
pub mod placement;
pub mod preview;
pub mod program;
pub mod search;
pub mod session;
pub mod status_tip;
pub mod tray;
pub mod widgets;

#[cfg(test)]
mod allow_list;

use berth_core::core::Refusal;
use berth_core::snapshot::Snapshot;
use tauri::{AppHandle, Manager};

use crate::app::{self, Shared};
use crate::windows::{self, SettingsJump, SettingsPage, SettingsTarget};
use crate::{lifecycle, update, whats_new};

/// Returns the current snapshot, for a view's first paint.
#[tauri::command]
pub async fn get_snapshot(app: AppHandle) -> Snapshot {
    app.state::<Shared>().snapshot()
}

/// Turns start-with-Windows on or off, in the settings and in the registry.
#[tauri::command]
pub async fn set_autostart(app: AppHandle, on: bool) -> Result<(), Refusal> {
    app::intent(&app, |core| {
        core.set_autostart(on);
        Ok(())
    })?;
    lifecycle::align_autostart(on);
    Ok(())
}

/// Shows and focuses the settings window once its view is ready; on `page` when given, its
/// target card lit when `highlight`, else on the page it has, Appearance at first.
/// `target` says what is meant on the page; a malformed one is dropped.
#[tauri::command]
pub async fn open_settings(
    app: AppHandle,
    page: Option<SettingsPage>,
    highlight: Option<bool>,
    target: Option<SettingsTarget>,
) {
    let jump = page.map(|page| SettingsJump {
        page,
        highlight: highlight.unwrap_or(false),
        target: target.filter(SettingsTarget::is_valid),
    });
    windows::open_settings_later(&app, jump);
}

/// Hides the settings window; it keeps its page for the next opening.
#[tauri::command]
pub async fn close_settings(app: AppHandle) {
    windows::later(&app, "settings window", windows::close_settings);
}

/// Opens the « Quoi de neuf » window on the newest notes at or below the installed
/// version (the About page's « Voir »); changes nothing in the settings. Does nothing
/// without notes.
#[tauri::command]
pub async fn open_whats_new(app: AppHandle) {
    whats_new::open_on_demand(&app);
}

/// Hides the « Quoi de neuf » window; a startup view still pending counts as seen.
#[tauri::command]
pub async fn close_whats_new(app: AppHandle) {
    windows::later(&app, "whats new", whats_new::close);
}

/// The calling window's view has drawn and listens for its events: the window shows if it
/// was asked for. Called once by the settings and « Quoi de neuf » views, at each address.
#[tauri::command]
pub async fn window_ready(window: tauri::WebviewWindow) {
    let label = window.label().to_owned();
    windows::later(window.app_handle(), "window ready", move |app| {
        windows::view_ready(app, &label);
    });
}

/// The calling window's view has painted since it heard `berth://window-shown` with this
/// `turn`: the user may see the window.
#[tauri::command]
pub async fn window_painted(window: tauri::WebviewWindow, turn: u32) {
    let label = window.label().to_owned();
    windows::later(window.app_handle(), "window painted", move |app| {
        windows::view_painted(app, &label, turn);
    });
}

/// Looks for a newer Berth now and downloads it; returns at once, the snapshot's update
/// state tells the rest. Does nothing while a check runs or once an update is ready.
#[tauri::command]
pub async fn check_for_update(app: AppHandle) {
    update::check_now(&app);
}

/// Installs the downloaded update: Berth stops as it does to quit, then the installer
/// starts the new version. Does nothing when no update is ready.
#[tauri::command]
pub async fn install_update(app: AppHandle) {
    update::install_later(&app);
}

/// Quits Berth; the exit itself runs [`lifecycle::clean_exit`].
#[tauri::command]
pub async fn quit(app: AppHandle) {
    lifecycle::exit(&app);
}
