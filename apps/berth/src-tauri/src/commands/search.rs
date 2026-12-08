//! Commands of the search panel, and of the settings and menu entries that open it or
//! turn its hotkey on and off.

use berth_core::core::Refusal;
use berth_core::search::Results;
use tauri::AppHandle;

use crate::search::{self, window, SearchRefusal};

/// Opens the search panel, or closes it when it is open.
#[tauri::command]
pub async fn open_search(app: AppHandle) {
    window::later(&app, window::toggle);
}

/// Answers `text` without files; `query_id` comes back in the results.
#[tauri::command]
pub async fn search_query(app: AppHandle, query_id: u64, text: String) -> Results {
    search::query(&app, query_id, &text)
}

/// Answers `text` with the files of the Windows Search index; without them when the
/// text is shorter than two characters or the index fails or is too slow.
#[tauri::command]
pub async fn search_files(app: AppHandle, query_id: u64, text: String) -> Results {
    search::with_files(app, query_id, text).await
}

/// Opens the result `key` (its folder when `reveal`) and closes the panel.
///
/// # Errors
///
/// [`SearchRefusal::UnknownResult`] for a key that was not offered;
/// [`SearchRefusal::Failed`] when Windows could not open it.
#[tauri::command]
pub async fn search_open(app: AppHandle, key: String, reveal: bool) -> Result<(), SearchRefusal> {
    search::open(app, key, reveal).await
}

/// Closes the panel and gives the foreground back to the window that had it.
#[tauri::command]
pub async fn search_close(app: AppHandle) {
    window::later(&app, window::close);
}

/// Fits the window to a card `height` logical px high, bounded to 56..=800.
#[tauri::command]
pub async fn search_resize(app: AppHandle, height: f64) {
    let height = search::card_height(height);
    window::later(&app, move |app| window::resize(app, height));
}

/// Whether Windows' acrylic is behind the search window now. Synchronous, so that Tauri
/// runs it on the main thread, where the window's glass is put on and off.
#[tauri::command]
pub fn search_glass(app: AppHandle) -> bool {
    window::glass(&app)
}

/// Returns the application icon whose id a result carries, as a `data:` URL.
#[tauri::command]
pub async fn search_icon(app: AppHandle, id: String) -> Option<String> {
    search::icon(&app, &id)
}

/// Turns the Alt+Space hotkey on or off, then registers or releases it.
///
/// # Errors
///
/// None in practice: the setting always changes.
#[tauri::command]
pub async fn set_search_hotkey(app: AppHandle, on: bool) -> Result<(), Refusal> {
    search::set_hotkey(app, on).await
}
