//! Writes a command line the way the C runtime reads it back.
//!
//! Source: <https://learn.microsoft.com/cpp/c-language/parsing-c-command-line-arguments>

const SPACE: u16 = b' ' as u16;
const TAB: u16 = b'\t' as u16;
const QUOTE: u16 = b'"' as u16;
const BACKSLASH: u16 = b'\\' as u16;

/// Adds `argument` to `line`, after a space when there is something before it, so that the
/// program reads it whole: quotes, spaces and final backslashes included.
pub fn push(line: &mut Vec<u16>, argument: &[u16]) {
    if !line.is_empty() {
        line.push(SPACE);
    }
    let plain = |unit: &u16| ![SPACE, TAB, QUOTE].contains(unit);
    if !argument.is_empty() && argument.iter().all(plain) {
        line.extend_from_slice(argument);
        return;
    }
    line.push(QUOTE);
    let mut backslashes = 0;
    for &unit in argument {
        if unit == BACKSLASH {
            backslashes += 1;
            continue;
        }
        // Backslashes count only before a quote, where each has to be doubled.
        let written = if unit == QUOTE {
            2 * backslashes + 1
        } else {
            backslashes
        };
        line.extend(std::iter::repeat_n(BACKSLASH, written));
        line.push(unit);
        backslashes = 0;
    }
    line.extend(std::iter::repeat_n(BACKSLASH, 2 * backslashes));
    line.push(QUOTE);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn written(arguments: &[&str]) -> String {
        let mut line = Vec::new();
        for argument in arguments {
            push(&mut line, &argument.encode_utf16().collect::<Vec<_>>());
        }
        String::from_utf16(&line).unwrap()
    }

    #[test]
    fn a_plain_argument_is_written_as_it_is() {
        assert_eq!(written(&["-File", r"C:\a\b.ps1"]), r"-File C:\a\b.ps1");
    }

    #[test]
    fn spaces_quotes_and_final_backslashes_are_kept_in_one_argument() {
        for (argument, line) in [
            ("", r#""""#),
            ("a b", r#""a b""#),
            (r"C:\a b\", r#""C:\a b\\""#),
            (r"C:\a b\c", r#""C:\a b\c""#),
            (r#"dit "oui""#, r#""dit \"oui\"""#),
            (r#"a\"b"#, r#""a\\\"b""#),
        ] {
            assert_eq!(written(&[argument]), line);
        }
    }
}
