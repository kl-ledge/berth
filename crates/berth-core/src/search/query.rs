//! What is read of a typed query: its length, and the words handed to the files index.
//!
//! It neither ranks nor asks the index; the caller does.

use super::normalize;

/// Longest query read, in characters; the rest is ignored.
pub const MAX_QUERY_CHARS: usize = 200;

/// Files are asked for from this many characters (normalized, spaces left out): a single
/// letter matches most of the profile and takes the index nearly two seconds.
const MIN_FILE_CHARS: usize = 2;

/// `text` cut to [`MAX_QUERY_CHARS`] characters.
pub(super) fn clip(text: &str) -> String {
    text.chars().take(MAX_QUERY_CHARS).collect()
}

/// The words to hand the files index for `text` (cut to [`MAX_QUERY_CHARS`]): lowercase,
/// accents kept, so that Windows Search compares them its own way. `None` when the text is
/// too short to ask the index.
pub fn file_words(text: &str) -> Option<Vec<String>> {
    let text = clip(text);
    let letters = normalize(&text)
        .chars()
        .filter(|c| !c.is_whitespace())
        .count();
    (letters >= MIN_FILE_CHARS).then(|| text.split_whitespace().map(str::to_lowercase).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_is_truncated() {
        assert_eq!(clip(&"é".repeat(500)).chars().count(), 200);
        assert_eq!(clip("notepad"), "notepad");
    }

    #[test]
    fn files_are_searched_from_two_characters() {
        assert_eq!(file_words(""), None);
        assert_eq!(file_words("  é "), None);
        assert!(file_words("ra").is_some());
        assert!(file_words("é e").is_some());
    }

    #[test]
    fn file_words_are_lowercase_with_their_accents() {
        assert_eq!(
            file_words("  Rapport  Été\t2026 "),
            Some(vec![
                "rapport".to_owned(),
                "été".to_owned(),
                "2026".to_owned()
            ])
        );
    }

    #[test]
    fn file_words_read_no_further_than_the_query() {
        let long = format!("{} tail", "a".repeat(MAX_QUERY_CHARS));
        assert_eq!(file_words(&long), Some(vec!["a".repeat(MAX_QUERY_CHARS)]));
    }
}
