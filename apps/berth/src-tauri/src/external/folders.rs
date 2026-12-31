//! Moves and deletes the folders of the widgets, with nothing of the app around.
//!
//! A widget's folder is only ever moved whole, by a rename, and deleted once it has left its
//! name: a widget is there or it is not. A link is removed, never followed. The folders in
//! transit start with a dot, which the scan ignores, and carry a token of Berth's own, so
//! that nothing else is ever taken for one.

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use berth_core::external::is_plain_name;
use berth_core::layout::WidgetKind;
use uuid::Uuid;

/// Starts the name of what is unpacked and not installed yet.
const STAGING: &str = ".staging-";
/// Starts the name of a widget being replaced; its id ends it.
const PREVIOUS: &str = ".previous-";
/// Starts the name of a widget uninstalled and not deleted yet.
const REMOVED: &str = ".removed-";

/// Times a rename refused for a file in use is tried, and the pause between two: an
/// antivirus reads new files for a moment, and Berth itself serves them.
const TRIES: u32 = 10;
const PAUSE: Duration = Duration::from_millis(100);

/// Why a widget's folder was not changed. `Display` is the French line shown.
#[derive(Debug)]
pub enum Problem {
    /// A file of the widget is open in another program.
    Busy,
    /// No widget of that name is installed.
    Unknown,
    /// Something that nobody agreed to replace has the widget's name.
    Taken(String),
    /// The settings could not be written, for this reason.
    Unsaved(String),
    /// Windows refused for another reason.
    Failed(io::Error),
}

impl Problem {
    /// What the log adds to the line.
    pub fn detail(&self) -> String {
        match self {
            Problem::Failed(e) => e.to_string(),
            Problem::Unsaved(e) => e.clone(),
            _ => String::new(),
        }
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Problem::Busy => {
                f.write_str("Un fichier de ce widget est utilisé par un autre programme.")
            }
            Problem::Unknown => f.write_str("Ce widget n’est plus installé."),
            Problem::Taken(id) => {
                write!(
                    f,
                    "Un dossier « {id} » est déjà dans le dossier des widgets."
                )
            }
            Problem::Unsaved(_) => f.write_str(
                "Berth n’a pas pu enregistrer ses réglages. Le widget n’a pas été installé.",
            ),
            Problem::Failed(_) => f.write_str("Windows a refusé de modifier le dossier du widget."),
        }
    }
}

impl From<io::Error> for Problem {
    fn from(e: io::Error) -> Problem {
        if is_busy(&e) {
            Problem::Busy
        } else {
            Problem::Failed(e)
        }
    }
}

/// Whether `e` says that a file is in use: `ERROR_ACCESS_DENIED`, which Windows gives for a
/// folder that holds an open file, `ERROR_SHARING_VIOLATION` or `ERROR_LOCK_VIOLATION`.
/// Source: <https://learn.microsoft.com/windows/win32/debug/system-error-codes--0-499->
fn is_busy(e: &io::Error) -> bool {
    e.kind() == io::ErrorKind::PermissionDenied || matches!(e.raw_os_error(), Some(32 | 33))
}

/// A token for a folder in transit, used once.
pub fn new_token() -> String {
    Uuid::new_v4().to_string()
}

/// Where the archive that waits under `token` is unpacked.
pub fn staging(root: &Path, token: &str) -> PathBuf {
    root.join(format!("{STAGING}{token}"))
}

/// Gives `staged` the name of widget `id` under `root`. A folder already there is replaced
/// only if `agreed`, and is back in place when the new one cannot take over. Returns the
/// folders out of use, to [`delete`].
///
/// `ask_again` runs before any folder moves, and has the settings say on the disk that the
/// person is asked again: Berth killed right after never runs the new one without that.
///
/// # Errors
///
/// Why no folder changed; `staged` is left to the caller.
pub fn install(
    root: &Path,
    id: &WidgetKind,
    staged: &Path,
    agreed: bool,
    ask_again: impl FnOnce() -> Result<(), Problem>,
) -> Result<Vec<PathBuf>, Problem> {
    let folder = root.join(id.as_str());
    let replaces = is_there(&folder)?;
    if replaces && !agreed {
        return Err(Problem::Taken(id.as_str().to_owned()));
    }
    ask_again()?;
    if replaces {
        let previous = root.join(format!("{PREVIOUS}{}-{}", new_token(), id.as_str()));
        rename(&folder, &previous)?;
        if let Err(e) = rename(staged, &folder) {
            if let Err(back) = rename(&previous, &folder) {
                // The next start tries again (`recover`).
                crate::log::line(&format!("external widgets: {id:?} not put back: {back}"));
            }
            return Err(e.into());
        }
    } else {
        rename(staged, &folder)?;
    }
    // The widget is installed whatever happens to the old folders.
    Ok(retire(root, id).unwrap_or_else(|e| {
        crate::log::line(&format!("external widgets: old {id:?} not retired: {e}"));
        Vec::new()
    }))
}

/// Removes the widget named `id` under `root`: its folder leaves its name, `scan` looks at
/// what is left, the folder is deleted, and only then does `forget` drop the widget's values.
/// `known` tells whether the last scan found it.
///
/// # Errors
///
/// Why nothing changed; neither `scan` nor `forget` ran.
pub fn remove(
    root: &Path,
    id: &str,
    known: impl FnOnce(&WidgetKind) -> bool,
    scan: impl FnOnce(),
    forget: impl FnOnce(&WidgetKind),
) -> Result<(), Problem> {
    let kind = WidgetKind::parse(id)
        .filter(|kind| is_plain_name(kind.as_str()) && known(kind))
        .ok_or(Problem::Unknown)?;
    let removed = uninstall(root, &kind)?;
    scan();
    for folder in removed {
        delete_or_log(&folder);
    }
    forget(&kind);
    Ok(())
}

/// Takes the folder of widget `id` out of its name, with any older one of it, which the next
/// start would put back otherwise. Returns them, to [`delete`]; none when all were gone.
///
/// # Errors
///
/// Why the widget is still there.
fn uninstall(root: &Path, id: &WidgetKind) -> Result<Vec<PathBuf>, Problem> {
    let mut removed = retire(root, id)?;
    let folder = root.join(id.as_str());
    if is_there(&folder)? {
        removed.push(discard(root, &folder)?);
    }
    Ok(removed)
}

/// Gives the replaced folders of widget `id` a name that [`recover`] does not put back.
fn retire(root: &Path, id: &WidgetKind) -> io::Result<Vec<PathBuf>> {
    let mut retired = Vec::new();
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let name = entry.file_name();
        if name.to_str().and_then(replaced).as_ref() == Some(id) {
            retired.push(discard(root, &entry.path())?);
        }
    }
    Ok(retired)
}

/// Gives `folder` the name of a removed one, which it returns.
fn discard(root: &Path, folder: &Path) -> io::Result<PathBuf> {
    let removed = root.join(format!("{REMOVED}{}", new_token()));
    rename(folder, &removed)?;
    Ok(removed)
}

/// Deletes a folder that no longer has a widget's name. What stays is ignored by the scan and
/// deleted at the next start.
pub fn delete_or_log(folder: &Path) {
    if let Err(e) = delete(folder) {
        crate::log::line(&format!("external widgets: {}: {e}", folder.display()));
    }
}

/// Deletes `path` and what it holds. A link is removed and its target left alone, whether
/// `path` is one or holds one.
///
/// # Errors
///
/// What could not be deleted; the rest may be gone.
pub fn delete(path: &Path) -> io::Result<()> {
    let kind = match fs::symlink_metadata(path) {
        Ok(meta) => meta.file_type(),
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e),
    };
    if kind.is_symlink() {
        // Windows removes a link to a folder, junctions included, as an empty folder.
        fs::remove_dir(path).or_else(|_| fs::remove_file(path))
    } else if kind.is_dir() {
        // Does not follow the links it finds.
        // Source: <https://doc.rust-lang.org/std/fs/fn.remove_dir_all.html>
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    }
}

/// Looks at what a Berth that stopped half-way left under `root`: puts back a widget whose
/// replacement did not take its place, retires the old folder of one that did, and returns
/// what is out of use, to [`delete_or_log`].
pub fn recover(root: &Path) -> Vec<PathBuf> {
    let mut left = Vec::new();
    // Listed whole first: the renames below add names to the folder.
    let entries: Vec<_> = fs::read_dir(root).into_iter().flatten().flatten().collect();
    for entry in entries {
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        if let Some(id) = replaced(&name) {
            let folder = root.join(id.as_str());
            match is_there(&folder) {
                // Renamed first: deleted only in part under this name, it could be put back
                // once the widget is gone. If it cannot be, it is left whole.
                Ok(true) => match discard(root, &entry.path()) {
                    Ok(removed) => left.push(removed),
                    Err(e) => crate::log::line(&format!("external widgets: old {id:?}: {e}")),
                },
                Ok(false) => {
                    if let Err(e) = rename(&entry.path(), &folder) {
                        crate::log::line(&format!("external widgets: {id:?} not put back: {e}"));
                    }
                }
                // Not known to be replaced: it may be the only copy.
                Err(_) => {}
            }
        } else if [STAGING, REMOVED]
            .iter()
            .any(|prefix| name.strip_prefix(prefix).is_some_and(is_token))
        {
            left.push(entry.path());
        }
    }
    left
}

/// The widget that the folder `name` held before its replacement, if it is such a folder.
fn replaced(name: &str) -> Option<WidgetKind> {
    let (token, id) = name.strip_prefix(PREVIOUS)?.split_at_checked(36)?;
    is_token(token)
        .then(|| id.strip_prefix('-').and_then(WidgetKind::parse))
        .flatten()
}

/// Whether `text` is a token as [`new_token`] writes them.
fn is_token(text: &str) -> bool {
    text.len() == 36 && Uuid::parse_str(text).is_ok()
}

/// Whether the widget `id` is not in `root` now: its folder is absent, and the disk that would
/// hold it answers. A `root` that is a link to nowhere, as to a drive unplugged, says nothing.
pub fn is_gone(root: &Path, id: &WidgetKind) -> bool {
    let answers = |path: &Path| fs::metadata(path).is_ok_and(|meta| meta.is_dir());
    matches!(is_there(&root.join(id.as_str())), Ok(false))
        && (answers(root)
            || matches!(is_there(root), Ok(false)) && root.parent().is_some_and(answers))
}

/// Whether what the person allowed `id` still holds once an archive installs it. It does in
/// place of an installed widget, as long as the new one asks nothing more.
pub fn agreement_stays(root: &Path, id: &WidgetKind) -> bool {
    !is_gone(root, id)
}

/// Whether something has the name `path`, a link that leads nowhere included.
fn is_there(path: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}

/// Renames a folder, trying again for a second while a file in it is in use.
fn rename(from: &Path, to: &Path) -> io::Result<()> {
    for _ in 1..TRIES {
        match fs::rename(from, to) {
            Err(e) if is_busy(&e) => thread::sleep(PAUSE),
            result => return result,
        }
    }
    fs::rename(from, to)
}

#[cfg(test)]
mod tests;
