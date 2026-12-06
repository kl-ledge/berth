fn main() {
    // Only the commands listed here may be granted to windows, through capabilities.
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(
        tauri_build::AppManifest::new().commands(&[
            "get_snapshot",
            "widget_grab",
            "widget_add",
            "widget_remove",
            "widget_resize",
            "set_locked",
            "set_surface",
            "set_widget_pct",
            "set_autostart",
            "weather_search",
            "weather_set_place",
            "media_command",
            "media_art",
            "open_settings",
            "close_settings",
            "quit",
            "open_menu",
            "show_menu",
            "close_menu",
        ]),
    ))
    .expect("failed to run the Tauri build script");
}
