//! Command of the League of Legends settings page: the ranked queue the tile
//! shows. Granted to the settings window only (`capabilities/settings.json`).

use berth_core::core::Refusal;
use berth_core::lol::Queue;
use tauri::AppHandle;

use crate::app;

/// Sets the ranked queue the League of Legends tile follows.
#[tauri::command]
pub async fn set_lol_queue(app: AppHandle, queue: Queue) -> Result<(), Refusal> {
    app::intent(&app, |core| {
        core.set_lol_queue(queue);
        Ok(())
    })
}
