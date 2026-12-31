//! Commands of the resize handle: the pointer on it, showing it once its view has drawn,
//! and the press that starts the gesture.

use berth_core::core::Refusal;
use berth_core::layout::InstanceId;
use tauri::AppHandle;

use crate::{grip, pill, windows};

/// Puts the handle's window on tile `id`'s corner and shows it without activating it; its
/// view calls this once it listens and has drawn opening `count`. An older opening, or a
/// handle no longer wanted, is ignored.
#[tauri::command]
pub async fn show_size_grip(app: AppHandle, id: InstanceId, count: u32) {
    windows::later(&app, "size grip", move |app| {
        pill::show_grip(app, id, count)
    });
}

/// The pointer entered (`over`) or left the resize handle; its view sends this.
#[tauri::command]
pub async fn size_grip_pointer(app: AppHandle, over: bool) {
    pill::grip_pointer(&app, over);
}

/// Starts resizing tile `id` by its corner; its view sends this on a primary press.
#[tauri::command]
pub async fn widget_resize_grab(app: AppHandle, id: InstanceId) -> Result<(), Refusal> {
    grip::grab(&app, id)
}
