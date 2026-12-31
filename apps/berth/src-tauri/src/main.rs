//! Berth application entry point.
//!
//! Windows are created by code, not by configuration, so the process must
//! stay alive while none exists. Started as `berth --guard <pid> <created>`, the same
//! executable is Berth's guard process instead, before Tauri runs: no window,
//! no single-instance check. Started as `berth --restore`, it gives the native taskbar
//! back and exits, also before Tauri runs: it applies the marker of a Berth that no
//! longer runs (with the auto-hide state from before Berth), shows the taskbar with
//! auto-hide off when there is no marker, and does nothing while a Berth still runs
//! ([`lifecycle::restore_request`]). A Berth started while another quits waits for that
//! exit to end before the single-instance check ([`lifecycle::wait_for_previous_exit`]),
//! so that the relaunch is not handed to the quitting one and lost. A debug build runs
//! under its own identifier ([`startup::identifier`]), beside an installed Berth.

#![warn(missing_docs)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod aircraft_http;
mod app;
mod bar;
mod brightness;
mod commands;
mod dock;
mod drag;
mod external;
mod files;
mod foreground;
mod frames;
mod front;
mod gallery;
mod grants;
mod grip;
mod lifecycle;
mod log;
mod lol_http;
mod media;
mod menu;
mod mercedes_http;
mod mercedes_socket;
mod motion;
mod panel;
mod pill;
mod placement;
mod png;
mod popup;
mod preview;
mod publish;
mod search;
mod share;
mod sources;
mod startup;
mod status;
mod status_tip;
mod surface;
mod taskbar;
mod tray;
mod update;
mod weather_http;
mod whats_new;
mod windows;

use tauri::RunEvent;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(parent) = startup::guard_parent(&args) {
        berth_shell::run_guard(parent);
    }
    if startup::restores(&args) {
        lifecycle::restore_on_request();
        return;
    }
    let mut context = tauri::generate_context!();
    let identifier = startup::identifier(&context.config().identifier, cfg!(debug_assertions));
    lifecycle::wait_for_previous_exit(&identifier);
    context.config_mut().identifier = identifier;
    let built = tauri::Builder::default()
        // First, so that a second launch stops before anything else starts.
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            // The callback runs inside a window message of the main thread: posting from
            // another thread keeps the new window out of that message.
            let app = app.clone();
            tauri::async_runtime::spawn(async move { windows::open_settings_later(&app, None) });
        }))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(share::plugin())
        .register_asynchronous_uri_scheme_protocol(
            external::serve::SCHEME,
            |ctx, request, responder| external::answer(ctx.app_handle(), &request, responder),
        )
        .invoke_handler(tauri::generate_handler![
            commands::get_snapshot,
            commands::set_autostart,
            commands::open_settings,
            commands::close_settings,
            commands::quit,
            commands::check_for_update,
            commands::install_update,
            commands::open_whats_new,
            commands::close_whats_new,
            commands::window_ready,
            commands::window_painted,
            commands::widgets::widget_grab,
            commands::widgets::widget_add,
            commands::widgets::widget_remove,
            commands::widgets::widget_resize,
            commands::widgets::widget_duplicate,
            commands::widgets::tile_drawn,
            commands::widgets::set_locked,
            commands::widgets::set_theme,
            commands::widgets::set_accent,
            commands::widgets::set_accent_custom,
            commands::widgets::set_transparency,
            commands::widgets::set_transparency_mode,
            commands::widgets::set_motion,
            commands::widgets::set_widget_pct,
            commands::widgets::weather_search,
            commands::widgets::weather_set_place,
            commands::widgets::media_command,
            commands::widgets::media_art,
            commands::widgets::widget_action,
            commands::widgets::bar_widget_action,
            commands::menu::open_menu,
            commands::menu::show_menu,
            commands::menu::close_menu,
            commands::menu::popup_glass,
            commands::menu::popup_out_done,
            commands::external::external_press,
            commands::external::external_menu,
            commands::external::external_hover,
            commands::external::external_stop,
            commands::external::external_stop_preview,
            commands::external::external_set,
            commands::external::external_pick,
            commands::external::external_install,
            commands::external::external_discard,
            commands::external::external_uninstall,
            commands::external::external_open_folder,
            commands::program::external_allow,
            commands::program::external_forbid,
            commands::program::external_restart,
            commands::program::external_open_log,
            commands::program::external_page,
            commands::program::external_page_data,
            commands::program::external_live,
            commands::program::external_secret_set,
            commands::program::external_secret_clear,
            commands::program::external_sign_in,
            commands::program::external_sign_out,
            commands::program::external_data,
            commands::program::external_action,
            commands::program::external_restart_tile,
            commands::external_bar::external_bar_line,
            commands::external_bar::external_bar_bad,
            commands::external_bar::external_bar_data,
            commands::external_bar::external_bar_action,
            commands::external_bar::external_stop_bar,
            commands::external_bar::external_bar_idle,
            commands::external_bar::external_bar_reload,
            commands::external_bar::external_bar_read,
            commands::gallery::open_widget_gallery,
            commands::gallery::show_gallery,
            commands::gallery::close_gallery,
            commands::gallery::gallery_add,
            commands::gallery::gallery_wallpaper,
            commands::pill::size_pill_hover,
            commands::pill::size_pill_pointer,
            commands::pill::show_size_pill,
            commands::grip::show_size_grip,
            commands::grip::size_grip_pointer,
            commands::grip::widget_resize_grab,
            commands::panel::open_panel,
            commands::panel::show_panel,
            commands::panel::close_panel,
            commands::panel::walk_panel,
            commands::bar::set_bar_pct,
            commands::bar::set_bar_widgets,
            commands::bar::set_fullscreen_hides_bar,
            commands::control::set_volume,
            commands::control::set_audio_output,
            commands::control::set_bluetooth,
            commands::control::set_dark_mode,
            commands::control::set_brightness,
            commands::control::read_brightness,
            commands::control::open_system_page,
            commands::tray::tray_pin,
            commands::tray::tray_click,
            commands::tray::tray_image,
            commands::tray::app_icon,
            commands::tray::app_action,
            commands::tray::app_windows,
            commands::tray::app_maximized,
            commands::tray::app_activate,
            commands::dock::dock_click,
            commands::dock::dock_icon,
            commands::dock::dock_shell,
            commands::dock::dock_pin,
            commands::dock::dock_separator,
            commands::dock::dock_move,
            commands::dock::dock_windows,
            commands::dock::dock_activate_window,
            commands::dock::dock_close,
            commands::preview::dock_hover,
            commands::preview::dock_dismiss_preview,
            commands::preview::preview_content,
            commands::preview::preview_ready,
            commands::preview::preview_activate,
            commands::preview::preview_close_window,
            commands::preview::preview_peek,
            commands::status_tip::bar_status_hover,
            commands::status_tip::bar_status_dismiss,
            commands::status_tip::status_tip_content,
            commands::status_tip::status_tip_ready,
            commands::dock::set_dock_pct,
            commands::dock::set_dock_gap,
            commands::dock::set_dock_magnify,
            commands::dock::set_dock_screens,
            commands::dock::set_dock_apps,
            commands::dock::set_dock_hide,
            commands::files::set_file_manager,
            commands::files::set_files_in_dock,
            commands::files::file_program_exists,
            commands::files::detect_total_commander,
            commands::files::detect_hold,
            commands::links::open_web_link,
            commands::placement::set_window_gap,
            commands::aircraft::set_aircraft,
            commands::aircraft::set_aircraft_key,
            commands::lol::set_lol_queue,
            commands::mercedes::mercedes_sign_in,
            commands::mercedes::mercedes_sign_out,
            commands::mercedes::set_mercedes_car,
            commands::session::session_action,
            commands::session::recycle_bin_is_empty,
            commands::search::open_search,
            commands::search::search_query,
            commands::search::search_files,
            commands::search::search_open,
            commands::search::search_close,
            commands::search::search_resize,
            commands::search::search_glass,
            commands::search::search_icon,
            commands::search::set_search_hotkey,
        ])
        .setup(|app| {
            app::setup(app);
            Ok(())
        })
        .build(context);
    let app = match built {
        Ok(app) => app,
        Err(e) => {
            log::line(&format!("start: {e}"));
            return;
        }
    };
    app.run(|app, event| match event {
        // `code` is None when the last window closed, Some on an explicit exit.
        RunEvent::ExitRequested { api, code, .. } if code.is_none() => api.prevent_exit(),
        RunEvent::ExitRequested { .. } => lifecycle::announce_exit(&app.config().identifier),
        RunEvent::Exit => {
            lifecycle::announce_exit(&app.config().identifier);
            taskbar::stop(app);
            // After Windows has its taskbar back: this may take a moment.
            external::program::quit(app);
        }
        _ => {}
    });
}
