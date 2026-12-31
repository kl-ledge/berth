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
    fn what_the_views_of_the_bar_say_comes_from_their_window_alone() {
        let build = std::fs::read_to_string(root().join("build.rs")).expect("build.rs");
        for (command, file) in [
            ("external_bar_line", "bar-host.json"),
            ("external_bar_bad", "bar-host.json"),
            ("external_bar_data", "bar-host.json"),
            ("external_stop_bar", "bar-host.json"),
            ("external_bar_idle", "bar-host.json"),
            ("external_bar_reload", "panel.json"),
            ("external_bar_action", "panel.json"),
            ("external_bar_read", "settings.json"),
        ] {
            assert!(commands_listed(&build).contains(&command), "{command}");
            let permission = format!("allow-{}", command.replace('_', "-"));
            assert_eq!(granted_by(&permission), [file], "{command}");
        }
    }

    #[test]
    fn a_program_that_gave_up_starts_again_from_the_settings_and_the_bars_menu() {
        let mut granting = granted_by("allow-external-restart");
        granting.sort();
        assert_eq!(granting, ["panel.json", "settings.json"]);
    }

    #[test]
    fn the_window_of_the_bars_views_may_do_nothing_else() {
        let label = crate::external::bar_host::LABEL;
        let mut permissions = Vec::new();
        for (name, granted) in capabilities() {
            // As Tauri reads them: a star stands for anything.
            let names_it = granted["windows"]
                .as_array()
                .expect("windows")
                .iter()
                .any(|w| {
                    let window = w.as_str().expect("a label");
                    window
                        .strip_suffix('*')
                        .map_or(window == label, |start| label.starts_with(start))
                });
            if names_it {
                assert_eq!(name, "bar-host.json");
                let list = granted["permissions"].as_array().expect("permissions");
                permissions.extend(list.iter().map(|p| p.as_str().expect("a name").to_owned()));
            }
        }
        permissions.sort();
        let expected = [
            "allow-external-bar-bad",
            "allow-external-bar-data",
            "allow-external-bar-idle",
            "allow-external-bar-line",
            "allow-external-stop-bar",
            "allow-get-snapshot",
            "core:event:allow-listen",
            "core:event:allow-unlisten",
        ];
        assert_eq!(permissions, expected);
    }

    #[test]
    fn the_settings_do_not_open_the_gallery() {
        let mut granting = granted_by("allow-open-widget-gallery");
        granting.sort();
        assert_eq!(granting, ["panel.json", "tile-menu.json"]);
    }

    /// The capability files that grant `permission`.
    fn granted_by(permission: &str) -> Vec<String> {
        let grants = |granted: &serde_json::Value| {
            let permissions = granted["permissions"].as_array().expect("permissions");
            permissions.iter().any(|p| p.as_str() == Some(permission))
        };
        let all = capabilities().into_iter();
        let granting = all.filter(|(_, granted)| grants(granted));
        granting.map(|(name, _)| name).collect()
    }

    /// The capability files, by their names.
    fn capabilities() -> Vec<(String, serde_json::Value)> {
        let files = std::fs::read_dir(root().join("capabilities")).expect("capabilities");
        let read = |file: std::io::Result<std::fs::DirEntry>| {
            let path = file.expect("a capability").path();
            let text = std::fs::read_to_string(&path).expect("a readable capability");
            let name = path.file_name().expect("a file name").to_string_lossy();
            (
                name.into_owned(),
                serde_json::from_str(&text).expect("json"),
            )
        };
        files.map(read).collect()
    }
}
