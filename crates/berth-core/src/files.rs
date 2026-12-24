//! The file manager behind the dock's "Fichiers" slot and the search's "show in folder":
//! which program it is and the command line that makes it open a folder or select a path.
//!
//! Pure text: the shell runs the [`Command`]; this module never touches the file system.

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::dock::{AppKey, FilesSlot};

/// File Explorer's executable: its key, icon and window grouping in the dock.
pub const EXPLORER_EXE: &str = r"C:\Windows\explorer.exe";

/// The program File Explorer's command lines run: by name, as Windows may live on
/// another drive than `C:`; the shell finds it in the Windows folder.
const EXPLORER_COMMAND: &str = "explorer.exe";

/// Placeholder a custom file manager's arguments use for the path.
pub const PATH_TOKEN: &str = "{chemin}";

/// The file manager the user picked.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum FileManager {
    /// File Explorer.
    #[default]
    Explorer,
    /// Total Commander.
    #[serde(rename_all = "camelCase")]
    TotalCommander {
        /// Path of its executable.
        exe: String,
    },
    /// Hold.
    #[serde(rename_all = "camelCase")]
    Hold {
        /// Path of its executable.
        exe: String,
    },
    /// Any other program, with its own arguments.
    #[serde(rename_all = "camelCase")]
    Custom {
        /// Name shown to the user; empty to use the executable's name.
        name: String,
        /// Path of its executable.
        exe: String,
        /// Arguments that open a folder, with [`PATH_TOKEN`] for the path.
        open_args: String,
        /// Arguments that select a path; empty to open its folder with `open_args`.
        reveal_args: String,
    },
}

/// What the file manager is asked to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileAction<'a> {
    /// Start the program, with no path.
    Launch,
    /// Open a folder.
    OpenFolder(&'a str),
    /// Show a file or folder selected in its parent folder.
    Reveal(&'a str),
}

/// A program and its argument line, as `ShellExecute` takes them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    /// Path of the executable.
    pub exe: String,
    /// The argument line, if any.
    pub parameters: Option<String>,
}

/// Why no command line can be built for a path.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum CommandError {
    /// A `"` would end the quoted path and let the rest pass as further switches.
    #[error("a path holding a double quote")]
    QuotedPath,
    /// Nothing is left of the path once its trailing backslashes are dropped.
    #[error("an empty path")]
    EmptyPath,
}

impl FileManager {
    /// Path of the executable.
    pub fn exe(&self) -> &str {
        match self {
            FileManager::Explorer => EXPLORER_EXE,
            FileManager::TotalCommander { exe }
            | FileManager::Hold { exe }
            | FileManager::Custom { exe, .. } => exe,
        }
    }

    /// Whether this is File Explorer.
    pub fn is_explorer(&self) -> bool {
        matches!(self, FileManager::Explorer)
    }

    /// Name shown to the user.
    pub fn name(&self) -> String {
        match self {
            FileManager::Explorer => "Explorateur de fichiers".into(),
            FileManager::TotalCommander { .. } => "Total Commander".into(),
            FileManager::Hold { .. } => "Hold".into(),
            FileManager::Custom { name, exe, .. } => {
                let name = name.trim();
                if name.is_empty() {
                    exe_stem(exe)
                } else {
                    name.into()
                }
            }
        }
    }

    /// Dock key of the program, the same as any dock app launched from this executable.
    pub fn key(&self) -> AppKey {
        AppKey::exe(self.exe())
    }

    /// The dock slot that stands for this file manager.
    pub fn slot(&self) -> FilesSlot {
        FilesSlot {
            key: self.key(),
            name: self.name(),
            target: self.exe().to_owned(),
        }
    }

    /// The command line for an action. File Explorer runs as `explorer.exe`, by name.
    ///
    /// # Errors
    /// [`CommandError`] for a path holding `"` or empty once trimmed.
    pub fn command(&self, action: FileAction<'_>) -> Result<Command, CommandError> {
        let exe = match self {
            FileManager::Explorer => EXPLORER_COMMAND,
            _ => self.exe(),
        }
        .to_owned();
        let parameters = match action {
            FileAction::Launch => None,
            FileAction::OpenFolder(path) => {
                let path = clean(path)?;
                Some(match self {
                    // Hold takes a folder alone as a tab of its window, `D:` as `D:\`.
                    FileManager::Explorer | FileManager::Hold { .. } => format!(r#""{path}""#),
                    FileManager::TotalCommander { .. } => total_commander(path),
                    FileManager::Custom { open_args, .. } => template(open_args, path),
                })
            }
            FileAction::Reveal(path) => {
                let path = clean(path)?;
                Some(match self {
                    // Explorer splits its switches at commas, and a file name may hold one:
                    // the quotes keep the whole path one argument.
                    // Source: KB Q130510, "Command-Line Switches for Windows Explorer",
                    // <https://jeffpar.github.io/kbarchive/kb/130/Q130510>
                    FileManager::Explorer => format!(r#"/select,"{path}""#),
                    // /L= puts the path in the left panel; given a file, the cursor lands on it.
                    FileManager::TotalCommander { .. } => total_commander(path),
                    FileManager::Hold { .. } => format!(r#"--select "{path}""#),
                    FileManager::Custom {
                        open_args,
                        reveal_args,
                        ..
                    } if reveal_args.trim().is_empty() => template(open_args, parent_folder(path)?),
                    FileManager::Custom { reveal_args, .. } => template(reveal_args, path),
                })
            }
        };
        Ok(Command { exe, parameters })
    }
}

/// Total Commander's switches: /O reuses its window, /T opens a new tab, /L= is the left panel.
/// Source: Total Commander's help, "Command line parameters".
fn total_commander(path: &str) -> String {
    format!(r#"/O /T /L="{path}""#)
}

/// Checks a path and drops its trailing backslashes.
fn clean(path: &str) -> Result<&str, CommandError> {
    // `"` is not allowed in a Windows file name, so no real path is refused.
    // Source: <https://learn.microsoft.com/windows/win32/fileio/naming-a-file#naming-conventions>
    if path.contains('"') {
        return Err(CommandError::QuotedPath);
    }
    // Under the usual command-line rules, a `\` right before the closing quote
    // escapes it, and the rest of the line would join the path.
    // Source: <https://learn.microsoft.com/windows/win32/api/shellapi/nf-shellapi-commandlinetoargvw#remarks>
    let path = path.trim_end_matches('\\');
    if path.is_empty() {
        Err(CommandError::EmptyPath)
    } else {
        Ok(path)
    }
}

/// The folder holding a path: the text before its last `\`. A path with no `\` is its own
/// folder. The core is OS-agnostic, so no `std::path`.
fn parent_folder(path: &str) -> Result<&str, CommandError> {
    match path.rfind('\\') {
        Some(i) => clean(&path[..i]),
        None => Ok(path),
    }
}

/// Fills a custom template: every [`PATH_TOKEN`] becomes the path as is (the template
/// holds its own quotes); a template without one gets the quoted path appended.
fn template(args: &str, path: &str) -> String {
    if args.contains(PATH_TOKEN) {
        args.replace(PATH_TOKEN, path)
    } else if args.trim().is_empty() {
        format!(r#""{path}""#)
    } else {
        format!(r#"{} "{path}""#, args.trim_end())
    }
}

/// The executable's file name without its `.exe`, whatever its case.
fn exe_stem(exe: &str) -> String {
    let file = exe.rsplit('\\').next().unwrap_or(exe);
    let stem_len = file.len().saturating_sub(4);
    match file.get(stem_len..) {
        Some(ext) if ext.eq_ignore_ascii_case(".exe") => file[..stem_len].into(),
        _ => file.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn custom(open_args: &str, reveal_args: &str) -> FileManager {
        FileManager::Custom {
            name: "Opus".into(),
            exe: r"C:\x\dopus.exe".into(),
            open_args: open_args.into(),
            reveal_args: reveal_args.into(),
        }
    }

    fn params(m: &FileManager, action: FileAction<'_>) -> String {
        m.command(action).unwrap().parameters.unwrap()
    }

    #[test]
    fn explorer_commands() {
        let m = FileManager::Explorer;
        assert_eq!(
            m.command(FileAction::Launch).unwrap(),
            Command {
                exe: "explorer.exe".into(),
                parameters: None
            }
        );
        assert_eq!(
            m.command(FileAction::OpenFolder(r"C:\a b")).unwrap(),
            Command {
                exe: "explorer.exe".into(),
                parameters: Some(r#""C:\a b""#.into())
            }
        );
        assert_eq!(
            m.command(FileAction::Reveal(r"C:\a b\f,1.txt")).unwrap(),
            Command {
                exe: "explorer.exe".into(),
                parameters: Some(r#"/select,"C:\a b\f,1.txt""#.into())
            }
        );
    }

    #[test]
    fn explorer_runs_by_name_but_keeps_its_path_for_the_dock() {
        // Windows may live on another drive: the command names the program, while the
        // slot's key, icon target and window grouping keep the full path.
        let m = FileManager::Explorer;
        assert_eq!(m.exe(), EXPLORER_EXE);
        assert_eq!(m.slot().target, EXPLORER_EXE);
        assert_eq!(m.key().0, AppKey::exe(EXPLORER_EXE).0);
    }

    #[test]
    fn total_commander_commands() {
        let m = FileManager::TotalCommander {
            exe: r"C:\tc\TOTALCMD64.EXE".into(),
        };
        assert_eq!(
            m.command(FileAction::Launch).unwrap(),
            Command {
                exe: r"C:\tc\TOTALCMD64.EXE".into(),
                parameters: None
            }
        );
        assert_eq!(
            params(&m, FileAction::OpenFolder(r"C:\d")),
            r#"/O /T /L="C:\d""#
        );
        assert_eq!(
            params(&m, FileAction::Reveal(r"C:\d\f.txt")),
            r#"/O /T /L="C:\d\f.txt""#
        );
    }

    #[test]
    fn hold_commands() {
        let m = FileManager::Hold {
            exe: r"C:\h\hold.exe".into(),
        };
        assert_eq!(m.name(), "Hold");
        assert_eq!(
            m.command(FileAction::Launch).unwrap(),
            Command {
                exe: r"C:\h\hold.exe".into(),
                parameters: None
            }
        );
        assert_eq!(params(&m, FileAction::OpenFolder(r"C:\a b")), r#""C:\a b""#);
        assert_eq!(
            params(&m, FileAction::Reveal(r"C:\a b\f,1.txt")),
            r#"--select "C:\a b\f,1.txt""#
        );
        // Hold reads a drive alone as its root.
        assert_eq!(params(&m, FileAction::OpenFolder(r"D:\")), r#""D:""#);
    }

    #[test]
    fn custom_replaces_every_token() {
        let m = custom(r#""{chemin}" /x "{chemin}""#, "");
        assert_eq!(
            params(&m, FileAction::OpenFolder(r"C:\d")),
            r#""C:\d" /x "C:\d""#
        );
        let m = custom("", r#"/sel "{chemin}" "{chemin}""#);
        assert_eq!(
            params(&m, FileAction::Reveal(r"C:\d\f.txt")),
            r#"/sel "C:\d\f.txt" "C:\d\f.txt""#
        );
    }

    #[test]
    fn custom_empty_reveal_opens_the_files_folder() {
        let m = custom(r#"/n "{chemin}""#, "");
        assert_eq!(
            params(&m, FileAction::Reveal(r"C:\d\f.txt")),
            r#"/n "C:\d""#
        );
        // A path with no backslash is its own folder.
        assert_eq!(params(&m, FileAction::Reveal("rel")), r#"/n "rel""#);
    }

    #[test]
    fn custom_template_without_token_appends_the_path() {
        assert_eq!(
            params(&custom("/n", ""), FileAction::OpenFolder(r"C:\d")),
            r#"/n "C:\d""#
        );
        assert_eq!(
            params(&custom("", ""), FileAction::OpenFolder(r"C:\d")),
            r#""C:\d""#
        );
    }

    #[test]
    fn trailing_backslash_is_trimmed() {
        let m = FileManager::Explorer;
        assert_eq!(
            params(&m, FileAction::OpenFolder(r"D:\Photos\")),
            r#""D:\Photos""#
        );
        assert_eq!(params(&m, FileAction::Reveal(r"C:\")), r#"/select,"C:""#);
    }

    #[test]
    fn quoted_or_empty_paths_are_refused() {
        let managers = [
            FileManager::Explorer,
            FileManager::TotalCommander {
                exe: "tc.exe".into(),
            },
            custom("/n", ""),
        ];
        for m in &managers {
            for make in [FileAction::OpenFolder, FileAction::Reveal] {
                assert_eq!(
                    m.command(make(r#"C:\a"b"#)).unwrap_err(),
                    CommandError::QuotedPath
                );
                assert_eq!(m.command(make(r"\\")).unwrap_err(), CommandError::EmptyPath);
                assert_eq!(m.command(make("")).unwrap_err(), CommandError::EmptyPath);
            }
        }
    }

    #[test]
    fn names() {
        assert_eq!(FileManager::Explorer.name(), "Explorateur de fichiers");
        assert_eq!(
            FileManager::TotalCommander { exe: "x".into() }.name(),
            "Total Commander"
        );
        let nameless = FileManager::Custom {
            name: "  ".into(),
            exe: r"C:\x\dopus.exe".into(),
            open_args: String::new(),
            reveal_args: String::new(),
        };
        assert_eq!(nameless.name(), "dopus");
        assert_eq!(custom("", "").name(), "Opus");
    }

    #[test]
    fn key_is_the_programs_exe_key() {
        assert_eq!(FileManager::Explorer.key().0, AppKey::exe(EXPLORER_EXE).0);
        assert_eq!(
            FileManager::Explorer.key().0,
            r"exe:c:\windows\explorer.exe"
        );
    }

    #[test]
    fn json_shapes() {
        let cases = [
            (FileManager::Explorer, r#"{"kind":"explorer"}"#),
            (
                FileManager::TotalCommander {
                    exe: r"C:\tc.exe".into(),
                },
                r#"{"kind":"totalCommander","exe":"C:\\tc.exe"}"#,
            ),
            (
                FileManager::Custom {
                    name: "Opus".into(),
                    exe: r"C:\o.exe".into(),
                    open_args: "{chemin}".into(),
                    reveal_args: String::new(),
                },
                r#"{"kind":"custom","name":"Opus","exe":"C:\\o.exe","openArgs":"{chemin}","revealArgs":""}"#,
            ),
        ];
        for (manager, json) in cases {
            assert_eq!(serde_json::to_string(&manager).unwrap(), json);
            assert_eq!(serde_json::from_str::<FileManager>(json).unwrap(), manager);
        }
    }
}
