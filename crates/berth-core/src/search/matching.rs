//! Text normalization and match ranking for the search box.
//!
//! It scores one candidate against one query; it does not sort or merge
//! candidates from different sources.

/// How well a candidate matches a query, best first.
///
/// The declaration order is the ranking: `Exact` sorts before `Keyword`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Match {
    /// The whole title equals the query.
    Exact,
    /// The title starts with the query.
    Prefix,
    /// A word of the title starts with the query.
    WordPrefix,
    /// The query is the start of the title's initials ("vsc" for "Visual Studio Code").
    Acronym,
    /// A keyword starts with the query.
    Keyword,
    /// The query letters appear in the title in order, with gaps.
    ///
    /// Ranked below `Keyword`: a deliberate synonym beats a scattered letter match.
    Subsequence,
}

/// Lowercases `text`, strips accents and collapses runs of whitespace.
///
/// Accents are removed with a hand-written table of Latin letters, which
/// avoids a Unicode normalization dependency.
pub fn normalize(text: &str) -> String {
    let mut folded = String::with_capacity(text.len());
    for c in text.chars().flat_map(char::to_lowercase) {
        match c {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' => folded.push('a'),
            'ç' | 'ć' | 'č' => folded.push('c'),
            'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ė' | 'ę' | 'ě' => folded.push('e'),
            'ì' | 'í' | 'î' | 'ï' | 'ī' => folded.push('i'),
            'ñ' | 'ń' => folded.push('n'),
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' => folded.push('o'),
            'ù' | 'ú' | 'û' | 'ü' | 'ū' | 'ů' => folded.push('u'),
            'ý' | 'ÿ' => folded.push('y'),
            'š' | 'ś' => folded.push('s'),
            'ž' | 'ź' | 'ż' => folded.push('z'),
            'œ' => folded.push_str("oe"),
            'æ' => folded.push_str("ae"),
            'ß' => folded.push_str("ss"),
            other => folded.push(other),
        }
    }
    folded.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Ranks how `title` (and, failing that, `keywords`) match `query`.
///
/// `query` must already be normalized and non-empty; `title` and `keywords`
/// are normalized here. A multi-word query matches when every word matches
/// at least as a word prefix, and the result is the weakest of the words.
pub fn best_match(query: &str, title: &str, keywords: &[&str]) -> Option<Match> {
    let keywords: Vec<String> = keywords.iter().map(|k| normalize(k)).collect();
    match_normalized(query, &normalize(title), &keywords)
}

/// [`best_match`] for a `title` and `keywords` already normalized, as the search keeps
/// them so that each query does not normalize every candidate again.
pub fn match_normalized(query: &str, title: &str, keywords: &[String]) -> Option<Match> {
    let by_title = title_match(query, title);
    if by_title.is_some_and(|m| m < Match::Keyword) {
        return by_title;
    }
    let by_keyword = keywords
        .iter()
        .any(|k| k.starts_with(query))
        .then_some(Match::Keyword);
    by_keyword.or(by_title)
}

fn title_match(query: &str, title: &str) -> Option<Match> {
    if !query.contains(' ') {
        return word_match(query, title);
    }
    match whole_match(query, title) {
        Some(found) => Some(found),
        None => query
            .split(' ')
            .map(|word| word_match(word, title).filter(|m| *m <= Match::WordPrefix))
            .try_fold(Match::Exact, |worst, m| m.map(|m| worst.max(m))),
    }
}

fn whole_match(query: &str, title: &str) -> Option<Match> {
    if title == query {
        Some(Match::Exact)
    } else if title.starts_with(query) {
        Some(Match::Prefix)
    } else {
        None
    }
}

fn word_match(word: &str, title: &str) -> Option<Match> {
    if let Some(found) = whole_match(word, title) {
        return Some(found);
    }
    if title.split(' ').any(|t| t.starts_with(word)) {
        return Some(Match::WordPrefix);
    }
    if word.chars().count() < 2 {
        return None;
    }
    let initials: String = title.split(' ').filter_map(|t| t.chars().next()).collect();
    if initials.starts_with(word) {
        return Some(Match::Acronym);
    }
    let mut letters = title.chars();
    word.chars()
        .all(|w| letters.any(|t| t == w))
        .then_some(Match::Subsequence)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_strips_case_accents_and_spaces() {
        assert_eq!(normalize("  Écran   et Œuvre "), "ecran et oeuvre");
    }

    #[test]
    fn match_order() {
        assert_eq!(
            best_match("chrome", "Google Chrome", &[]),
            Some(Match::WordPrefix)
        );
        assert_eq!(
            best_match("google chrome", "Google Chrome", &[]),
            Some(Match::Exact)
        );
        assert_eq!(best_match("goo", "Google Chrome", &[]), Some(Match::Prefix));
        assert_eq!(
            best_match("vsc", "Visual Studio Code", &[]),
            Some(Match::Acronym)
        );
        assert_eq!(
            best_match("vscd", "Visual Studio Code", &[]),
            Some(Match::Subsequence)
        );
        assert_eq!(
            best_match("wifi", "Réseau et Internet", &["wi-fi", "wifi"]),
            Some(Match::Keyword)
        );
        assert_eq!(best_match("zzz", "Google Chrome", &[]), None);
        assert!(Match::Exact < Match::Keyword);
        assert!(Match::Keyword < Match::Subsequence);
    }

    #[test]
    fn every_word_must_match() {
        assert_eq!(
            best_match("studio code", "Visual Studio Code", &[]),
            Some(Match::WordPrefix)
        );
        assert_eq!(best_match("studio zzz", "Visual Studio Code", &[]), None);
    }

    #[test]
    fn accents_in_query_and_title_are_ignored() {
        assert_eq!(
            best_match("parametres", "Paramètres", &[]),
            Some(Match::Exact)
        );
    }

    #[test]
    fn keyword_beats_subsequence() {
        assert_eq!(
            best_match("wifi", "Windows Firewall", &[]),
            Some(Match::Subsequence)
        );
        assert_eq!(
            best_match("wifi", "Windows Firewall", &["wifi"]),
            Some(Match::Keyword)
        );
    }
}
