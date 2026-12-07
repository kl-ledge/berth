//! The Advanced Query Syntax (AQS) filter that keeps the files whose name contains every
//! word. Pure text: it neither runs the query nor normalizes the words.

/// `System.FileName:~="<word>"` for each non-blank word, joined by `AND`; `None` when no
/// word is left, or when a word holds `"`, which no Windows file name holds.
/// Source: <https://learn.microsoft.com/windows/win32/fileio/naming-a-file#naming-conventions>
///
/// Each word is a quoted string, which AQS takes as plain characters, none of them part of
/// the syntax: `'`, `%`, `_`, `*`, `?` and `\` need no escape there.
/// `~=` (`COP_VALUE_CONTAINS`) matches characters anywhere in the name, unlike the default
/// operator, which matches the start of a word; it never takes `*` or `?` as wildcards
/// (only `~`, `COP_DOSWILDCARDS`, does). The canonical property name keeps the filter
/// independent of the UI language.
/// Source: <https://learn.microsoft.com/windows/win32/search/-search-3x-advancedquerysyntax>
pub(super) fn name_filter(words: &[String]) -> Option<String> {
    if words.iter().any(|word| word.contains('"')) {
        return None;
    }
    let parts: Vec<String> = words
        .iter()
        .map(|word| word.trim())
        .filter(|word| !word.is_empty())
        .map(|word| format!(r#"System.FileName:~="{word}""#))
        .collect();
    (!parts.is_empty()).then(|| parts.join(" AND "))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(list: &[&str]) -> Vec<String> {
        list.iter().map(|w| w.to_string()).collect()
    }

    #[test]
    fn every_word_must_be_in_the_file_name() {
        assert_eq!(
            name_filter(&words(&["rapport", "mars"])).unwrap(),
            r#"System.FileName:~="rapport" AND System.FileName:~="mars""#
        );
    }

    #[test]
    fn a_double_quote_matches_nothing_and_other_characters_are_kept() {
        assert_eq!(name_filter(&words(&["a", r#"b"c"#])), None);
        assert_eq!(
            name_filter(&words(&[r"l'ete", "100%", "a_b*c?", r"x\y"])).unwrap(),
            r#"System.FileName:~="l'ete" AND System.FileName:~="100%" AND System.FileName:~="a_b*c?" AND System.FileName:~="x\y""#
        );
    }

    #[test]
    fn blank_words_are_left_out() {
        assert_eq!(name_filter(&words(&[])), None);
        assert_eq!(name_filter(&words(&["", "  "])), None);
        assert_eq!(
            name_filter(&words(&["", "a"])).unwrap(),
            r#"System.FileName:~="a""#
        );
    }
}
