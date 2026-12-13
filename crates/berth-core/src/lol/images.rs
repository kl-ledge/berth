//! The images the tile asks for, by id: where the client serves them, the file
//! name they are cached under, and parsers for the client's asset manifests.

use std::collections::HashMap;

use serde_json::Value;

/// Item catalog served by the local League client, carrying each item's `iconPath`.
pub const ITEMS_PATH: &str = "/lol-game-data/assets/v1/items.json";

/// Prefix every asset path returned by the client's JSON must start with.
const ASSETS_PREFIX: &str = "/lol-game-data/assets/";

/// Splits `kind:value` and accepts only the value shapes the widget uses.
fn split(id: &str) -> Option<(&str, &str)> {
    let (kind, value) = id.split_once(':')?;
    let ok = match kind {
        "champion" | "item" | "splash" => value.bytes().all(|b| b.is_ascii_digit()),
        "emblem" => value.bytes().all(|b| b.is_ascii_uppercase()),
        _ => false,
    };
    (ok && !value.is_empty() && value.len() <= 16).then_some((kind, value))
}

/// Whether `path` is a client asset path that cannot escape `/lol-game-data/assets/`.
fn safe_asset_path(path: &str) -> bool {
    path.starts_with(ASSETS_PREFIX)
        && !path.contains("..")
        && !path.contains("://")
        && !path.contains('@')
        && !path.contains('\\')
        && !path.chars().any(char::is_whitespace)
}

/// The client path serving the image `id` when it is fixed (`champion:<digits>`),
/// or `None` for emblems (not served) and dynamic ids (`item:<n>`, `splash:<n>`).
pub fn image_path(id: &str) -> Option<String> {
    match split(id)? {
        ("champion", n) => Some(format!("/lol-game-data/assets/v1/champion-icons/{n}.png")),
        _ => None,
    }
}

/// The client JSON path describing champion `id`, whose `skins[0].splashPath`
/// points to the base splash art.
pub fn champion_detail_path(id: u32) -> String {
    format!("/lol-game-data/assets/v1/champions/{id}.json")
}

/// The cache file name of the image `id`, e.g. `champion-103.png`, `item-3089.png`,
/// `splash-103.jpg`, or `None` for an unknown id.
pub fn image_file(id: &str) -> Option<String> {
    let (kind, value) = split(id)?;
    let ext = if kind == "splash" { "jpg" } else { "png" };
    Some(format!("{kind}-{value}.{ext}"))
}

/// Reads the base splash art path (`skins[0].splashPath`, falling back to
/// `uncenteredSplashPath`) from `/lol-game-data/assets/v1/champions/<id>.json`.
pub fn parse_splash_path(body: &str) -> Option<String> {
    let v: Value = serde_json::from_str(body).ok()?;
    let skin = v.get("skins")?.as_array()?.first()?;
    let path = skin
        .get("splashPath")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .or_else(|| {
            skin.get("uncenteredSplashPath")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
        })?;
    safe_asset_path(path).then(|| path.to_string())
}

/// Reads `/lol-game-data/assets/v1/items.json` into safe client `iconPath`s by
/// positive item id.
///
/// # Errors
///
/// When `body` is not a JSON array or contains no valid item entry.
pub fn parse_items(body: &str) -> Result<HashMap<u32, String>, String> {
    let v: Value = serde_json::from_str(body).map_err(|e| format!("not JSON: {e}"))?;
    let list = v.as_array().ok_or("item list is not an array")?;
    let map: HashMap<u32, String> = list
        .iter()
        .filter_map(|item| {
            let id = u32::try_from(item.get("id")?.as_i64()?)
                .ok()
                .filter(|&i| i > 0)?;
            let path = item.get("iconPath")?.as_str()?;
            safe_asset_path(path).then(|| (id, path.to_string()))
        })
        .collect();
    if map.is_empty() {
        return Err("no item in the list".into());
    }
    Ok(map)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_ids() {
        assert_eq!(
            image_path("champion:103").as_deref(),
            Some("/lol-game-data/assets/v1/champion-icons/103.png")
        );
        assert_eq!(
            image_file("champion:103").as_deref(),
            Some("champion-103.png")
        );
        assert_eq!(
            image_file("emblem:PLATINUM").as_deref(),
            Some("emblem-PLATINUM.png")
        );
        assert_eq!(image_file("item:3089").as_deref(), Some("item-3089.png"));
        assert_eq!(image_file("splash:103").as_deref(), Some("splash-103.jpg"));
        assert_eq!(image_path("emblem:PLATINUM"), None);
        assert_eq!(image_path("item:3089"), None);
        assert_eq!(image_path("splash:103"), None);
        assert_eq!(
            champion_detail_path(103),
            "/lol-game-data/assets/v1/champions/103.json"
        );
        for bad in [
            "champion:../../x",
            "champion:",
            "item:abc",
            "splash:../1",
            "emblem:plat/../x",
            "",
        ] {
            assert_eq!(image_path(bad), None, "{bad}");
            assert_eq!(image_file(bad), None, "{bad}");
        }
    }

    #[test]
    fn parse_splash_path_reads_base_skin_and_refuses_escape() {
        let ok = r#"{"id":103,"skins":[{"splashPath":"/lol-game-data/assets/assets/Characters/Ahri/Skins/Base/Images/ahri_splash_centered_0.jpg"}]}"#;
        assert_eq!(
            parse_splash_path(ok).as_deref(),
            Some("/lol-game-data/assets/assets/Characters/Ahri/Skins/Base/Images/ahri_splash_centered_0.jpg")
        );
        let fallback = r#"{"skins":[{"splashPath":"","uncenteredSplashPath":"/lol-game-data/assets/v1/champion-splashes/103/103000.jpg"}]}"#;
        assert_eq!(
            parse_splash_path(fallback).as_deref(),
            Some("/lol-game-data/assets/v1/champion-splashes/103/103000.jpg")
        );
        let bad = r#"{"skins":[{"splashPath":"/lol-game-data/assets/../../secret"}]}"#;
        assert_eq!(parse_splash_path(bad), None);
        let external = r#"{"skins":[{"splashPath":"https://evil.example/a.jpg"}]}"#;
        assert_eq!(parse_splash_path(external), None);
    }

    #[test]
    fn parse_items_keeps_safe_positive_ids() {
        let body = r#"[
            {"id":3089,"iconPath":"/lol-game-data/assets/ASSETS/Items/Icons2D/3089.png"},
            {"id":0,"iconPath":"/lol-game-data/assets/0.png"},
            {"id":1001,"iconPath":"/other/path.png"}
        ]"#;
        let items = parse_items(body).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(
            items.get(&3089).map(String::as_str),
            Some("/lol-game-data/assets/ASSETS/Items/Icons2D/3089.png")
        );
        assert!(parse_items("{}").is_err());
        assert!(parse_items("[]").is_err());
    }
}
