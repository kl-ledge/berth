//! Tauri commands: each validates its arguments, calls the core through
//! [`app::intent`] and returns the result.
//!
//! Intents are `async` so that they run off the main thread: the window work
//! they trigger is posted to it, never waited for.

use berth_core::core::Refusal;
use berth_core::layout::{InstanceId, Size, WidgetKind};
use berth_core::settings::{Place, Surface};
use berth_core::snapshot::Snapshot;
use berth_shell::MediaWatcher;
use serde::Serialize;
use tauri::{AppHandle, Manager};

use crate::app::{self, Shared};
use crate::drag;
use crate::lifecycle;
use crate::log;
use crate::media::{self, MediaCommand};
use crate::menu;
use crate::weather_http::WeatherHttp;
use crate::windows::{self, SettingsPage, Tiles};

/// Why a place search returned nothing usable: the view only says it is offline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SearchError {
    /// The request failed or its answer could not be read.
    Offline,
}

/// Returns the current snapshot, for a view's first paint.
#[tauri::command]
pub async fn get_snapshot(app: AppHandle) -> Snapshot {
    app.state::<Shared>().snapshot()
}

/// Starts dragging tile `id` with the cursor.
#[tauri::command]
pub async fn widget_grab(app: AppHandle, id: InstanceId) -> Result<(), Refusal> {
    drag::grab(&app, id)
}

/// Adds a tile at the first free cell of the primary monitor.
#[tauri::command]
pub async fn widget_add(
    app: AppHandle,
    kind: WidgetKind,
    size: Size,
) -> Result<InstanceId, Refusal> {
    app::intent(&app, |core| core.add(kind, size, None))
}

/// Removes tile `id`.
#[tauri::command]
pub async fn widget_remove(app: AppHandle, id: InstanceId) -> Result<(), Refusal> {
    app::intent(&app, |core| core.remove(id))
}

/// Changes the size of tile `id`.
#[tauri::command]
pub async fn widget_resize(app: AppHandle, id: InstanceId, size: Size) -> Result<(), Refusal> {
    app::intent(&app, |core| core.resize(id, size))
}

/// Locks or unlocks the layout.
#[tauri::command]
pub async fn set_locked(app: AppHandle, locked: bool) -> Result<(), Refusal> {
    app::intent(&app, |core| {
        core.set_locked(locked);
        Ok(())
    })
}

/// Sets the tile surface style.
#[tauri::command]
pub async fn set_surface(app: AppHandle, surface: Surface) -> Result<(), Refusal> {
    app::intent(&app, |core| {
        core.set_surface(surface);
        Ok(())
    })
}

/// Sets the widget scale in percent (clamped by the core).
#[tauri::command]
pub async fn set_widget_pct(app: AppHandle, pct: u16) -> Result<(), Refusal> {
    app::intent(&app, |core| {
        core.set_widget_pct(pct);
        Ok(())
    })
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

/// Looks up places matching `query`; a blank query matches nothing.
///
/// # Errors
///
/// [`SearchError::Offline`] when the lookup fails; the cause is logged.
#[tauri::command]
pub async fn weather_search(app: AppHandle, query: String) -> Result<Vec<Place>, SearchError> {
    let query = query.trim();
    if query.is_empty() {
        return Ok(Vec::new());
    }
    app.state::<WeatherHttp>().search(query).await.map_err(|e| {
        log::line(&format!("weather search: {e}"));
        SearchError::Offline
    })
}

/// Chooses the weather place, or clears it with `None`, then refreshes.
#[tauri::command]
pub async fn weather_set_place(app: AppHandle, place: Option<Place>) -> Result<(), Refusal> {
    app::intent(&app, |core| {
        core.set_place(place);
        Ok(())
    })?;
    app.state::<WeatherHttp>().wake();
    Ok(())
}

/// Passes a transport command to the current media session, without waiting for the
/// player; nothing happens when no watcher runs. The new state arrives in a snapshot.
#[tauri::command]
pub async fn media_command(app: AppHandle, action: MediaCommand) {
    if let Some(watcher) = app.try_state::<MediaWatcher>() {
        watcher.send(action.into());
    }
}

/// Returns the cover whose id the snapshot carries, as a `data:` URL; `None` once another
/// cover is current.
#[tauri::command]
pub async fn media_art(app: AppHandle, id: String) -> Option<String> {
    media::art(&app, &id)
}

/// Shows and focuses the settings window; on `page` when given, else a new window
/// opens on Appearance and an open one keeps its page.
#[tauri::command]
pub async fn open_settings(app: AppHandle, page: Option<SettingsPage>) {
    windows::open_settings_later(&app, page);
}

/// Hides the settings window; it keeps its page for the next opening.
#[tauri::command]
pub async fn close_settings(app: AppHandle) {
    let handle = app.clone();
    if let Err(e) = app.run_on_main_thread(move || windows::close_settings(&handle)) {
        log::line(&format!("settings window: {e}"));
    }
}

/// Quits Berth; the exit itself runs [`lifecycle::clean_exit`].
#[tauri::command]
pub async fn quit(app: AppHandle) {
    app.exit(0);
}

/// Opens the menu of tile `id` at the cursor.
///
/// # Errors
///
/// [`Refusal::UnknownInstance`] when the tile has no window.
#[tauri::command]
pub async fn open_menu(app: AppHandle, id: InstanceId) -> Result<(), Refusal> {
    app.state::<Tiles>()
        .handle(id)
        .ok_or(Refusal::UnknownInstance)?;
    menu::later(&app, move |app| menu::open(app, id));
    Ok(())
}

/// Shows and focuses the menu window; its view calls this once it has drawn tile `id`.
/// An outdated `id` gets the latest opening sent again instead.
#[tauri::command]
pub async fn show_menu(app: AppHandle, id: InstanceId) {
    menu::later(&app, move |app| menu::show(app, id));
}

/// Hides the menu window.
#[tauri::command]
pub async fn close_menu(app: AppHandle) {
    menu::later(&app, menu::close);
}
