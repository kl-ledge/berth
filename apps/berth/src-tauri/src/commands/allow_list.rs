//! Every command registered in `main.rs` must also be in the `build.rs`
//! allow-list and granted by a capability, or Tauri refuses it at run time.

use std::collections::BTreeSet;
use std::path::Path;

fn registered() -> BTreeSet<String> {
    let main = include_str!("../main.rs");
    let start = main
        .find("generate_handler![")
        .expect("generate_handler! in main.rs");
    let body = &main[start..];
    let body = &body[..body.find(']').expect("end of generate_handler!")];
    body.split(',')
        .filter_map(|path| path.trim().rsplit("::").next())
        .map(str::trim)
        .filter(|name| !name.is_empty() && !name.contains('['))
        .map(String::from)
        .collect()
}

fn allowed() -> BTreeSet<String> {
    let build = include_str!("../../build.rs");
    let start = build
        .find(".commands(&[")
        .expect("commands list in build.rs");
    let list = &build[start..];
    let list = &list[..list.find(']').expect("end of the commands list")];
    list.split('"')
        .skip(1)
        .step_by(2)
        .map(String::from)
        .collect()
}

fn granted() -> String {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("capabilities");
    std::fs::read_dir(dir)
        .expect("capabilities directory")
        .map(|entry| std::fs::read_to_string(entry.expect("entry").path()).expect("capability"))
        .collect()
}

#[test]
fn every_registered_command_is_allowed_and_granted() {
    let registered = registered();
    assert!(
        registered.contains("widget_action"),
        "parser found {registered:?}"
    );
    let allowed = allowed();
    let granted = granted();
    for name in &registered {
        assert!(allowed.contains(name), "{name} is missing from build.rs");
        let permission = format!("\"allow-{}\"", name.replace('_', "-"));
        assert!(
            granted.contains(&permission),
            "{name} has no {permission} in capabilities/"
        );
    }
}

/// The capability files that grant `permission`.
fn granting(permission: &str) -> Vec<String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("capabilities");
    std::fs::read_dir(dir)
        .expect("capabilities directory")
        .map(|entry| entry.expect("entry").path())
        .filter(|path| {
            let file = std::fs::read_to_string(path).expect("capability");
            file.contains(&format!("\"{permission}\""))
        })
        .map(|path| path.file_name().expect("name").to_string_lossy().into())
        .collect()
}

#[test]
fn a_view_s_gestures_go_to_the_tiles_alone_and_its_settings_to_the_menu_and_the_settings() {
    for name in ["press", "menu", "hover", "stop"] {
        assert_eq!(granting(&format!("allow-external-{name}")), ["tile.json"]);
    }
    // `read_dir` gives no order.
    let mut settings = granting("allow-external-set");
    settings.sort();
    assert_eq!(settings, ["settings.json", "tile-menu.json"]);
}
