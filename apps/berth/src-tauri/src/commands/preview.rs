//! Commands of the dock's window previews: what a dock reports of the pointer, and the
//! panel's content, its answer once drawn, and the choice of a window.

use berth_shell::WindowAction;
use tauri::{AppHandle, WebviewWindow};

use crate::dock::{self, running, ReportStamp};
use crate::foreground::ActivateRefusal;
use crate::preview::{
    self,
    content::{Hover, PanelSize, PreviewContent, Shot},
};

/// Tells which app is under the pointer on the calling dock `window`, with its icon's
/// centre in logical pixels from the view's left; `None` between two icons. Stamped `stamp`
/// by the view; an invalid stamp is ignored. A centre that is not a number counts as none.
#[tauri::command]
pub async fn dock_hover(
    app: AppHandle,
    window: WebviewWindow,
    hover: Option<Hover>,
    stamp: ReportStamp,
) {
    if !stamp.is_valid() {
        return;
    }
    let hover = hover.filter(|h| h.center.is_finite());
    let label = window.label().to_owned();
    preview::later(&app, move |app| dock::hover(app, &label, hover, stamp));
}

/// Closes the preview panel at once: a press on the calling dock `window`, or the start of a
/// drag. Stamped `stamp` by the view, in one count with its hovers; an invalid stamp is
/// ignored.
#[tauri::command]
pub async fn dock_dismiss_preview(app: AppHandle, window: WebviewWindow, stamp: ReportStamp) {
    if !stamp.is_valid() {
        return;
    }
    let label = window.label().to_owned();
    preview::later(&app, move |app| dock::dismiss_preview(app, &label, stamp));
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
        let kept = preview::peek::commit(window);
        preview::dismiss(app);
        let app = app.clone();
        tauri::async_runtime::spawn_blocking(move || {
            let minimized = berth_shell::is_minimized(window);
            berth_shell::activate(window);
            if let Some(number) = kept {
                preview::peek::settle(&app, window, number, minimized);
            }
        });
    });
    Ok(())
}

/// The card under the pointer, by its window's `id`, or `None` off every card: the window
/// is shown at its real size meanwhile. An id of an older content is ignored: the card went,
/// and the new one reports itself. Synchronous, so that Tauri runs it on the main thread in
/// the order the view sent it.
#[tauri::command]
pub fn preview_peek(app: AppHandle, id: Option<u32>) {
    match id.map(|id| running::previewed_window(&app, id)) {
        None => preview::peek::hover(&app, None),
        Some(Ok(window)) => preview::peek::hover(&app, Some(window)),
        Some(Err(_)) => {}
    }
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
    preview::later(&app, preview::peek::hide);
    tauri::async_runtime::spawn_blocking(move || berth_shell::act(window, WindowAction::Close));
    Ok(())
}
