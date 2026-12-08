//! Which commands a bar window may call.
//!
//! Registering a command is not enough. Tauri grants it only when `build.rs` lists it
//! and `capabilities/bar.json` allows it. Missing either, the invoke is refused: the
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
    fn the_bar_may_ask_whether_the_window_is_maximized() {
        // The handler alone does not grant it: both files have to, or the label stays
        // « Agrandir ».
        let build = std::fs::read_to_string(root().join("build.rs")).expect("build.rs");
        let bar = std::fs::read_to_string(root().join("capabilities/bar.json")).expect("bar.json");
        let granted: serde_json::Value = serde_json::from_str(&bar).expect("bar.json is json");
        let permissions = granted["permissions"]
            .as_array()
            .expect("bar.json lists permissions");
        let mut missing = Vec::new();
        if !commands_listed(&build).contains(&"app_maximized") {
            missing.push("build.rs does not list app_maximized");
        }
        if !permissions
            .iter()
            .any(|permission| permission.as_str() == Some("allow-app-maximized"))
        {
            missing.push("bar.json does not grant allow-app-maximized");
        }
        assert!(missing.is_empty(), "{missing:?}");
    }
}
