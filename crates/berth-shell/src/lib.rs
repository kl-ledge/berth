//! Windows integration for Berth: monitors, reserved space (top app bars), native bar,
//! desktop layer, notification area, system media session, guard process, start with Windows,
//! glass and the run log.
//!
//! All `unsafe` and every Win32 call lives in this crate. It is empty on other
//! platforms and does not depend on Tauri.

#![warn(missing_docs)]

#[cfg(windows)]
mod activation;
#[cfg(windows)]
mod app_info;
#[cfg(windows)]
mod appbar;
#[cfg(windows)]
mod autostart;
#[cfg(windows)]
mod desktop_layer;
#[cfg(windows)]
mod drag;
#[cfg(windows)]
mod events;
#[cfg(windows)]
mod explorer;
#[cfg(windows)]
mod focus;
#[cfg(windows)]
mod foreground;
#[cfg(windows)]
mod fullscreen;
#[cfg(windows)]
mod glass;
#[cfg(windows)]
mod guard;
#[cfg(windows)]
mod image;
#[cfg(windows)]
mod instance;
#[cfg(windows)]
mod log;
#[cfg(windows)]
mod media;
#[cfg(windows)]
mod message;
#[cfg(windows)]
mod monitors;
#[cfg(windows)]
mod paths;
#[cfg(windows)]
mod process;
#[cfg(windows)]
mod session;
#[cfg(windows)]
mod status;
#[cfg(windows)]
mod system_settings;
#[cfg(windows)]
mod taskbar;
#[cfg(windows)]
mod tray;
#[cfg(windows)]
mod window_actions;

#[cfg(windows)]
pub use activation::set_no_activate;
#[cfg(windows)]
pub use app_info::{app_info, AppInfo};
#[cfg(windows)]
pub use appbar::{AppBar, AppBarNotice};
#[cfg(windows)]
pub use autostart::set_autostart;
#[cfg(windows)]
pub use desktop_layer::{hide, make_desktop_tile, place, set_layer, show, show_at, WindowHandle};
#[cfg(windows)]
pub use drag::{cursor_position, follow_cursor, monitor_at, secondary_button_down};
#[cfg(windows)]
pub use events::{EventListener, ShellEvent};
#[cfg(windows)]
pub use focus::{foreground_window, give_foreground, is_own_window, window_process};
#[cfg(windows)]
pub use fullscreen::{fullscreen_monitor, is_desktop};
#[cfg(windows)]
pub use glass::{set_dark_frame, set_glass, Corners};
#[cfg(windows)]
pub use guard::marker::{
    clear_marker, clear_pending_marker, clear_restorable_marker, marker_exists, own_marker,
    pending_marker, restorable_marker, write_marker, RestoreAction,
};
#[cfg(windows)]
pub use guard::{restore, run_guard, spawn_guard, GUARD_ARG};
#[cfg(windows)]
pub use instance::{announce_exit, wait_for_exit, PreviousExit};
#[cfg(windows)]
pub use log::{log_line, LOG_CAP};
#[cfg(windows)]
pub use media::{MediaAction, MediaWatcher, NowPlaying, ART_MAX_PX};
#[cfg(windows)]
pub use message::{ask, show_message};
#[cfg(windows)]
pub use monitors::{init_dpi_awareness, monitors, Monitor};
#[cfg(windows)]
pub use paths::{run_dir, settings_dir};
#[cfg(windows)]
pub use process::ProcessStamp;
#[cfg(windows)]
pub use session::{recycle_bin_is_empty, run_session_action, SessionAction};
#[cfg(windows)]
pub use status::{Network, StatusWatcher, SystemStatus};
#[cfg(windows)]
pub use system_settings::{open_settings_page, SettingsPage};
#[cfg(windows)]
pub use taskbar::{restore_native_taskbar, NativeTaskbar};
#[cfg(windows)]
pub use tray::{TrayClick, TrayEvent, TrayHost, TrayIconId, TrayIconInfo};
#[cfg(windows)]
pub use window_actions::{
    act, activate, app_windows, is_maximized, sibling_windows, AppWindow, WindowAction,
};
