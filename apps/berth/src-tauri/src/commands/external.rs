//! Commands of the external widgets: what the view in a tile announces, which is checked in
//! [`crate::external::gesture`], ending a stuck view, and a widget's own settings.

use berth_core::core::Refusal;
use berth_core::layout::{InstanceId, WidgetKind};
use tauri::{AppHandle, WebviewWindow};

use crate::app;
use crate::external::{gesture, stop};

/// The view of tile `id` announces a press of `button` (0 primary, 1 middle, 2 secondary).
/// Does nothing unless that button is down and the pointer over the tile.
#[tauri::command]
pub async fn external_press(app: AppHandle, id: InstanceId, button: u8) {
    checked(move || gesture::press(&app, id, button)).await;
}

/// The view of tile `id` announces a right click. Does nothing unless a right press was
/// accepted on the tile shortly before and the pointer is still over it.
#[tauri::command]
pub async fn external_menu(app: AppHandle, id: InstanceId) {
    checked(move || gesture::menu(&app, id)).await;
}

/// The view of tile `id` announces the pointer entering (`over`) or leaving.
#[tauri::command]
pub async fn external_hover(app: AppHandle, id: InstanceId, over: bool) {
    checked(move || gesture::hover(&app, id, over)).await;
}

/// Ends the process of the stuck view of tile `id`, the calling `window`; answers once it is
/// gone or could not be ended, so that a new view does not start in it.
#[tauri::command]
pub async fn external_stop(app: AppHandle, window: WebviewWindow, id: InstanceId) {
    stop::stop(&app, &window, id).await;
}

/// Sets the setting `key` of the external widget `widget` to `value`.
///
/// # Errors
///
/// [`Refusal::BadKind`] when no such widget is installed, [`Refusal::BadValue`] when it does
/// not declare the setting or refuses the value.
#[tauri::command]
pub async fn external_set(
    app: AppHandle,
    widget: String,
    key: String,
    value: serde_json::Value,
) -> Result<(), Refusal> {
    let kind = WidgetKind::parse(&widget).ok_or(Refusal::BadKind)?;
    app::intent(&app, |core| core.set_external_value(&kind, &key, value))
}

/// Runs a gesture's checks on a blocking task: they may wait for another application.
async fn checked(gesture: impl FnOnce() + Send + 'static) {
    if let Err(e) = tauri::async_runtime::spawn_blocking(gesture).await {
        crate::log::line(&format!("external widgets: {e}"));
    }
}
