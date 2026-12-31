//! Which commands the bar's panel window and the settings window may call.
//!
//! Registering a command is not enough. Tauri grants it only when `build.rs` lists it
//! and a capability of the calling window (`capabilities/panel.json` for the bar's
//! menus) allows it. Missing either, the invoke is refused: the
//! menu kept saying « Agrandir » on a maximized window (bench 2 rereview).

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    fn root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    }

    /// The string literals of the `commands(&[` list in `build.rs`.
    fn commands_listed(build_rs: &str) -> Vec<&str> {
        let start = build_rs
            .find(".commands(&[")
            .expect("build.rs lists commands");
        let rest = &build_rs[start..];
        let end = rest.find("])").expect("the command list ends");
        rest[..end].split('"').skip(1).step_by(2).collect()
    }

    #[test]
    fn the_panel_may_ask_whether_the_window_is_maximized() {
        // The handler alone does not grant it: both files have to, or the label stays
        // « Agrandir ».
        let build = std::fs::read_to_string(root().join("build.rs")).expect("build.rs");
        let panel =
            std::fs::read_to_string(root().join("capabilities/panel.json")).expect("panel.json");
        let granted: serde_json::Value = serde_json::from_str(&panel).expect("panel.json is json");
        let permissions = granted["permissions"]
            .as_array()
            .expect("panel.json lists permissions");
        let mut missing = Vec::new();
        if !commands_listed(&build).contains(&"app_maximized") {
            missing.push("build.rs does not list app_maximized");
        }
        if !permissions
            .iter()
            .any(|permission| permission.as_str() == Some("allow-app-maximized"))
        {
            missing.push("panel.json does not grant allow-app-maximized");
        }
        assert!(missing.is_empty(), "{missing:?}");
    }

    #[test]
    fn only_the_settings_may_add_a_tile_stop_a_preview_and_handle_a_widgets_secrets() {
        let build = std::fs::read_to_string(root().join("build.rs")).expect("build.rs");
        for command in [
            "widget_add",
            "external_stop_preview",
            "external_live",
            "external_secret_set",
            "external_secret_clear",
            "external_sign_in",
            "external_sign_out",
        ] {
            assert!(commands_listed(&build).contains(&command), "{command}");
            let permission = format!("allow-{}", command.replace('_', "-"));
            assert_eq!(granted_by(&permission), ["settings.json"], "{command}");
        }
    }

    #[test]
    fn the_settings_do_not_open_the_gallery() {
        let mut granting = granted_by("allow-open-widget-gallery");
        granting.sort();
        assert_eq!(granting, ["panel.json", "tile-menu.json"]);
    }

    /// The capability files that grant `permission`.
    fn granted_by(permission: &str) -> Vec<String> {
        let files = std::fs::read_dir(root().join("capabilities")).expect("capabilities");
        let mut granting = Vec::new();
        for file in files {
            let path = file.expect("a capability").path();
            let text = std::fs::read_to_string(&path).expect("a readable capability");
            let granted: serde_json::Value = serde_json::from_str(&text).expect("json");
            let permissions = granted["permissions"].as_array().expect("permissions");
            if permissions.iter().any(|p| p.as_str() == Some(permission)) {
                let name = path.file_name().expect("a file name");
                granting.push(name.to_string_lossy().into_owned());
            }
        }
        granting
    }
}
