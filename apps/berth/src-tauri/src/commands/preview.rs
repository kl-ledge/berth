//! Commands of the dock's window previews: what a dock reports of the pointer, and the
//! panel's content, its answer once drawn, and the choice of a window.

use berth_shell::WindowAction;
use tauri::{AppHandle, WebviewWindow};

use crate::dock::{self, running};
use crate::foreground::ActivateRefusal;
use crate::preview::{
    self,
    content::{Hover, PanelSize, PreviewContent, Shot},
};

/// Tells which app is under the pointer on the calling dock `window`, with its icon's
/// centre in logical pixels from the view's left; `None` between two icons. A centre that
/// is not a number counts as none.
#[tauri::command]
pub async fn dock_hover(app: AppHandle, window: WebviewWindow, hover: Option<Hover>) {
    let hover = hover.filter(|h| h.center.is_finite());
    let label = window.label().to_owned();
    preview::later(&app, move |app| dock::hover(app, &label, hover));
}

/// Closes the preview panel at once: a press on the dock, or the start of a drag.
#[tauri::command]
pub async fn dock_dismiss_preview(app: AppHandle) {
    preview::later(&app, preview::dismiss);
}

/// Returns the open panel's content, for the view's first paint; `None` while it is closed.
/// Synchronous, so that Tauri runs it on the main thread, where the panel lives.
#[tauri::command]
pub fn preview_content() -> Option<PreviewContent> {
    preview::current()
}

/// Places and shows the panel: its view has drawn `opening` on a card of size `card`, with
/// the pictures at `shots`, in logical pixels of the view. An invalid size, or an older
/// opening, is ignored.
#[tauri::command]
pub async fn preview_ready(app: AppHandle, opening: u32, card: PanelSize, shots: Vec<Shot>) {
    if card.is_valid() {
        preview::later(&app, move |app| preview::ready(app, opening, card, &shots));
    }
}

/// Closes the panel, then brings forward the window `id` names in its content.
///
/// # Errors
///
/// [`ActivateRefusal::StaleWindow`] when the id is from an older content.
#[tauri::command]
pub async fn preview_activate(app: AppHandle, id: u32) -> Result<(), ActivateRefusal> {
    let window = running::previewed_window(&app, id)?;
    preview::later(&app, move |app| {
        preview::dismiss(app);
        tauri::async_runtime::spawn_blocking(move || berth_shell::activate(window));
    });
    Ok(())
}

/// Asks the window `id` names in the panel's content, and no other, to close; the panel
/// follows once the window is gone.
///
/// # Errors
///
/// [`ActivateRefusal::StaleWindow`] when the id is from an older content.
#[tauri::command]
pub async fn preview_close_window(app: AppHandle, id: u32) -> Result<(), ActivateRefusal> {
    let window = running::previewed_window(&app, id)?;
    tauri::async_runtime::spawn_blocking(move || berth_shell::act(window, WindowAction::Close));
    Ok(())
}
