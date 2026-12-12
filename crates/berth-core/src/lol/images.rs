//! The images the tile asks for, by id: where the client serves them and the
//! file name they are cached under.

/// Splits `kind:value` and accepts only the value shapes the widget uses.
fn split(id: &str) -> Option<(&str, &str)> {
    let (kind, value) = id.split_once(':')?;
    let ok = match kind {
        "champion" => value.bytes().all(|b| b.is_ascii_digit()),
        "emblem" => value.bytes().all(|b| b.is_ascii_uppercase()),
        _ => false,
    };
    (ok && !value.is_empty() && value.len() <= 16).then_some((kind, value))
}

/// The client path serving the image `id` (`champion:<digits>`), or `None`.
///
/// The client serves no rank emblem under any path, so every `emblem:<TIER>`
/// gives `None` here, although [`image_file`] still names its file.
pub fn image_path(id: &str) -> Option<String> {
    match split(id)? {
        ("champion", n) => Some(format!("/lol-game-data/assets/v1/champion-icons/{n}.png")),
        _ => None,
    }
}

/// The cache file name of the image `id`, e.g. `champion-103.png`, or `None`.
pub fn image_file(id: &str) -> Option<String> {
    let (kind, value) = split(id)?;
    Some(format!("{kind}-{value}.png"))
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
        assert_eq!(image_path("emblem:PLATINUM"), None);
        for bad in [
            "champion:../../x",
            "champion:",
            "item:1",
            "emblem:plat/../x",
            "",
        ] {
            assert_eq!(image_path(bad), None, "{bad}");
            assert_eq!(image_file(bad), None, "{bad}");
        }
    }
}
