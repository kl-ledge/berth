# berth-core

State, settings and widget layout. No dependency on Windows or Tauri.

Glass surfaces have no window margin (`layout::window_margin`, `Surface::is_glass`): their window is the card, while cells and drop rectangles stay the same.

Public interface: `core::Core` (state, intents, snapshot, weather refresh cycle: `set_place`, `weather_request`, `weather_fetched`), `layout`, `settings`, `snapshot`, and `weather` (Open-Meteo URLs `forecast_url`/`search_url`, parsers `parse_forecast`/`parse_places`, WMO mapping `sky_from_wmo`/`sky_label`, `WeatherView`). Nothing here does I/O: the app fetches and hands the bodies over.

Top bar (`bar`): geometry (`bar_height`, `bar_rect`, `open_rect`), fullscreen memory (`Fullscreen`, `Observation`, `WindowId`: one covering window per monitor), notification area (`TrayKey`, `TrayIcon`, `tray_name`: the tooltip's first non-blank line, else the application's name; `tray_view` into a `TrayView` of pinned and overflow icons), the status for the control center (ADR 0008: `StatusView` with `VolumeView`, `NetworkView`, `BatteryView`, the active outputs `OutputView`, Bluetooth as a `Toggle`, dark mode and do not disturb) and each screen's brightness (`Brightness`: `Reading`, `Unsupported` or `Level { percent }`; `MonitorBrightness`; `percent_of` and `raw_of` between a percentage and the screen's DDC/CI range). While a menu or the control center is open, `open_rect` adds `PANEL_HEIGHT` (560 logical pixels) under the bar. The matching `Core` intents: `bar_layout` (one `BarPlacement` per monitor, hidden where a window is fullscreen), `set_bar_pct`, `observe_window`, `set_active_app`, `set_tray`, `pin_tray`, `set_status` and `set_brightness`.

Dock (`dock`): stable identity (`AppKey`), stored entries (`DockEntry`, `default_dock`, `normalize`) and what the dock shows (`RunningApp`, `dock_view` into `DockItemView` items of a `DockView`). The matching `Core` intents: `set_running`, `set_active_key`, `set_pinned_icon`, `dock_pin`, `dock_separator`, `dock_move`, `dock_target`, `set_dock_pct`, `set_dock_gap` and `set_dock_magnify`; they refuse an app that is neither pinned nor running with `Refusal::UnknownApp`.

Dock geometry (`dock::geometry`): `dock_reserve` (the strip at the bottom of the monitor's full bounds, full width), `dock_rect` (the dock window, centred, wider than the shell for the magnifier) and `hover_rect` (the same bottom edge, raised). `work_area_clears_strip` says whether a work area already ends at that strip; `StripCatchUp` holds tile placement until it does, after the strip was lost. `Core::dock_layout` returns the rectangles with the monitor and visibility as a `DockPlacement`.

Test: `tools/win/berth-win cargo test -p berth-core`.
