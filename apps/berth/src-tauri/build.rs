use std::path::Path;

/// Lists the « Quoi de neuf » notes that ship (`public/whats-new/<version>.json`, with
/// `<version>.webm` beside it when the video is embedded) into
/// `$OUT_DIR/whats_new.rs`, as `RELEASES`, sorted by file name.
fn list_whats_new() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../public/whats-new");
    println!("cargo:rerun-if-changed=../public/whats-new");
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .map(|entries| {
            entries
                .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
                .filter(|name| name.ends_with(".json"))
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    let entries: String = names
        .iter()
        .map(|name| {
            let version = name.trim_end_matches(".json");
            let video = dir.join(format!("{version}.webm")).is_file();
            format!("    ({version:?}, {video}),\n")
        })
        .collect();
    let out = Path::new(&std::env::var("OUT_DIR").expect("OUT_DIR")).join("whats_new.rs");
    let code = format!(
        "/// The notes that ship: `(version, video embedded)`, sorted by file name.\n\
         pub(crate) const RELEASES: &[(&str, bool)] = &[\n{entries}];\n"
    );
    std::fs::write(out, code).expect("failed to write whats_new.rs");
}

fn main() {
    list_whats_new();
    // Only the commands listed here may be granted to windows, through capabilities.
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(
        tauri_build::AppManifest::new().commands(&[
            "get_snapshot",
            "widget_grab",
            "widget_add",
            "widget_remove",
            "widget_resize",
            "widget_duplicate",
            "tile_drawn",
            "set_locked",
            "set_widget_pct",
            "set_autostart",
            "weather_search",
            "weather_set_place",
            "media_command",
            "media_art",
            "widget_action",
            "bar_widget_action",
            "open_settings",
            "close_settings",
            "open_whats_new",
            "close_whats_new",
            "window_ready",
            "window_painted",
            "quit",
            "check_for_update",
            "install_update",
            "open_menu",
            "show_menu",
            "close_menu",
            "popup_glass",
            "popup_out_done",
            "external_press",
            "external_menu",
            "external_hover",
            "external_stop",
            "external_stop_preview",
            "external_set",
            "external_pick",
            "external_install",
            "external_discard",
            "external_uninstall",
            "external_open_folder",
            "external_allow",
            "external_forbid",
            "external_restart",
            "external_open_log",
            "external_page",
            "external_page_data",
            "external_live",
            "external_secret_set",
            "external_secret_clear",
            "external_sign_in",
            "external_sign_out",
            "external_data",
            "external_action",
            "external_restart_tile",
            "external_bar_line",
            "external_bar_bad",
            "external_bar_data",
            "external_bar_action",
            "external_stop_bar",
            "external_bar_idle",
            "external_bar_reload",
            "external_bar_read",
            "open_widget_gallery",
            "show_gallery",
            "close_gallery",
            "gallery_add",
            "gallery_wallpaper",
            "size_pill_hover",
            "size_pill_pointer",
            "show_size_pill",
            "show_size_grip",
            "size_grip_pointer",
            "widget_resize_grab",
            "open_panel",
            "show_panel",
            "close_panel",
            "walk_panel",
            "set_bar_pct",
            "set_bar_widgets",
            "set_theme",
            "set_accent",
            "set_accent_custom",
            "set_transparency",
            "set_transparency_mode",
            "set_motion",
            "set_dock_pct",
            "set_dock_gap",
            "set_dock_magnify",
            "set_dock_screens",
            "set_dock_apps",
            "set_dock_hide",
            "set_file_manager",
            "set_files_in_dock",
            "file_program_exists",
            "detect_total_commander",
            "detect_hold",
            "open_web_link",
            "set_fullscreen_hides_bar",
            "set_volume",
            "set_audio_output",
            "set_bluetooth",
            "set_dark_mode",
            "set_brightness",
            "read_brightness",
            "open_system_page",
            "tray_pin",
            "tray_click",
            "tray_image",
            "app_icon",
            "app_action",
            "app_windows",
            "app_activate",
            "app_maximized",
            "dock_click",
            "dock_icon",
            "dock_shell",
            "dock_pin",
            "dock_separator",
            "dock_move",
            "dock_windows",
            "dock_activate_window",
            "dock_close",
            "dock_hover",
            "dock_dismiss_preview",
            "preview_content",
            "preview_ready",
            "preview_activate",
            "preview_close_window",
            "preview_peek",
            "bar_status_hover",
            "bar_status_dismiss",
            "status_tip_content",
            "status_tip_ready",
            "session_action",
            "recycle_bin_is_empty",
            "open_search",
            "search_query",
            "search_files",
            "search_open",
            "search_close",
            "search_resize",
            "search_glass",
            "search_icon",
            "set_search_hotkey",
            "set_window_gap",
            "set_aircraft",
            "set_aircraft_key",
            "set_lol_queue",
            "mercedes_sign_in",
            "mercedes_sign_out",
            "set_mercedes_car",
        ]),
    ))
    .expect("failed to run the Tauri build script");
}
