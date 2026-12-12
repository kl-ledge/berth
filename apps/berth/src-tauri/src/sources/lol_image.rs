//! The League source's `image` action: a champion icon from the disk cache, or
//! from the client, which is then cached.
//!
//! It only accepts the ids `berth_core::lol::image_file` knows, so a forged id
//! never names a file or a route of its own.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use berth_core::lol::{image_file, image_path};

use super::lol_refresh::Fetch;
use crate::png::png_data_url;

/// The first bytes of every PNG file.
const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

/// Where the next temporary file of an image goes: unique per call, so two
/// threads never write the same one.
fn temp_for(file: &Path) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let mut name = file.as_os_str().to_owned();
    name.push(format!(".{n}.tmp"));
    PathBuf::from(name)
}

/// The image `id` as a data URL: from the cache first, else from the client,
/// which is then written to the cache when it gave a PNG. `None` for an id
/// the widget does not use, or when neither has a PNG of it.
pub(super) fn image(fetch: Fetch, dir: &Path, id: &str) -> Option<String> {
    let file = dir.join(image_file(id)?);
    if let Some(bytes) = std::fs::read(&file)
        .ok()
        .filter(|b| b.starts_with(PNG_SIGNATURE))
    {
        return Some(png_data_url(&bytes));
    }
    let bytes = fetch(&image_path(id)?)
        .ok()
        .filter(|b| b.starts_with(PNG_SIGNATURE))?;
    if std::fs::create_dir_all(dir).is_ok() {
        // Through a temp file and a rename: a reader never sees a half-written image.
        let tmp = temp_for(&file);
        if std::fs::write(&tmp, &bytes).is_err() || std::fs::rename(&tmp, &file).is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
    }
    Some(png_data_url(&bytes))
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\nbody";

    #[test]
    fn image_refuses_a_forged_id() {
        let dir = tempfile::tempdir().unwrap();
        let calls = Cell::new(0);
        let fetch = |_: &str| {
            calls.set(calls.get() + 1);
            Ok(PNG.to_vec())
        };
        assert_eq!(image(&fetch, dir.path(), "champion:../../x"), None);
        assert_eq!(calls.get(), 0);
    }

    #[test]
    fn image_is_served_from_the_cache_without_the_client() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("champion-103.png"), PNG).unwrap();
        let down = |_: &str| Err("connection refused".to_string());
        let url = image(&down, dir.path(), "champion:103").unwrap();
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
        let first = image(&fetch, dir.path(), "champion:103").unwrap();
        let second = image(&fetch, dir.path(), "champion:103").unwrap();
        assert_eq!(first, second);
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn image_does_not_cache_an_empty_body() {
        let dir = tempfile::tempdir().unwrap();
        let empty = |_: &str| Ok(Vec::new());
        assert_eq!(image(&empty, dir.path(), "champion:103"), None);
        assert!(!dir.path().join("champion-103.png").exists());
    }

    #[test]
    fn image_refuses_a_body_that_is_not_a_png() {
        let dir = tempfile::tempdir().unwrap();
        let html = |_: &str| Ok(b"<html>".to_vec());
        assert_eq!(image(&html, dir.path(), "champion:103"), None);
        assert!(!dir.path().join("champion-103.png").exists());
    }

    #[test]
    fn image_ignores_a_cached_file_that_is_not_a_png() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("champion-103.png"), b"\x89PN").unwrap();
        let down = |_: &str| Err("connection refused".to_string());
        assert_eq!(image(&down, dir.path(), "champion:103"), None);
        let fetch = |_: &str| Ok(PNG.to_vec());
        assert!(image(&fetch, dir.path(), "champion:103").is_some());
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
        assert_eq!(image(&fetch, dir.path(), "emblem:GOLD"), None);
    }
}
