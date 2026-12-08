//! Commands of window placement: the margin set from the Windows settings page.

use berth_core::core::Refusal;
use tauri::AppHandle;

use crate::app;

/// Sets the margin around placed windows in pixels (clamped by the core).
#[tauri::command]
pub async fn set_window_gap(app: AppHandle, gap: u16) -> Result<(), Refusal> {
    app::intent(&app, |core| {
        core.set_window_gap(gap);
        Ok(())
    })
}
