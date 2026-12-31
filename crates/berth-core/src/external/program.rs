//! The program a manifest names, and what starts it.

use super::path::is_plain_name;

/// Longest path, in characters: the question asked before it runs shows it whole.
const MAX_PATH: usize = 120;

/// What starts a program, by its extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Launcher {
    /// Windows itself: `.exe`.
    Direct,
    /// Windows PowerShell: `.ps1`.
    PowerShell,
    /// Node.js: `.js` and `.mjs`.
    Node,
    /// Python: `.py`.
    Python,
}

/// Said when the launcher itself is not there.
const NO_NODE: &str = "Node.js n’est pas installé sur ce PC.";
const NO_PYTHON: &str = "Python n’est pas installé sur ce PC.";

/// Has Windows PowerShell read and write UTF-8, without a mark, instead of the console's code page.
const POWERSHELL_UTF8: &str = "$utf8=New-Object Text.UTF8Encoding $false; \
    [Console]::InputEncoding=$utf8; [Console]::OutputEncoding=$utf8; $OutputEncoding=$utf8;";

impl Launcher {
    /// The files that can start the script, the best first, to look for in `PATH`. None for a
    /// program that Windows starts, and for PowerShell, which is in the system folder.
    pub fn files(self) -> &'static [&'static str] {
        match self {
            Self::Direct | Self::PowerShell => &[],
            Self::Node => &["node.exe"],
            Self::Python => &["py.exe", "python.exe"],
        }
    }

    /// The line that says that none of [`Launcher::files`] is there.
    pub fn absent(self) -> &'static str {
        match self {
            Self::Python => NO_PYTHON,
            _ => NO_NODE,
        }
    }

    /// The arguments that have the launcher run `script`, a whole path.
    pub fn arguments(self, script: &str) -> Vec<String> {
        let own: &[&str] = match self {
            Self::Direct => return Vec::new(),
            Self::PowerShell => {
                let options = "-NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -Command";
                let script = powershell_text(script);
                let command = format!("{POWERSHELL_UTF8} & {script}; exit $LASTEXITCODE");
                let options = options.split(' ').map(str::to_owned);
                return options.chain([command]).collect();
            }
            Self::Node => &[],
            // Unbuffered: a script that forgets to flush would seem silent.
            Self::Python => &["-X", "utf8", "-u"],
        };
        own.iter().chain([&script]).map(|&a| a.to_owned()).collect()
    }

    /// The line that says that Python itself is missing, when the exit code `code` of `exe`, one
    /// of [`Launcher::files`], means it: `py.exe` gives 103 and 112 when it finds no Python to
    /// start, and the Microsoft Store's stand-in for `python.exe` gives 9009. A script may end
    /// with the same codes: one that `spoke`, by a line that was understood, had its Python.
    /// Source: <https://github.com/python/cpython/blob/3.13/PC/launcher2.c>
    pub fn missing(self, exe: &str, code: u32, spoke: bool) -> Option<&'static str> {
        let codes: &[u32] = if exe.eq_ignore_ascii_case("py.exe") {
            &[103, 112]
        } else {
            &[9009]
        };
        (self == Self::Python && !spoke && codes.contains(&code)).then_some(NO_PYTHON)
    }
}

/// A widget's program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    /// Its path in the widget's folder, with `/` between the names.
    pub path: String,
    /// What starts it.
    pub launcher: Launcher,
}

impl Program {
    /// The program at `path`; `None` when it is not a plain path in the folder, has no known
    /// launcher, could be read for another name, or is one the copy leaves out (a name that
    /// starts with a dot).
    pub fn parse(path: &str) -> Option<Self> {
        let plain = path
            .split('/')
            .all(|name| is_plain_name(name) && !name.starts_with('.'));
        if !plain || path.chars().count() > MAX_PATH || !is_seen(path) {
            return None;
        }
        let (_, extension) = path.rsplit_once('.')?;
        let launcher = match extension.to_ascii_lowercase().as_str() {
            "exe" => Launcher::Direct,
            "ps1" => Launcher::PowerShell,
            "js" | "mjs" => Launcher::Node,
            "py" => Launcher::Python,
            _ => return None,
        };
        Some(Self {
            path: path.to_owned(),
            launcher,
        })
    }
}

/// `text` as PowerShell writes it, quoted. It takes the curly quotes for quotes too.
/// Source: <https://learn.microsoft.com/powershell/module/microsoft.powershell.core/about/about_quoting_rules>
fn powershell_text(text: &str) -> String {
    let mut quoted = String::from("'");
    for c in text.chars() {
        quoted.push(c);
        if matches!(c, '\'' | '‘' | '’' | '‚' | '‛') {
            quoted.push(c);
        }
    }
    quoted.push('\'');
    quoted
}

/// Whether every character of `path` is seen as it is, so that the question asked before it
/// runs cannot hide its extension: `photo\u{202E}gpj.exe` would show as `photoexe.jpg`, and
/// `photo.jpg` followed by blanks would push `.exe` out of sight.
fn is_seen(path: &str) -> bool {
    /// The marks people put in the names of files, and the separator.
    const MARKS: &str = "/.-_ ,;'’()[]{}&+=@#!%$~";
    /// Letters for Unicode that have no shape: the Hangul fillers and two Khmer vowels.
    const BLANK: &[char] = &[
        '\u{115F}', '\u{1160}', '\u{3164}', '\u{FFA0}', '\u{17B4}', '\u{17B5}',
    ];
    !path.contains("  ")
        && path
            .chars()
            .all(|c| MARKS.contains(c) || (c.is_alphanumeric() && !BLANK.contains(&c)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_script_is_given_to_its_launcher() {
        assert_eq!(Launcher::Direct.arguments("a.exe"), [""; 0]);
        assert_eq!(Launcher::Node.arguments(r"C:\a b\a.js"), [r"C:\a b\a.js"]);
        let python = Launcher::Python.arguments("a.py");
        assert_eq!(python, ["-X", "utf8", "-u", "a.py"]);
    }

    #[test]
    fn powershell_speaks_utf_8_and_reads_no_profile() {
        let arguments = Launcher::PowerShell.arguments(r"C:\Joe's\l’été ‘a‚b‛\a.ps1");
        let (command, options) = arguments.split_last().unwrap();
        assert_eq!(
            options,
            [
                "-NoLogo",
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-Command"
            ]
        );
        for encoding in ["InputEncoding", "OutputEncoding"] {
            assert!(command.contains(&format!("[Console]::{encoding}=$utf8;")));
        }
        // PowerShell ends a text at any of these quotes, unless it is doubled.
        let call = r"& 'C:\Joe''s\l’’été ‘‘a‚‚b‛‛\a.ps1'; exit $LASTEXITCODE";
        assert!(command.ends_with(call), "{command}");
    }

    #[test]
    fn a_launcher_that_is_looked_for_says_when_it_is_missing() {
        assert_eq!(Launcher::Node.files(), ["node.exe"]);
        assert_eq!(Launcher::Python.files(), ["py.exe", "python.exe"]);
        assert_eq!(
            Launcher::Node.absent(),
            "Node.js n’est pas installé sur ce PC."
        );
    }
}
