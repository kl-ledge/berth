# berth-core

State, settings and widget layout. No dependency on Windows or Tauri.

Glass surfaces have no window margin (`layout::window_margin`, `Surface::is_glass`): their window is the card, while cells and drop rectangles stay the same.

Public interface: `core::Core` (state, intents, snapshot, weather refresh cycle: `set_place`, `weather_request`, `weather_fetched`), `layout`, `settings`, `snapshot`, and `weather` (Open-Meteo URLs `forecast_url`/`search_url`, parsers `parse_forecast`/`parse_places`, WMO mapping `sky_from_wmo`/`sky_label`, `WeatherView`). Nothing here does I/O: the app fetches and hands the bodies over.

Test: `tools/win/berth-win cargo test -p berth-core`.
