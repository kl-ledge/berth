//! Commands of the desktop tiles: placement, scale, weather and media, and the actions a
//! widget sends its source from a tile or from the top bar.

use berth_core::appearance::accent::AccentChoice;
use berth_core::core::Refusal;
use berth_core::layout::{InstanceId, Size, WidgetKind};
use berth_core::settings::{Motion, Place, ThemeChoice, TransparencyMode, TransparencySlider};
use berth_shell::MediaWatcher;
use serde::Serialize;
use tauri::{AppHandle, Manager};

use super::gallery::screen_of;
use crate::app;
use crate::drag;
use crate::log;
use crate::media::{self, MediaCommand};
use crate::sources::{self, Sources};
use crate::weather_http::WeatherHttp;
use crate::windows::{self, TileMotion, SETTINGS_LABEL};

/// Why a place search returned nothing usable: the view only says it is offline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SearchError {
    /// The request failed or its answer could not be read.
    Offline,
}

/// Starts dragging tile `id` with the cursor.
#[tauri::command]
pub async fn widget_grab(app: AppHandle, id: InstanceId) -> Result<(), Refusal> {
    drag::grab(&app, id)
}

/// Adds a tile of `kind` at the smallest size it has, at the first free cell of the screen
/// the settings window is on now; that window stays open. Resolves to the new tile's id.
///
/// # Errors
///
/// [`Refusal::BadKind`] for a widget that is not there or whose folder is in error;
/// [`Refusal::NoRoom`] when the screen is full, or not known.
#[tauri::command]
pub async fn widget_add(app: AppHandle, kind: String) -> Result<InstanceId, Refusal> {
    let kind = WidgetKind::parse(&kind).ok_or(Refusal::BadKind)?;
    let monitor = app
        .get_webview_window(SETTINGS_LABEL)
        .and_then(|window| screen_of(&window))
        .ok_or(Refusal::NoRoom)?;
    app::intent(&app, |core| core.add_smallest(&kind, &monitor))
}

/// Removes tile `id`.
#[tauri::command]
pub async fn widget_remove(app: AppHandle, id: InstanceId) -> Result<(), Refusal> {
    app::intent(&app, |core| core.remove(id))
}

/// Duplicates tile `id` (same kind and size, the original's screen); the copy flies from
/// the original's centre. Resolves to the copy's id.
#[tauri::command]
pub async fn widget_duplicate(app: AppHandle, id: InstanceId) -> Result<InstanceId, Refusal> {
    // Asked inside the intent, under the core lock: the sync it posts sees the request.
    let motion = app.state::<TileMotion>();
    app::intent(&app, |core| {
        let from = core.tile_frame(id).ok_or(Refusal::UnknownInstance)?.window;
        let new = core.duplicate(id)?;
        motion.expect_birth(new, (from.x + from.w / 2, from.y + from.h / 2));
        Ok(new)
    })
}

/// Says tile `id`'s view is drawn and listens: a flying tile is shown and takes off.
#[tauri::command]
pub async fn tile_drawn(app: AppHandle, id: InstanceId) {
    windows::later(&app, "tile drawn", move |app| {
        windows::birth::drawn(app, id)
    });
}

/// Changes the size of tile `id`.
#[tauri::command]
pub async fn widget_resize(app: AppHandle, id: InstanceId, size: Size) -> Result<(), Refusal> {
    // Asked inside the intent, under the core lock: the sync it posts sees the request.
    let motion = app.state::<TileMotion>();
    app::intent(&app, |core| {
        core.resize(id, size)?;
        motion.expect_moves();
        Ok(())
    })
}

/// Locks or unlocks the layout; locking takes the size pill off.
#[tauri::command]
pub async fn set_locked(app: AppHandle, locked: bool) -> Result<(), Refusal> {
    app::intent(&app, |core| {
        core.set_locked(locked);
        Ok(())
    })?;
    if locked {
        windows::later(&app, "size pill", crate::pill::dismiss);
    }
    Ok(())
}

/// Sets the theme of Berth's windows; Windows' own theme is never touched.
#[tauri::command]
pub async fn set_theme(app: AppHandle, theme: ThemeChoice) -> Result<(), Refusal> {
    app::intent(&app, |core| {
        core.set_theme(theme);
        Ok(())
    })
}

/// Sets Berth's accent colour; Windows' own is never touched.
#[tauri::command]
pub async fn set_accent(app: AppHandle, accent: AccentChoice) -> Result<(), Refusal> {
    app::intent(&app, |core| {
        core.set_accent(accent);
        Ok(())
    })
}

/// Sets the free colour behind the « Personnalisée » accent.
///
/// # Errors
///
/// [`Refusal::BadColour`] when `hex` is not `#rrggbb`; nothing changes then.
#[tauri::command]
pub async fn set_accent_custom(app: AppHandle, hex: String) -> Result<(), Refusal> {
    app::intent(&app, |core| {
        core.set_accent_custom(&hex).map_err(|_| Refusal::BadColour)
    })
}

/// Moves one « Transparence » slider, in percent, `0..=100` (clamped by the core): 0 is
/// opaque, 100 no background. The sync after the intent re-dresses the windows it changes.
#[tauri::command]
pub async fn set_transparency(
    app: AppHandle,
    slider: TransparencySlider,
    pct: u16,
) -> Result<(), Refusal> {
    app::intent(&app, |core| {
        core.set_transparency(slider, pct);
        Ok(())
    })
}

/// Chooses between one transparency for all of Berth and one per part.
#[tauri::command]
pub async fn set_transparency_mode(app: AppHandle, mode: TransparencyMode) -> Result<(), Refusal> {
    app::intent(&app, |core| {
        core.set_transparency_mode(mode);
        Ok(())
    })
}

/// Sets how much Berth's windows move: as Windows says, reduced, or none.
#[tauri::command]
pub async fn set_motion(app: AppHandle, motion: Motion) -> Result<(), Refusal> {
    app::intent(&app, |core| {
        core.set_motion(motion);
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

/// Routes action `name` of tile `tile`, a widget of kind `kind`, to its source.
///
/// # Errors
///
/// `no source for <kind>` when the kind has none; otherwise the source's own message.
/// On success, the JSON value the source answered with.
#[tauri::command]
pub async fn widget_action(
    app: AppHandle,
    kind: String,
    tile: InstanceId,
    name: String,
    payload: serde_json::Value,
) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let sources = app.state::<Sources>();
        let source = sources::find(&sources.0, &kind).ok_or(format!("no source for {kind}"))?;
        source.action(tile, &name, payload)
    })
    .await
    .map_err(|e| format!("widget action: {e}"))?
}

/// Routes action `name` of the widget of kind `kind` in the top bar, an entry of its
/// bar menu, to its source; there is no tile.
///
/// # Errors
///
/// `no source for <kind>` when the kind has none; otherwise the source's own message.
/// On success, the JSON value the source answered with.
#[tauri::command]
pub async fn bar_widget_action(
    app: AppHandle,
    kind: String,
    name: String,
    payload: serde_json::Value,
) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let sources = app.state::<Sources>();
        let source = sources::find(&sources.0, &kind).ok_or(format!("no source for {kind}"))?;
        source.bar_action(&name, payload)
    })
    .await
    .map_err(|e| format!("bar widget action: {e}"))?
}
