//! Commands of the notification area and of the active application's menu.

use berth_core::bar::TrayKey;
use berth_core::core::Refusal;
use tauri::{AppHandle, WebviewWindow};

use crate::app;
use crate::foreground::{self, ActivateRefusal, AppAction, AppWindowItem};
use crate::log;
use crate::tray::{self, TrayButton};

/// Pins the icon `key` to the bar, or moves it back to the overflow.
#[tauri::command]
pub async fn tray_pin(app: AppHandle, key: String, pinned: bool) -> Result<(), Refusal> {
    let key = TrayKey(key);
    app::intent(&app, |core| {
        core.pin_tray(&key, pinned);
        Ok(())
    })
}

/// Sends `button` to the icon `key`, at the cursor; a key with no icon is ignored.
#[tauri::command]
pub async fn tray_click(app: AppHandle, key: String, button: TrayButton) {
    tray::click(&app, &TrayKey(key), button);
}

/// Returns the tray image whose id the snapshot carries, as a `data:` URL; `None` once no
/// icon uses it.
#[tauri::command]
pub async fn tray_image(app: AppHandle, id: String) -> Option<String> {
    tray::image(&app, &id)
}

/// Returns the active application's icon whose id the snapshot carries, as a `data:` URL;
/// `None` once another application is in front.
#[tauri::command]
pub async fn app_icon(app: AppHandle, id: String) -> Option<String> {
    foreground::icon(&app, &id)
}

/// Closes the calling bar's menu, then performs `action` on the window in front, without
/// waiting for it.
#[tauri::command]
pub async fn app_action(app: AppHandle, window: WebviewWindow, action: AppAction) {
    foreground::act_from_menu(&app, window.label(), action);
}

/// Whether the window in front is maximized.
#[tauri::command]
pub async fn app_maximized(app: AppHandle) -> bool {
    foreground::maximized(&app)
}

/// Lists the active application's windows; the ids are valid until the next call.
#[tauri::command]
pub async fn app_windows(app: AppHandle) -> Vec<AppWindowItem> {
    tauri::async_runtime::spawn_blocking(move || foreground::windows(&app))
        .await
        .unwrap_or_else(|e| {
            log::line(&format!("app windows: {e}"));
            Vec::new()
        })
}

/// Closes the calling bar's menu, giving the foreground to the window `id` names in the
/// last `app_windows` list. A stale id still closes the menu.
///
/// # Errors
///
/// [`ActivateRefusal::StaleWindow`] when the id is from an older list or the active
/// application changed since.
#[tauri::command]
pub async fn app_activate(
    app: AppHandle,
    window: WebviewWindow,
    id: u32,
) -> Result<(), ActivateRefusal> {
    foreground::activate_from_menu(&app, window.label(), id)
}
