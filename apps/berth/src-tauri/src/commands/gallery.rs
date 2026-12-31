//! Commands of the widget gallery: open it on a screen, show it once drawn, close it, read
//! the desktop picture of its screen, and add a widget from it.

use berth_core::core::Refusal;
use berth_core::layout::{InstanceId, MonitorId, Size, WidgetKind};
use tauri::{AppHandle, Manager};

use crate::app::Shared;
use crate::gallery::{self, CardRect, GalleryAt};

/// Opens the gallery on the screen `at` names; without `at`, on the screen under the
/// centre of the calling `window` (the settings window's way).
///
/// # Errors
///
/// [`Refusal::UnknownInstance`] when the tile is not shown.
#[tauri::command]
pub async fn open_widget_gallery(
    app: AppHandle,
    window: tauri::WebviewWindow,
    at: Option<GalleryAt>,
) -> Result<(), Refusal> {
    let monitor = match at {
        Some(GalleryAt::Tile { id }) => {
            app.state::<Shared>()
                .lock()
                .tile_frame(id)
                .ok_or(Refusal::UnknownInstance)?
                .monitor
        }
        Some(GalleryAt::Monitor { id }) => id,
        None => screen_of(&window).unwrap_or_else(|| MonitorId(String::new())),
    };
    gallery::later(&app, move |app| gallery::open(app, monitor));
    Ok(())
}

/// The screen under the centre of `window`; `None` when Windows cannot tell.
pub(super) fn screen_of(window: &tauri::WebviewWindow) -> Option<MonitorId> {
    window_center(window)
        .and_then(berth_shell::monitor_at)
        .map(MonitorId)
}

/// The centre of `window`, in physical pixels; `None` when Windows cannot tell.
fn window_center(window: &tauri::WebviewWindow) -> Option<(i32, i32)> {
    let position = window.outer_position().ok()?;
    let size = window.outer_size().ok()?;
    let half = |side: u32| i32::try_from(side / 2).unwrap_or(0);
    Some((
        position.x + half(size.width),
        position.y + half(size.height),
    ))
}

/// Puts the gallery window above its screen's dock, shows and
/// focuses it; its view calls this once it has drawn opening `count`. An older opening
/// is ignored.
#[tauri::command]
pub async fn show_gallery(app: AppHandle, count: u32) {
    gallery::later(&app, move |app| gallery::show(app, count));
}

/// Closes the gallery, handing the foreground back to the window that had it.
#[tauri::command]
pub async fn close_gallery(app: AppHandle) {
    gallery::later(&app, gallery::close);
}

/// The desktop picture of the gallery's screen as a `data:` URL, at most 1024 px on a side;
/// `null` when there is none to read.
#[tauri::command]
pub async fn gallery_wallpaper(app: AppHandle) -> Option<String> {
    tauri::async_runtime::spawn_blocking(move || gallery::wallpaper(&app))
        .await
        .unwrap_or(None)
}

/// Adds a widget of `kind` at `size` on the gallery's screen, flying from `card` (the
/// widget's place in the gallery, logical pixels); the gallery then closes. Resolves to the
/// new tile's id.
///
/// # Errors
///
/// [`Refusal::BadKind`] for an invalid kind; [`Refusal::BadValue`] for a size the widget does
/// not allow; [`Refusal::NoRoom`] when the screen is full,
/// and the gallery stays open.
#[tauri::command]
pub async fn gallery_add(
    app: AppHandle,
    kind: String,
    size: Size,
    card: CardRect,
) -> Result<InstanceId, Refusal> {
    let kind = WidgetKind::parse(&kind).ok_or(Refusal::BadKind)?;
    gallery::add(&app, kind, size, card)
}
