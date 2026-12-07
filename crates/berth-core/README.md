# berth-core

State, settings and widget layout. No dependency on Windows or Tauri.

Glass surfaces have no window margin (`layout::window_margin`, `Surface::is_glass`): their window is the card, while cells and drop rectangles stay the same.

Public interface: `core::Core` (state, intents, snapshot, weather refresh cycle: `set_place`, `weather_request`, `weather_fetched`), `layout`, `settings`, `snapshot`, and `weather` (Open-Meteo URLs `forecast_url`/`search_url`, parsers `parse_forecast`/`parse_places`, WMO mapping `sky_from_wmo`/`sky_label`, `WeatherView`). Nothing here does I/O: the app fetches and hands the bodies over.

Top bar (`bar`): geometry (`bar_height`, `bar_rect`, `open_rect`), fullscreen memory (`Fullscreen`, `Observation`, `WindowId`: one covering window per monitor), notification area (`TrayKey`, `TrayIcon`, `tray_name`: the tooltip's first non-blank line, else the application's name; `tray_view` into a `TrayView` of pinned and overflow icons) and status (`StatusView` with `VolumeView`, `NetworkView`, `BatteryView`). The matching `Core` intents: `bar_layout` (one `BarPlacement` per monitor, hidden where a window is fullscreen), `set_bar_pct`, `observe_window`, `set_active_app`, `set_tray`, `pin_tray` and `set_status`.

Test: `tools/win/berth-win cargo test -p berth-core`.
