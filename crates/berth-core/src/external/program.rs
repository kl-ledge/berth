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

impl Launcher {
    /// The line that says that the launcher itself is missing, when the exit code `code`
    /// means it: 9009 is what the shell gives for a command it does not find, and what the
    /// Microsoft Store's stand-in for Python gives.
    pub fn missing(self, code: u32) -> Option<&'static str> {
        (self == Self::Python && code == 9009).then_some("Python n’est pas installé sur ce PC.")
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
        if !plain || path.chars().count() > MAX_PATH || path.contains(is_unseen) {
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

/// Whether `c` has no shape or turns the text around it: `photo\u{202E}gpj.exe` shows as
/// `photoexe.jpg`.
fn is_unseen(c: char) -> bool {
    matches!(c, '\u{AD}' | '\u{61C}' | '\u{200B}'..='\u{200F}' | '\u{2028}'..='\u{202E}'
        | '\u{2060}'..='\u{206F}' | '\u{FEFF}')
}
