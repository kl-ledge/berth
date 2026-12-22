//! Commands of the context menus: open one on a tile, a dock app or the dock's
//! background, show it once drawn, hide it.

use berth_core::core::Refusal;
use tauri::{AppHandle, Manager};

use crate::app::Shared;
use crate::menu::{self, CardSize, MenuTarget};
use crate::windows::Tiles;

/// Opens the menu of `target` at the cursor.
///
/// # Errors
///
/// [`Refusal::UnknownInstance`] when the tile has no window; [`Refusal::UnknownApp`] when
/// the app is neither pinned nor running.
#[tauri::command]
pub async fn open_menu(app: AppHandle, target: MenuTarget) -> Result<(), Refusal> {
    match &target {
        MenuTarget::Tile { id } => {
            app.state::<Tiles>()
                .handle(*id)
                .ok_or(Refusal::UnknownInstance)?;
        }
        MenuTarget::DockApp { key, .. } => {
            app.state::<Shared>()
                .lock()
                .dock_target(key)
                .ok_or(Refusal::UnknownApp)?;
        }
        MenuTarget::DockBackground => {}
    }
    menu::later(&app, move |app| menu::open(app, target));
    Ok(())
}

/// Fits the menu window to `card` (logical pixels), shows and focuses it; its view calls
/// this once it has drawn `target`. An outdated `target` gets the latest opening sent
/// again instead.
#[tauri::command]
pub async fn show_menu(app: AppHandle, target: MenuTarget, card: CardSize) {
    menu::later(&app, move |app| menu::show(app, target, card));
}

/// Hides the menu window.
#[tauri::command]
pub async fn close_menu(app: AppHandle) {
    menu::later(&app, menu::close);
}

/// Whether Windows' glass is behind the calling popup `window` (the menu, the dock's
/// preview) now. Synchronous, so that Tauri runs it on the main thread, where the popups
/// are dressed.
#[tauri::command]
pub fn popup_glass(window: tauri::WebviewWindow) -> bool {
    crate::popup::glass_on(window.label())
}

/// The calling popup's view finished the exit of leave `token`: Rust hides the popup if
/// that leave is still the current one. Synchronous, so that Tauri runs it on the main
/// thread, where the popups' states live.
#[tauri::command]
pub fn popup_out_done(app: AppHandle, window: tauri::WebviewWindow, token: u32) {
    crate::popup::out_done(&app, window.label(), token);
}
