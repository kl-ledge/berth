//! Commands of the status bubble: what a bar reports of the pointer on its status
//! pictograms, and the bubble's content and its answer once drawn.

use tauri::{AppHandle, WebviewWindow};

use crate::dock::ReportStamp;
use crate::preview::content::PanelSize;
use crate::status_tip::{self, StatusHover, StatusTipContent};

/// Tells which status pictogram is under the pointer on the calling bar `window`, with its
/// centre in logical pixels from the view's left; `None` between two or off them. Stamped
/// `stamp` by the view; an invalid stamp is ignored. A centre that is not a number counts
/// as none.
#[tauri::command]
pub async fn bar_status_hover(
    app: AppHandle,
    window: WebviewWindow,
    hover: Option<StatusHover>,
    stamp: ReportStamp,
) {
    if !stamp.is_valid() {
        return;
    }
    let hover = hover.filter(|h| h.center.is_finite());
    let label = window.label().to_owned();
    status_tip::later(&app, move |app| {
        status_tip::hover(app, &label, hover, stamp);
    });
}

/// Closes the status bubble at once: a press on the calling bar `window`'s status button.
/// Stamped `stamp` by the view, in one count with its hovers; an invalid stamp is ignored.
#[tauri::command]
pub async fn bar_status_dismiss(app: AppHandle, window: WebviewWindow, stamp: ReportStamp) {
    if !stamp.is_valid() {
        return;
    }
    let label = window.label().to_owned();
    status_tip::later(&app, move |app| {
        status_tip::dismiss_from(app, &label, stamp);
    });
}

/// Returns the open bubble's content, for the view's first paint; `None` while it is
/// closed. Synchronous, so that Tauri runs it on the main thread, where the bubble lives.
#[tauri::command]
pub fn status_tip_content() -> Option<StatusTipContent> {
    status_tip::current()
}

/// Places and shows the bubble: its view has drawn `opening` on a card of size `card`, in
/// logical pixels. A repeat for the same opening places it again. An invalid size, or an
/// older opening, is ignored.
#[tauri::command]
pub async fn status_tip_ready(app: AppHandle, opening: u32, card: PanelSize) {
    if card.is_valid() {
        status_tip::later(&app, move |app| status_tip::ready(app, opening, card));
    }
}
