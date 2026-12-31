//! Whether a text that a widget gives is seen as it is.

/// Whether `text` shows something, and hides nothing: no character without a shape, none that
/// turns the direction of what follows.
pub fn is_shown(text: &str) -> bool {
    !text.chars().any(is_hidden) && !text.chars().all(|c| c.is_whitespace() || is_joint(c))
}

/// `text` on one line, without its hidden characters.
pub fn cleaned(text: &str) -> String {
    let seen = |c: char| match c {
        '\n' | '\r' | '\t' => Some(' '),
        c => (!is_hidden(c)).then_some(c),
    };
    text.chars().filter_map(seen).collect()
}

/// Whether `c` has no shape of its own, or turns the direction of the text. The joints of
/// emoji are not among them: see [`is_joint`].
pub fn is_hidden(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            // Shown only where a line breaks, or never.
            '\u{ad}' | '\u{34f}'
            // Marks and turns of direction.
            | '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'
            // Letters for Unicode that are blank: the Hangul fillers, two Khmer vowels, and the
            // empty Braille pattern.
            | '\u{115f}' | '\u{1160}' | '\u{3164}' | '\u{ffa0}' | '\u{17b4}' | '\u{17b5}' | '\u{2800}'
            // Mongolian selectors.
            | '\u{180b}'..='\u{180f}'
            // Without width, and the breaks of lines.
            | '\u{200b}' | '\u{200c}' | '\u{2028}' | '\u{2029}' | '\u{2060}'..='\u{2065}'
            | '\u{206a}'..='\u{206f}' | '\u{feff}' | '\u{fff0}'..='\u{fffb}'
            // Selectors of shapes, but for the last one, and tags.
            | '\u{fe00}'..='\u{fe0e}' | '\u{e0000}'..='\u{e0fff}'
            // Of shorthand and of music.
            | '\u{1bca0}'..='\u{1bca3}' | '\u{1d173}'..='\u{1d17a}'
        )
}

/// What emoji are made with: the joiner, and the selector that gives them their colours.
fn is_joint(c: char) -> bool {
    matches!(c, '\u{200d}' | '\u{fe0f}')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_people_write_is_shown() {
        for text in [
            "J-3",
            "10:30 · 12 °C",
            "1\u{202f}500\u{a0}€",
            "« Où ? »",
            "日本語",
            "שלום",
            "\u{2764}\u{fe0f}",
            "👩\u{200d}💻",
        ] {
            assert!(is_shown(text), "{text:?}");
        }
    }

    #[test]
    fn a_blank_text_is_not() {
        for text in ["", " ", "\u{a0}\u{202f}", "\u{fe0f}", " \u{200d} "] {
            assert!(!is_shown(text), "{text:?}");
        }
    }

    #[test]
    fn a_hidden_character_or_a_turn_of_direction_is_refused() {
        for c in [
            '\0',
            '\n',
            '\t',
            '\u{7f}',
            '\u{85}',
            '\u{ad}',
            '\u{34f}',
            '\u{61c}',
            '\u{115f}',
            '\u{17b4}',
            '\u{180e}',
            '\u{200b}',
            '\u{200c}',
            '\u{200e}',
            '\u{200f}',
            '\u{2028}',
            '\u{202a}',
            '\u{202e}',
            '\u{2060}',
            '\u{2066}',
            '\u{2069}',
            '\u{2800}',
            '\u{3164}',
            '\u{feff}',
            '\u{ffa0}',
            '\u{e0041}',
        ] {
            assert!(!is_shown(&format!("a{c}b")), "{c:?}");
        }
    }
}
