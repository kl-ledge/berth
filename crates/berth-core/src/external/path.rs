//! Names of a widget's files, as its view asks for them and as Windows reads them.
//!
//! Refuses by name everything Windows would resolve to something else than a plain
//! file under the folder. The caller still compares the real paths, for links.

/// Characters Windows does not accept in a name: the separators, the colon of drives and
/// alternate streams, and the wildcards.
/// Source: <https://learn.microsoft.com/windows/win32/fileio/naming-a-file>
const RESERVED: &[char] = &['/', '\\', ':', '*', '?', '"', '<', '>', '|'];

/// Names Windows gives to devices, alone or before an extension (`nul.txt`).
const DEVICES: &[&str] = &["con", "prn", "aux", "nul", "conin$", "conout$", "clock$"];

/// Whether `name` is one plain file or folder name: no separator, drive, alternate stream,
/// wildcard, control character or device, and no final dot or space, which Windows drops.
pub fn is_plain_name(name: &str) -> bool {
    !name.is_empty()
        && !name.ends_with(['.', ' '])
        && !name.contains(|c: char| c.is_control() || RESERVED.contains(&c))
        && !is_device(name)
}

/// The names that the path of an address, such as `/img/a%20b.png`, goes through. `None`
/// when it is not absolute, is badly encoded, or holds a name that is not plain.
///
/// It is split before it is decoded, so an encoded separator is refused, not followed.
pub fn plain_names(path: &str) -> Option<Vec<String>> {
    path.strip_prefix('/')?
        .split('/')
        .map(|part| decode(part).filter(|name| is_plain_name(name)))
        .collect()
}

fn is_device(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or_default();
    let stem = stem.trim_end().to_lowercase();
    let numbered = ["com", "lpt"].iter().any(|port| {
        stem.strip_prefix(port).is_some_and(|rest| {
            let mut rest = rest.chars();
            let digit = |c: char| c.is_ascii_digit() || matches!(c, '¹' | '²' | '³');
            rest.next().is_some_and(digit) && rest.next().is_none()
        })
    });
    numbered || DEVICES.contains(&stem.as_str())
}

/// Undoes percent-encoding, once.
fn decode(part: &str) -> Option<String> {
    let mut bytes = part.bytes();
    let mut decoded = Vec::with_capacity(part.len());
    while let Some(byte) = bytes.next() {
        decoded.push(if byte == b'%' {
            hex(bytes.next()?)? * 16 + hex(bytes.next()?)?
        } else {
            byte
        });
    }
    String::from_utf8(decoded).ok()
}

fn hex(digit: u8) -> Option<u8> {
    let value = char::from(digit).to_digit(16)?;
    u8::try_from(value).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_is_split_then_decoded() {
        assert_eq!(plain_names("/view.js"), Some(vec!["view.js".into()]));
        assert_eq!(
            plain_names("/img/%C3%A9t%C3%A9%20b.png"),
            Some(vec!["img".into(), "été b.png".into()])
        );
        // Decoded once: this names a file, it is not a separator.
        assert_eq!(plain_names("/a%252fb"), Some(vec!["a%2fb".into()]));
    }

    #[test]
    fn a_path_that_could_leave_the_folder_is_refused() {
        for path in [
            "",
            "/",
            "view.js",
            "//view.js",
            "/img/",
            "/./view.js",
            "/../view.js",
            "/%2e%2e/view.js",
            "/..%2fview.js",
            "/..%5Cview.js",
            "/img\\a.png",
            "/C:/Windows/win.ini",
            "/C%3A/Windows",
            "/%5C%5Cserver%5Cshare",
        ] {
            assert_eq!(plain_names(path), None, "{path}");
        }
    }

    #[test]
    fn a_badly_encoded_path_is_refused() {
        for path in ["/a%", "/a%2", "/a%zz", "/a%+1", "/%ff", "/a%00.js"] {
            assert_eq!(plain_names(path), None, "{path}");
        }
    }

    #[test]
    fn a_name_windows_reads_otherwise_is_not_plain() {
        for name in [
            "view.js:x",
            "view.js::$DATA",
            "view.js.",
            "view.js ",
            "...",
            "a*",
            "a?",
            "a\"",
            "a<",
            "a>",
            "a|b",
            "a\nb",
            "con",
            "NUL",
            "nul.txt",
            "nul .txt",
            "Aux.tar.gz",
            "prn",
            "COM1",
            "lpt9.js",
            "com¹",
            "conin$",
            "CONOUT$",
        ] {
            assert!(!is_plain_name(name), "{name:?}");
        }
    }

    #[test]
    fn ordinary_names_are_plain() {
        for name in [
            "view.js",
            ".env",
            "a b",
            "console.js",
            "com10",
            "com",
            "null",
            "icône.svg",
        ] {
            assert!(is_plain_name(name), "{name:?}");
        }
    }
}
