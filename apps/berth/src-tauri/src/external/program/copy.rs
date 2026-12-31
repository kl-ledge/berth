//! Copies a widget's folder to where its program runs, so that the person's folder can
//! change or be replaced meanwhile, and what runs is what was checked.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use berth_core::external::{parse_manifest, Access, Program};

use super::gate::Gate;
use crate::external::scan;

/// Largest folder copied, in bytes: as large as an archive may be once unpacked.
const MAX_BYTES: u64 = 100 * 1024 * 1024;

/// Why a program does not run from a copy.
#[derive(Debug)]
pub enum Refused {
    /// The copy asks for more than the person agreed to, or for something else.
    NotAgreed,
    /// Over [`MAX_BYTES`].
    TooLarge,
    /// The copy is not a widget that Berth can run: the French line.
    Widget(String),
    /// It was given up meanwhile.
    Withdrawn,
    /// The disk refused.
    Disk(io::Error),
}

impl From<io::Error> for Refused {
    fn from(e: io::Error) -> Self {
        Self::Disk(e)
    }
}

/// Copies the widget `id` from its folder `from` to `to`, which does not exist yet, and
/// returns the program the copy declares.
///
/// The copy itself is read again and compared with `agreed`: the folder may have changed
/// since it was last looked at. It stops between two files once `gate` is withdrawn.
///
/// # Errors
///
/// Why it may not run; nothing is left at `to`.
pub fn make(
    from: &Path,
    to: &Path,
    id: &str,
    agreed: &Access,
    gate: &Gate,
) -> Result<Program, Refused> {
    let copied = copy(from, to, gate).and_then(|()| check(to, id, agreed));
    if copied.is_err() {
        // What stays is deleted at the next start of Berth.
        let _ = fs::remove_dir_all(to);
    }
    copied
}

fn check(copy: &Path, id: &str, agreed: &Access) -> Result<Program, Refused> {
    let manifest = scan::read_with(copy, |bytes| parse_manifest(id, bytes))
        .map_err(|(_, e)| e)?
        .map_err(Refused::Widget)?;
    if !Access::of(&manifest).is_some_and(|wanted| agreed.covers(&wanted)) {
        return Err(Refused::NotAgreed);
    }
    manifest.program.ok_or(Refused::NotAgreed)
}

/// Copies the files and folders of `from`. Links, and names that start with a dot, are left
/// out: a link would bring in, or run, something from elsewhere.
fn copy(from: &Path, to: &Path, gate: &Gate) -> Result<(), Refused> {
    let mut left = MAX_BYTES;
    let mut folders = vec![(from.to_owned(), to.to_owned())];
    while let Some((from, to)) = folders.pop() {
        fs::create_dir_all(&to)?;
        for entry in fs::read_dir(&from)? {
            if gate.is_withdrawn() {
                return Err(Refused::Withdrawn);
            }
            let entry = entry?;
            let name = entry.file_name();
            let kind = entry.file_type()?;
            if name.to_string_lossy().starts_with('.') || kind.is_symlink() {
                continue;
            }
            let target: PathBuf = to.join(&name);
            if kind.is_dir() {
                folders.push((entry.path(), target));
            } else if kind.is_file() {
                let bytes = entry.metadata()?.len();
                left = left.checked_sub(bytes).ok_or(Refused::TooLarge)?;
                fs::copy(entry.path(), target)?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
