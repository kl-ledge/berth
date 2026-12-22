//! Commands of the dock: clicks, icons, hover, pins, separators, order and an
//! application's windows.
//!
//! A click, a window list and a closing carry the `monitor` of the dock they come from, whose
//! windows they are about; without one, they are about all the app's windows.
//!
//! Those that reach another application (launch, activation, window lists, closing) run on
//! a blocking task, never under the core lock.

use berth_core::core::Refusal;
use berth_core::dock::{AppKey, DockApps, DockScreens};
use berth_core::layout::MonitorId;
use berth_core::settings::DockHide;
use tauri::{AppHandle, WebviewWindow};

use crate::app;
use crate::dock::{self, running, ReportStamp, ShellRect};
use crate::foreground::{ActivateRefusal, AppWindowItem};
use crate::log;

/// Launches, brings forward or minimizes the app `key`; `new_instance` always launches.
///
/// # Errors
///
/// [`Refusal::UnknownApp`] when `key` is neither pinned nor running.
#[tauri::command]
pub async fn dock_click(
    app: AppHandle,
    key: String,
    new_instance: bool,
    monitor: Option<MonitorId>,
) -> Result<(), Refusal> {
    tauri::async_runtime::spawn_blocking(move || {
        running::click(&app, &AppKey(key), new_instance, monitor.as_ref())
    })
    .await
    .unwrap_or_else(|e| {
        log::line(&format!("dock click: {e}"));
        Ok(())
    })
}

/// Returns the dock icon whose id the snapshot carries, as a `data:` URL; `None` once no
/// app uses it.
#[tauri::command]
pub async fn dock_icon(app: AppHandle, id: String) -> Option<String> {
    running::icon(&app, &id)
}

/// Fits the glass plate of the calling dock `window` to its shell, `rect` in logical
/// pixels of that dock's view, stamped `stamp` by the view; an invalid rectangle or stamp
/// is ignored.
#[tauri::command]
pub async fn dock_shell(
    app: AppHandle,
    window: WebviewWindow,
    rect: ShellRect,
    stamp: ReportStamp,
) {
    if !rect.is_valid() || !stamp.is_valid() {
        return;
    }
    let (shell, label) = (app.clone(), window.label().to_owned());
    if let Err(e) = app.run_on_main_thread(move || dock::set_shell(&shell, &label, rect, stamp)) {
        log::line(&format!("dock shell: {e}"));
    }
}

/// Whether Windows' acrylic stands behind the calling dock `window`'s shell now.
/// Synchronous, so that Tauri runs it on the main thread, where the docks live.
#[tauri::command]
pub fn dock_glass(window: WebviewWindow) -> bool {
    dock::glass_on(window.label())
}

/// Pins the app `key` to the dock, or unpins it.
///
/// # Errors
///
/// [`Refusal::UnknownApp`] when pinning an app that is neither pinned nor running.
#[tauri::command]
pub async fn dock_pin(app: AppHandle, key: String, pinned: bool) -> Result<(), Refusal> {
    let key = AppKey(key);
    app::intent(&app, |core| core.dock_pin(&key, pinned))?;
    running::refresh_pinned(&app);
    Ok(())
}

/// Adds (`on`) or removes the separator after the pinned app `key`.
///
/// # Errors
///
/// [`Refusal::UnknownApp`] when `key` is not pinned.
#[tauri::command]
pub async fn dock_separator(app: AppHandle, key: String, on: bool) -> Result<(), Refusal> {
    let key = AppKey(key);
    app::intent(&app, |core| core.dock_separator(&key, on))
}

/// Moves the app `key` to rank `to` among the pinned apps, pinning it if it was not.
///
/// # Errors
///
/// [`Refusal::UnknownApp`] when `key` is neither pinned nor running.
#[tauri::command]
pub async fn dock_move(app: AppHandle, key: String, to: usize) -> Result<(), Refusal> {
    let key = AppKey(key);
    app::intent(&app, |core| core.dock_move(&key, to))?;
    running::refresh_pinned(&app);
    Ok(())
}

/// Lists the windows of the app `key` the dock on `monitor` acts on; the ids are valid until
/// the next call.
#[tauri::command]
pub async fn dock_windows(
    app: AppHandle,
    key: String,
    monitor: Option<MonitorId>,
) -> Vec<AppWindowItem> {
    tauri::async_runtime::spawn_blocking(move || {
        running::windows(&app, &AppKey(key), monitor.as_ref())
    })
    .await
    .unwrap_or_else(|e| {
        log::line(&format!("dock windows: {e}"));
        Vec::new()
    })
}

/// Brings forward the window `id` names in the last `dock_windows` list.
///
/// # Errors
///
/// [`ActivateRefusal::StaleWindow`] when the id is from an older list.
#[tauri::command]
pub async fn dock_activate_window(app: AppHandle, id: u32) -> Result<(), ActivateRefusal> {
    let window = running::listed_window(&app, id)?;
    tauri::async_runtime::spawn_blocking(move || berth_shell::activate(window));
    Ok(())
}

/// Asks the windows of the app `key` on the screen of the dock on `monitor` to close, or all
/// of them when that dock shows them all; none when `monitor` is no longer connected.
#[tauri::command]
pub async fn dock_close(app: AppHandle, key: String, monitor: Option<MonitorId>) {
    tauri::async_runtime::spawn_blocking(move || {
        running::close(&app, &AppKey(key), monitor.as_ref());
    });
}

/// Sets the dock scale in percent (snapped and clamped by the core); the dock follows.
#[tauri::command]
pub async fn set_dock_pct(app: AppHandle, pct: u16) -> Result<(), Refusal> {
    app::intent(&app, |core| {
        core.set_dock_pct(pct);
        Ok(())
    })
}

/// Sets the gap between dock icons in pixels (clamped by the core).
#[tauri::command]
pub async fn set_dock_gap(app: AppHandle, gap: u16) -> Result<(), Refusal> {
    app::intent(&app, |core| {
        core.set_dock_gap(gap);
        Ok(())
    })
}

/// Shows the dock on the primary screen only or on every screen; the dock windows follow.
#[tauri::command]
pub async fn set_dock_screens(app: AppHandle, screens: DockScreens) -> Result<(), Refusal> {
    app::intent(&app, |core| {
        core.set_dock_screens(screens);
        Ok(())
    })
}

/// Chooses which open apps each screen's dock shows; the dock windows follow.
#[tauri::command]
pub async fn set_dock_apps(app: AppHandle, apps: DockApps) -> Result<(), Refusal> {
    app::intent(&app, |core| {
        core.set_dock_apps(apps);
        Ok(())
    })
}

/// Chooses when the dock steps aside (« Masquer le dock »); the docks, the tiles and the
/// placement zones follow.
#[tauri::command]
pub async fn set_dock_hide(app: AppHandle, mode: DockHide) -> Result<(), Refusal> {
    app::intent(&app, |core| {
        core.set_dock_hide(mode);
        Ok(())
    })
}

/// Turns the magnification of the dock icons under the pointer on or off.
#[tauri::command]
pub async fn set_dock_magnify(app: AppHandle, on: bool) -> Result<(), Refusal> {
    app::intent(&app, |core| {
        core.set_dock_magnify(on);
        Ok(())
    })
}
