//! Windows integration for Berth: monitors, reserved space (top app bars), native bar,
//! desktop layer, notification area, system media session, guard process, start with Windows,
//! glass, the run log, screen brightness, for the dock the taskbar's windows and
//! target icons, and for the search: the installed applications, the Windows Search files
//! index, launching a result or finding its running window, the clipboard and the global
//! Alt+Space hotkey; both launch through `launch`. For window placement: another
//! application's window geometry, moving it, a low-level keyboard
//! hook, a hook on windows being moved or sized, whether Ctrl is held, the layer that shows the
//! drop zones, and Windows' own window arrangement (Snap). For the dock's slide: Windows'
//! animation setting and DWM's frame pace. For
//! the dock's previews: a live DWM thumbnail of another window, and the same at that
//! window's real size and place. For the About page: its web
//! links, opened in the default browser. For the gallery: the desktop picture of a screen. For the Mercedes widget: its secret in the Credential
//! Manager and today's local weekday. For the external widgets: the mouse as Windows sees it, and
//! ending the process of a stuck view, and Windows' own dialog to choose their archive.
//!
//! All `unsafe` and every Win32 call lives in this crate. It is empty on other
//! platforms and does not depend on Tauri.

#![warn(missing_docs)]

#[cfg(windows)]
mod accent;
#[cfg(windows)]
mod accent_frame;
#[cfg(windows)]
mod activation;
#[cfg(windows)]
mod app_info;
#[cfg(windows)]
mod appbar;
#[cfg(windows)]
mod apps;
#[cfg(windows)]
mod arranging;
#[cfg(windows)]
mod autostart;
#[cfg(windows)]
mod brightness;
#[cfg(windows)]
mod click_through;
#[cfg(windows)]
mod clipboard;
#[cfg(windows)]
mod cloak;
#[cfg(windows)]
mod clock;
#[cfg(windows)]
mod com;
#[cfg(windows)]
pub mod credentials;
#[cfg(windows)]
mod desktop_layer;
#[cfg(windows)]
mod drag;
#[cfg(windows)]
mod elevation_prompt;
#[cfg(windows)]
mod events;
#[cfg(windows)]
mod explorer;
#[cfg(windows)]
mod file_dialog;
#[cfg(windows)]
mod files;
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
mod held;
#[cfg(windows)]
mod hidden_window;
#[cfg(windows)]
mod hold;
#[cfg(windows)]
mod hotkey;
#[cfg(windows)]
mod image;
#[cfg(windows)]
mod instance;
#[cfg(windows)]
mod key_state;
#[cfg(windows)]
mod keyboard_hook;
#[cfg(windows)]
mod launch;
#[cfg(windows)]
mod layered;
#[cfg(windows)]
mod log;
#[cfg(windows)]
mod media;
#[cfg(windows)]
mod message;
#[cfg(windows)]
mod meters;
#[cfg(windows)]
mod monitors;
#[cfg(windows)]
mod motion;
#[cfg(windows)]
mod move_size;
#[cfg(windows)]
mod paths;
#[cfg(windows)]
mod peek;
#[cfg(windows)]
mod plate;
#[cfg(windows)]
mod pointer;
#[cfg(windows)]
mod process;
#[cfg(windows)]
mod program;
#[cfg(windows)]
mod registry;
#[cfg(windows)]
mod remote_app;
#[cfg(windows)]
mod running;
#[cfg(windows)]
mod session;
#[cfg(windows)]
mod shell_icon;
#[cfg(windows)]
mod spawn;
#[cfg(windows)]
mod status;
#[cfg(windows)]
mod system_settings;
mod task_windows;
#[cfg(windows)]
mod taskbar;
#[cfg(windows)]
mod thumbnail;
#[cfg(windows)]
mod total_commander;
#[cfg(windows)]
mod tray;
#[cfg(windows)]
mod wallpaper;
#[cfg(windows)]
mod web_link;
#[cfg(windows)]
mod webview_failure;
#[cfg(windows)]
mod webview_memory;
#[cfg(windows)]
mod webview_process;
#[cfg(windows)]
mod webview_scale;
#[cfg(windows)]
mod window_actions;
#[cfg(windows)]
mod window_place;
#[cfg(windows)]
mod window_property;
#[cfg(windows)]
mod worker;
#[cfg(windows)]
mod zone_layer;

#[cfg(windows)]
pub use accent::{set_accent, Accent};
#[cfg(windows)]
pub use accent_frame::{
    paint_frame, paint_outline, AccentFrame, FrameStyle, TITLE as ACCENT_FRAME_TITLE,
};
#[cfg(windows)]
pub use activation::set_no_activate;
#[cfg(windows)]
pub use app_info::{app_info, AppInfo};
#[cfg(windows)]
pub use appbar::{AppBar, AppBarNotice, Edge};
#[cfg(windows)]
pub use apps::{installed_apps, InstalledApp};
#[cfg(windows)]
pub use arranging::{edge_snapping, set_edge_snapping, window_arranging, EdgeSnapping};
#[cfg(windows)]
pub use autostart::set_autostart;
#[cfg(windows)]
pub use brightness::{BrightnessReading, BrightnessWorker};
#[cfg(windows)]
pub use click_through::set_click_through;
#[cfg(windows)]
pub use clipboard::set_clipboard_text;
#[cfg(windows)]
pub use cloak::set_cloaked;
#[cfg(windows)]
pub use clock::{local_date_time, local_time_of_day, local_weekday};
#[cfg(windows)]
pub use desktop_layer::{hide, make_desktop_tile, place, set_layer, show, show_at, WindowHandle};
#[cfg(windows)]
pub use drag::{
    cursor_position, follow_cursor, is_window, monitor_at, primary_button_down,
    secondary_button_down, track_cursor, TrackEnd,
};
#[cfg(windows)]
pub use elevation_prompt::{consent_path, is_elevation_prompt, open_elevation_prompt};
#[cfg(windows)]
pub use events::{EventListener, MinRectQuery, MinRectSource, ShellEvent};
#[cfg(windows)]
pub use file_dialog::pick_file;
#[cfg(windows)]
pub use files::{find_files, FoundFile};
#[cfg(windows)]
pub use focus::{foreground_window, give_foreground, is_own_window, window_process};
#[cfg(windows)]
pub use fullscreen::{fullscreen_monitor, is_desktop, is_start_menu};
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
pub use held::{in_move_size, under_pointer};
#[cfg(windows)]
pub use hold::hold_exe;
#[cfg(windows)]
pub use hotkey::{Hotkey, HotkeyError};
#[cfg(windows)]
pub use instance::{announce_exit, wait_for_exit, PreviousExit};
#[cfg(windows)]
pub use key_state::ctrl_held;
#[cfg(windows)]
pub use keyboard_hook::{KeyAnswer, KeyEvent, KeyboardHook, Modifiers, NEUTRAL_KEY};
#[cfg(windows)]
pub use launch::{launch, Launch};
#[cfg(windows)]
pub use log::{log_line, LOG_CAP};
#[cfg(windows)]
pub use media::{MediaAction, MediaWatcher, NowPlaying, ART_MAX_PX};
#[cfg(windows)]
pub use message::{ask, show_message};
#[cfg(windows)]
pub use meters::{
    connection_name, cpu_times, disk_space, if_counters, memory, system_drive, GpuMeter,
};
#[cfg(windows)]
pub use monitors::{init_dpi_awareness, monitors, screen_id, window_screen, Monitor, Screen};
#[cfg(windows)]
pub use motion::{animations_enabled, wait_for_frame};
#[cfg(windows)]
pub use move_size::{MoveSizeEvent, MoveSizeHook};
#[cfg(windows)]
pub use paths::{cache_dir, run_dir, settings_dir, widget_secrets, widgets_dir};
#[cfg(windows)]
pub use peek::Peek;
#[cfg(windows)]
pub use plate::{Plate, TITLE as PLATE_TITLE};
#[cfg(windows)]
pub use pointer::{button_down, pointer_over, Button};
#[cfg(windows)]
pub use process::{process_dir, ProcessStamp};
#[cfg(windows)]
pub use program::{find_on_path, is_elevated, powershell, Pipes, Program};
#[cfg(windows)]
pub use running::running_window_for;
#[cfg(windows)]
pub use session::{recycle_bin_is_empty, run_session_action, session_is_ending, SessionAction};
#[cfg(windows)]
pub use shell_icon::{target_icon_png, DOCK_ICON_PX};
#[cfg(windows)]
pub use spawn::spawn;
#[cfg(windows)]
pub use status::{
    accent_palette, AudioOutput, Battery, Control, Network, StatusWatcher, SystemStatus,
};
#[cfg(windows)]
pub use system_settings::{open_settings_page, SettingsPage};
pub use task_windows::{
    shows_in_taskbar, task_windows, task_windows_with, AppIdentity, TaskWindow, WindowTraits,
};
#[cfg(windows)]
pub use taskbar::{restore_native_taskbar, NativeTaskbar};
#[cfg(windows)]
pub use thumbnail::Thumbnail;
#[cfg(windows)]
pub use total_commander::total_commander_exe;
#[cfg(windows)]
pub use tray::{TrayClick, TrayEvent, TrayHost, TrayIconId, TrayIconInfo};
#[cfg(windows)]
pub use wallpaper::wallpaper_png;
#[cfg(windows)]
pub use web_link::{open_web_link, WebLink};
#[cfg(windows)]
pub use webview_failure::{hide_error_page, on_page_gone, Gone};
#[cfg(windows)]
pub use webview_memory::set_low_memory;
#[cfg(windows)]
pub use webview_process::{stop_frame_process, stop_page_process, Stopped};
#[cfg(windows)]
pub use webview_scale::redetect_scale;
#[cfg(windows)]
pub use window_actions::{
    act, activate, app_windows, is_maximized, is_minimized, is_shell_helper, sibling_windows,
    AppWindow, WindowAction,
};
#[cfg(windows)]
pub use window_place::{
    front_frame, move_window, placeable, restore_and_wait, window_geometry, WindowGeometry,
};
#[cfg(windows)]
pub use zone_layer::{ZoneLayer, TITLE as ZONES_TITLE};
