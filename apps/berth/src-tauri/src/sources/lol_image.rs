//! The League source's `image` action: champion icons, item icons, and champion
//! splash art from the disk cache, or from the client, which is then cached.
//!
//! It only accepts the ids `berth_core::lol::image_file` knows, so a forged id
//! never names a file or a route of its own.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};

use base64::Engine;
use berth_core::lol::{
    champion_detail_path, image_file, image_path, parse_items, parse_splash_path, Fetch, ITEMS_PATH,
};

use crate::png::png_data_url;

/// The first bytes of every PNG file.
const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
/// The first bytes of every JPEG file.
const JPEG_SIGNATURE: &[u8] = b"\xFF\xD8\xFF";

/// Encodes `bytes` as a `data:` URL when they start with a PNG or JPEG header.
fn image_data_url(bytes: &[u8]) -> Option<String> {
    if bytes.starts_with(PNG_SIGNATURE) {
        return Some(png_data_url(bytes));
    }
    if bytes.starts_with(JPEG_SIGNATURE) {
        let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
        return Some(format!("data:image/jpeg;base64,{encoded}"));
    }
    None
}

/// Where the next temporary file of an image goes: unique per call, so two
/// threads never write the same one.
fn temp_for(file: &Path) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let mut name = file.as_os_str().to_owned();
    name.push(format!(".{n}.tmp"));
    PathBuf::from(name)
}

/// Resolves the client path for `id`, using `items` for `item:<n>` and fetching
/// champion detail JSON for `splash:<n>`.
fn resolve_path(
    fetch_json: Fetch,
    items: &Mutex<Option<HashMap<u32, String>>>,
    id: &str,
) -> Option<String> {
    if let Some(fixed) = image_path(id) {
        return Some(fixed);
    }
    let (kind, value) = id.split_once(':')?;
    match kind {
        "item" => {
            let item_id: u32 = value.parse().ok()?;
            {
                let guard = items.lock().unwrap_or_else(PoisonError::into_inner);
                if let Some(map) = guard.as_ref() {
                    return map.get(&item_id).cloned();
                }
            }
            let body = String::from_utf8(fetch_json(ITEMS_PATH).ok()?).ok()?;
            let map = parse_items(&body).ok()?;
            let path = map.get(&item_id).cloned();
            *items.lock().unwrap_or_else(PoisonError::into_inner) = Some(map);
            path
        }
        "splash" => {
            let champ_id: u32 = value.parse().ok()?;
            let body = String::from_utf8(fetch_json(&champion_detail_path(champ_id)).ok()?).ok()?;
            parse_splash_path(&body)
        }
        _ => None,
    }
}

/// The image `id` as a data URL: from the cache first, else from the client,
/// which is then written to the cache when it gave a PNG or JPEG. `None` for
/// an id the widget does not use, or when neither has a valid image of it.
pub(super) fn image(
    fetch_image: Fetch,
    fetch_json: Fetch,
    items: &Mutex<Option<HashMap<u32, String>>>,
    dir: &Path,
    id: &str,
) -> Option<String> {
    let file = dir.join(image_file(id)?);
    if let Some(url) = std::fs::read(&file).ok().and_then(|b| image_data_url(&b)) {
        return Some(url);
    }
    let path = resolve_path(fetch_json, items, id)?;
    let bytes = fetch_image(&path).ok()?;
    let url = image_data_url(&bytes)?;
    if std::fs::create_dir_all(dir).is_ok() {
        // Through a temp file and a rename: a reader never sees a half-written image.
        let tmp = temp_for(&file);
        if std::fs::write(&tmp, &bytes).is_err() || std::fs::rename(&tmp, &file).is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
    }
    Some(url)
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\nbody";
    const JPEG: &[u8] = b"\xFF\xD8\xFF\xE0body";

    fn no_items() -> Mutex<Option<HashMap<u32, String>>> {
        Mutex::new(None)
    }

    #[test]
    fn image_refuses_a_forged_id() {
        let dir = tempfile::tempdir().unwrap();
        let calls = Cell::new(0);
        let fetch = |_: &str| {
            calls.set(calls.get() + 1);
            Ok(PNG.to_vec())
        };
        assert_eq!(
            image(&fetch, &fetch, &no_items(), dir.path(), "champion:../../x"),
            None
        );
        assert_eq!(calls.get(), 0);
    }

    #[test]
    fn image_is_served_from_the_cache_without_the_client() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("champion-103.png"), PNG).unwrap();
        let down = |_: &str| Err("connection refused".to_string());
        let url = image(&down, &down, &no_items(), dir.path(), "champion:103").unwrap();
        assert!(url.starts_with("data:image/png;base64,"));
    }

    #[test]
    fn image_is_fetched_once_then_cached() {
        let dir = tempfile::tempdir().unwrap();
        let calls = Cell::new(0);
        let fetch = |path: &str| {
            assert_eq!(path, "/lol-game-data/assets/v1/champion-icons/103.png");
            calls.set(calls.get() + 1);
            Ok(PNG.to_vec())
        };
        let items = no_items();
        let first = image(&fetch, &fetch, &items, dir.path(), "champion:103").unwrap();
        let second = image(&fetch, &fetch, &items, dir.path(), "champion:103").unwrap();
        assert_eq!(first, second);
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn item_and_splash_resolve_via_json_and_cache() {
        let dir = tempfile::tempdir().unwrap();
        let items = no_items();
        let json = |path: &str| {
            match path {
            ITEMS_PATH => Ok(
                br#"[{"id":3089,"iconPath":"/lol-game-data/assets/ASSETS/Items/Icons2D/3089.png"}]"#
                    .to_vec(),
            ),
            "/lol-game-data/assets/v1/champions/103.json" => Ok(
                br#"{"skins":[{"splashPath":"/lol-game-data/assets/v1/champion-splashes/103/103000.jpg"}]}"#
                    .to_vec(),
            ),
            other => Err(format!("unexpected {other}")),
        }
        };
        let img = |path: &str| match path {
            "/lol-game-data/assets/ASSETS/Items/Icons2D/3089.png" => Ok(PNG.to_vec()),
            "/lol-game-data/assets/v1/champion-splashes/103/103000.jpg" => Ok(JPEG.to_vec()),
            other => Err(format!("unexpected {other}")),
        };
        let item_url = image(&img, &json, &items, dir.path(), "item:3089").unwrap();
        assert!(item_url.starts_with("data:image/png;base64,"));
        let splash_url = image(&img, &json, &items, dir.path(), "splash:103").unwrap();
        assert!(splash_url.starts_with("data:image/jpeg;base64,"));

        // Both now serve from disk without touching the client.
        let down = |_: &str| Err("client closed".to_string());
        assert_eq!(
            image(&down, &down, &items, dir.path(), "item:3089").as_deref(),
            Some(item_url.as_str())
        );
        assert_eq!(
            image(&down, &down, &items, dir.path(), "splash:103").as_deref(),
            Some(splash_url.as_str())
        );
    }

    #[test]
    fn image_does_not_cache_an_empty_or_html_body() {
        let dir = tempfile::tempdir().unwrap();
        let empty = |_: &str| Ok(Vec::new());
        assert_eq!(
            image(&empty, &empty, &no_items(), dir.path(), "champion:103"),
            None
        );
        let html = |_: &str| Ok(b"<html>".to_vec());
        assert_eq!(
            image(&html, &html, &no_items(), dir.path(), "champion:103"),
            None
        );
        assert!(!dir.path().join("champion-103.png").exists());
    }

    #[test]
    fn image_ignores_a_cached_file_that_is_not_a_valid_image() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("champion-103.png"), b"\x89PN").unwrap();
        let down = |_: &str| Err("connection refused".to_string());
        assert_eq!(
            image(&down, &down, &no_items(), dir.path(), "champion:103"),
            None
        );
        let fetch = |_: &str| Ok(PNG.to_vec());
        assert!(image(&fetch, &fetch, &no_items(), dir.path(), "champion:103").is_some());
        assert_eq!(
            std::fs::read(dir.path().join("champion-103.png")).unwrap(),
            PNG
        );
        let leftovers = std::fs::read_dir(dir.path()).unwrap().count();
        assert_eq!(leftovers, 1, "no temp file stays");
    }

    #[test]
    fn an_emblem_has_no_client_path() {
        let dir = tempfile::tempdir().unwrap();
        let fetch = |_: &str| panic!("no request for an emblem");
        assert_eq!(
            image(&fetch, &fetch, &no_items(), dir.path(), "emblem:GOLD"),
            None
        );
    }
}
