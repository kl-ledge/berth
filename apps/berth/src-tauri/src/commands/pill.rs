//! Commands of the size pill: the pointer on a tile and on the pill, and showing the pill
//! once its view has drawn.

use berth_core::layout::InstanceId;
use tauri::AppHandle;

use crate::menu::CardSize;
use crate::{pill, windows};

/// The pointer entered (`over`) or left tile `id`; its view sends this.
#[tauri::command]
pub async fn size_pill_hover(app: AppHandle, id: InstanceId, over: bool) {
    pill::tile_hover(&app, id, over);
}

/// The pointer entered (`over`) or left the size pill; its view sends this.
#[tauri::command]
pub async fn size_pill_pointer(app: AppHandle, over: bool) {
    pill::pill_pointer(&app, over);
}

/// Puts the pill window, fitted to `card` (logical pixels), on tile `id`'s bottom edge and
/// shows it without activating it; its view calls this once it has drawn opening `count`.
/// An older opening, or a pill no longer wanted, is ignored.
#[tauri::command]
pub async fn show_size_pill(app: AppHandle, id: InstanceId, count: u32, card: CardSize) {
    windows::later(&app, "size pill", move |app| {
        pill::show(app, id, count, card)
    });
}
