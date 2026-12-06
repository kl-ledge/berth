//! Windows integration for Berth: monitors, reserved space, native bar, desktop layer,
//! system media session, guard process, start with Windows, glass and the run log.
//!
//! All `unsafe` and every Win32 call lives in this crate. It is empty on other
//! platforms and does not depend on Tauri.

#![warn(missing_docs)]

#[cfg(windows)]
mod autostart;
#[cfg(windows)]
mod desktop_layer;
#[cfg(windows)]
mod drag;
#[cfg(windows)]
mod events;
#[cfg(windows)]
mod focus;
#[cfg(windows)]
mod foreground;
#[cfg(windows)]
mod glass;
#[cfg(windows)]
mod guard;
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
pub use autostart::set_autostart;
#[cfg(windows)]
pub use desktop_layer::{make_desktop_tile, place, set_layer, show, WindowHandle};
#[cfg(windows)]
pub use drag::{cursor_position, follow_cursor, monitor_at, secondary_button_down};
#[cfg(windows)]
pub use events::{EventListener, ShellEvent};
#[cfg(windows)]
pub use focus::{foreground_window, give_foreground, is_own_window};
#[cfg(windows)]
pub use glass::{set_dark_frame, set_glass};
#[cfg(windows)]
pub use guard::marker::{
    clear_marker, clear_pending_marker, own_marker, pending_marker, write_marker, RestoreAction,
};
#[cfg(windows)]
pub use guard::{restore, run_guard, spawn_guard, GUARD_ARG};
#[cfg(windows)]
pub use log::{log_line, LOG_CAP};
#[cfg(windows)]
pub use media::{MediaAction, MediaWatcher, NowPlaying, ART_MAX_PX};
#[cfg(windows)]
pub use message::show_message;
#[cfg(windows)]
pub use monitors::{init_dpi_awareness, monitors, Monitor};
#[cfg(windows)]
pub use paths::{run_dir, settings_dir};
#[cfg(windows)]
pub use process::ProcessStamp;
