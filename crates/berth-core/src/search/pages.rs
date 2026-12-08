//! French list of the Windows Settings pages the search box can open.
//!
//! It is data only: it never launches `ms-settings:` itself. The addresses
//! come from Microsoft's "Launch the Windows Settings app" list,
//! <https://learn.microsoft.com/windows/apps/develop/launch/launch-settings-app>.
//! Titles follow the French wording of Windows 11.

/// One Windows Settings page that search can open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingsPageEntry {
    /// Title shown to the user, in French.
    pub title: &'static str,
    /// Lowercase synonyms matched when the title is not enough.
    pub keywords: &'static [&'static str],
    /// The `ms-settings:` address that opens the page.
    pub uri: &'static str,
}

mod table;

use std::sync::LazyLock;

use super::normalize;
pub use table::SETTINGS_PAGES;

/// The title and keywords of a settings page, normalized.
pub(super) struct NormalizedPage {
    pub(super) title: String,
    pub(super) keywords: Vec<String>,
}

/// [`SETTINGS_PAGES`] normalized once, in the same order.
pub(super) static NORMALIZED_PAGES: LazyLock<Vec<NormalizedPage>> = LazyLock::new(|| {
    SETTINGS_PAGES
        .iter()
        .map(|p| NormalizedPage {
            title: normalize(p.title),
            keywords: p.keywords.iter().map(|k| normalize(k)).collect(),
        })
        .collect()
});

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_are_well_formed() {
        assert!((50..=70).contains(&SETTINGS_PAGES.len()));
        // The parts are joined in table order: most common first, Veilleuse last.
        assert_eq!(SETTINGS_PAGES[0].title, "Wi-Fi");
        assert_eq!(SETTINGS_PAGES[SETTINGS_PAGES.len() - 1].title, "Veilleuse");
        let mut uris = std::collections::HashSet::new();
        for p in SETTINGS_PAGES {
            assert!(p.uri.starts_with("ms-settings:"), "{}", p.uri);
            assert!(uris.insert(p.uri), "duplicate {}", p.uri);
            assert!(!p.title.is_empty());
            assert!(p.keywords.iter().all(|k| *k == k.to_lowercase()));
        }
    }

    #[test]
    fn common_words_find_their_page() {
        use super::super::matching::{best_match, normalize};
        // The best match wins; the table order only breaks ties.
        let find = |q: &str| {
            SETTINGS_PAGES
                .iter()
                .enumerate()
                .filter_map(|(i, p)| {
                    best_match(&normalize(q), p.title, p.keywords).map(|m| (m, i, p.uri))
                })
                .min()
                .map(|(_, _, uri)| uri)
        };
        assert_eq!(find("wifi"), Some("ms-settings:network-wifi"));
        assert_eq!(find("son"), Some("ms-settings:sound"));
        assert_eq!(find("mise à jour"), Some("ms-settings:windowsupdate"));
        // "Appareils photo" comes first and has the keyword "caméra", but "Caméra" is an Exact title.
        assert_eq!(find("camera"), Some("ms-settings:privacy-webcam"));
        assert_eq!(find("ethernet"), Some("ms-settings:network-ethernet"));
    }
}
