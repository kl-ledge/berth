//! Commands of the external widgets: what the view in a tile announces, which is checked in
//! [`crate::external::gesture`], ending a stuck view, a widget's own settings, and
//! installing and removing widgets, which [`crate::external::install`] does.

use berth_core::core::Refusal;
use berth_core::layout::{InstanceId, WidgetKind};
use tauri::{AppHandle, Manager, WebviewWindow};

use crate::app::{self, Shared};
use crate::external::install::{self, Picked};
use crate::external::{gesture, stop};
use crate::windows;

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

/// Ends the process of the stuck view of `widget` previewed in the calling `window`; answers
/// once it is gone or could not be ended, as [`external_stop`] does.
///
/// # Errors
///
/// [`Refusal::BadKind`] when no such widget is installed. One whose folder is in error is
/// accepted: its last view may still run.
#[tauri::command]
pub async fn external_stop_preview(
    app: AppHandle,
    window: WebviewWindow,
    widget: String,
) -> Result<(), Refusal> {
    let kind = WidgetKind::parse(&widget).ok_or(Refusal::BadKind)?;
    let installed = app.state::<Shared>().lock().installed(&kind).is_some();
    if !installed {
        return Err(Refusal::BadKind);
    }
    stop::stop_kind(&window, kind.as_str(), "the preview").await;
    Ok(())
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

/// Has the person choose the `.zip` of a widget in Windows' dialog, over the settings window;
/// answers once it is unpacked and waits for [`external_install`] or [`external_discard`].
///
/// # Errors
///
/// The French line shown, as for the commands below.
#[tauri::command]
pub async fn external_pick(app: AppHandle) -> Result<Picked, String> {
    let owner = windows::settings_handle().ok_or(FAILED)?;
    blocking(move || install::pick(&app, owner)).await
}

/// Installs the archive that waits under `token`, which is used once.
#[tauri::command]
pub async fn external_install(app: AppHandle, token: String) -> Result<(), String> {
    blocking(move || install::install(&app, &token)).await
}

/// Drops the archive that waits under `token`.
#[tauri::command]
pub async fn external_discard(token: String) -> Result<(), String> {
    blocking(move || {
        install::discard(&token);
        Ok(())
    })
    .await
}

/// Removes the widget `id`, its folder and its settings; its tiles stay.
#[tauri::command]
pub async fn external_uninstall(app: AppHandle, id: String) -> Result<(), String> {
    blocking(move || install::uninstall(&app, &id)).await
}

/// Opens the widgets folder in Windows' file explorer.
#[tauri::command]
pub async fn external_open_folder() -> Result<(), String> {
    blocking(install::open_folder).await
}

const FAILED: &str = "L’opération a échoué.";

/// Runs `work`, which waits for the disk or the person, on a blocking task.
async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .unwrap_or_else(|e| {
            crate::log::line(&format!("external widgets: {e}"));
            Err(FAILED.into())
        })
}

/// Runs a gesture's checks on a blocking task: they may wait for another application.
async fn checked(gesture: impl FnOnce() + Send + 'static) {
    if let Err(e) = tauri::async_runtime::spawn_blocking(gesture).await {
        crate::log::line(&format!("external widgets: {e}"));
    }
}
