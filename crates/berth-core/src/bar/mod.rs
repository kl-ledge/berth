//! Top bar state that does not depend on Windows.
//!
//! `geometry` places the bar on a monitor, `fullscreen` tracks which monitors
//! a fullscreen window covers, `tray` models the notification area and
//! `status` holds the readouts the bar shows. Nothing here draws or talks to
//! the shell.

mod fullscreen;
mod geometry;
mod status;
mod tray;

pub use fullscreen::{Fullscreen, Observation, WindowId};
pub use geometry::{bar_height, bar_rect, open_rect, BAR_HEIGHT, PANEL_HEIGHT};
pub use status::{BatteryView, NetworkView, StatusView, VolumeView};
pub use tray::{tray_name, tray_view, TrayIcon, TrayKey, TrayView};
