//! Top bar state that does not depend on Windows.
//!
//! `geometry` places the bar on a monitor, `fullscreen` tracks which monitors
//! a fullscreen window covers, `tray` models the notification area,
//! `restart` decides which of its icons an Explorer restart keeps, `status`
//! holds the readouts the bar shows, `brightness` each screen's brightness
//! and its DDC range mapping, and `panel` which bar panel is open. Nothing
//! here draws or talks to the shell.

mod brightness;
mod fullscreen;
mod geometry;
mod panel;
mod restart;
mod status;
mod tray;

pub use brightness::{percent_of, raw_of, Brightness, MonitorBrightness};
pub use fullscreen::{Fullscreen, Observation, WindowId};
pub use geometry::{bar_height, bar_rect, open_rect, BAR_HEIGHT, PANEL_HEIGHT};
pub use panel::{BarPanelView, PanelTarget};
pub use restart::{
    early_re_adds, identity, restart_call_line, reuses_entry, stale, IconId, Known, Phase,
    RestartCall, Sweep, Swept, TrayCommand, EARLY_WINDOW_MS, RESTART_CALL_LOG_CAP,
};
pub use status::{BatteryView, NetworkView, OutputView, StatusView, Toggle, VolumeView};
pub use tray::{tray_name, tray_view, TrayIcon, TrayKey, TrayView};
