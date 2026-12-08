//! Commands of the aircraft settings page: where to search, how far, and the
//! adsb.lol key. Granted to the settings window only (`capabilities/settings.json`).

use berth_core::aircraft::Coords;
use berth_core::core::Refusal;
use tauri::AppHandle;

use crate::app;

/// Sets whether the weather place is followed, the house's position and the
/// radius in km (clamped by the core; an invalid position is dropped).
#[tauri::command]
pub async fn set_aircraft(
    app: AppHandle,
    follow_weather: bool,
    position: Option<Coords>,
    radius_km: u16,
) -> Result<(), Refusal> {
    app::intent(&app, |core| {
        core.set_aircraft(follow_weather, position, radius_km);
        Ok(())
    })
}

/// Sets the adsb.lol key; `null` or blank removes it. The key is saved in the
/// settings file and never published to the views.
#[tauri::command]
pub async fn set_aircraft_key(app: AppHandle, key: Option<String>) -> Result<(), Refusal> {
    app::intent(&app, |core| {
        core.set_aircraft_key(key);
        Ok(())
    })
}
