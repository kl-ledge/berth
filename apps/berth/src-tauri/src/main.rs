//! Berth application entry point.
//!
//! Windows are created by code, not by configuration, so the process must
//! stay alive while none exists. Started as `berth --guard <pid> <created>`, the same
//! executable is Berth's guard process instead, before Tauri runs: no window,
//! no single-instance check. A debug build runs under its own identifier
//! ([`startup::identifier`]), beside an installed Berth.

#![warn(missing_docs)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod commands;
mod drag;
mod front;
mod lifecycle;
mod log;
mod media;
mod menu;
mod publish;
mod startup;
mod surface;
mod weather_http;
mod windows;

use tauri::RunEvent;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(parent) = startup::guard_parent(&args) {
        berth_shell::run_guard(parent);
    }
    let mut context = tauri::generate_context!();
    let identifier = startup::identifier(&context.config().identifier, cfg!(debug_assertions));
    context.config_mut().identifier = identifier;
    let built = tauri::Builder::default()
        // First, so that a second launch stops before anything else starts.
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            // The callback runs inside a window message of the main thread: posting from
            // another thread keeps the new window out of that message.
            let app = app.clone();
            tauri::async_runtime::spawn(async move { windows::open_settings_later(&app, None) });
        }))
        .invoke_handler(tauri::generate_handler![
            commands::get_snapshot,
            commands::widget_grab,
            commands::widget_add,
            commands::widget_remove,
            commands::widget_resize,
            commands::set_locked,
            commands::set_surface,
            commands::set_widget_pct,
            commands::set_autostart,
            commands::weather_search,
            commands::weather_set_place,
            commands::media_command,
            commands::media_art,
            commands::open_settings,
            commands::close_settings,
            commands::quit,
            commands::open_menu,
            commands::show_menu,
            commands::close_menu,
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
    app.run(|_app, event| match event {
        // `code` is None when the last window closed, Some on an explicit exit.
        RunEvent::ExitRequested { api, code, .. } if code.is_none() => api.prevent_exit(),
        RunEvent::Exit => lifecycle::clean_exit(),
        _ => {}
    });
}
