//! Unpacks the `.zip` of a widget, which comes from a stranger.
//!
//! Every entry is looked at before anything is written: its type, its name as Windows reads
//! it, and whether two would be one file. Sizes are counted on what is really unpacked, not
//! on what the archive claims. An archive refused leaves nothing on the disk.

use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::Path;

use berth_core::external::{is_plain_name, parse_packed, Manifest};
use zip::read::{Config, OwnedZipFileEntry};
use zip::result::ZipError;
use zip::unstable::read::ZipIterable;
use zip::ZipReadOptions;

use super::{folders, scan};

/// Most bytes an archive may hold once unpacked.
const MAX_BYTES: u64 = 100 * 1024 * 1024;
/// Most entries an archive may have, and most files and folders it may make.
const MAX_ENTRIES: usize = 2_000;
/// Longest path of an entry, in UTF-16 units. Past Windows' usual 260 for a whole path,
/// the person could not even delete the file by hand.
/// Source: <https://learn.microsoft.com/windows/win32/fileio/maximum-file-path-limitation>
const MAX_PATH: usize = 255;

/// Why an archive is refused.
#[derive(Debug)]
pub enum Refused {
    /// Not a `.zip`, a damaged one, or one packed in a way Berth does not read.
    Unreadable(String),
    /// No `widget.json` anywhere.
    NotAWidget,
    /// A `widget.json` neither at the root nor in the only folder.
    Misplaced,
    /// An entry whose path leaves the folder, or that Windows changes or refuses.
    Name(String),
    /// An entry that is a link or a device.
    Link(String),
    /// Two entries that are one file for Windows.
    Twice(String),
    /// Over [`MAX_ENTRIES`].
    TooMany,
    /// Over [`MAX_BYTES`].
    TooLarge,
    /// Unpacked, but not a widget: the line saying why.
    Widget(String),
    /// The disk refused; the archive may be good.
    Disk(io::Error),
}

impl Refused {
    /// The French line shown for the archive called `file`.
    pub fn line(&self, file: &str) -> String {
        let of_file = match self {
            Refused::Unreadable(_) => "n'est pas une archive lisible.",
            Refused::NotAWidget => "ne contient pas de widget.json.",
            Refused::Misplaced => {
                return format!(
                    "widget.json doit être à la racine de « {file} » ou dans son unique dossier."
                )
            }
            Refused::Name(_) => "contient un nom de fichier que Berth refuse.",
            Refused::Link(_) => "contient un lien.",
            Refused::Twice(_) => "contient deux fois le même fichier.",
            Refused::TooMany => "contient plus de 2 000 fichiers et dossiers.",
            Refused::TooLarge => "dépasse 100 Mio une fois décompressé.",
            Refused::Widget(line) => return line.clone(),
            Refused::Disk(_) => "n'a pas pu être copié dans le dossier des widgets.",
        };
        format!("« {file} » {of_file}")
    }

    /// What the log adds to the line: the entry or the error, on one line whatever it holds.
    pub fn detail(&self) -> String {
        match self {
            Refused::Unreadable(what)
            | Refused::Name(what)
            | Refused::Link(what)
            | Refused::Twice(what) => format!("{what:?}"),
            Refused::Disk(e) => e.to_string(),
            _ => String::new(),
        }
    }
}

impl From<ZipError> for Refused {
    fn from(e: ZipError) -> Refused {
        Refused::Unreadable(e.to_string())
    }
}

/// One entry to unpack.
struct Item {
    entry: OwnedZipFileEntry,
    /// The names its path goes through, each a plain one.
    names: Vec<String>,
    folder: bool,
}

/// Unpacks the widget of `archive` into the new folder `into`, whose parent exists, and
/// reads its manifest.
///
/// # Errors
///
/// Why the archive is refused; `into` is then not there.
pub fn unpack(archive: &Path, into: &Path) -> Result<Manifest, Refused> {
    let mut file = File::open(archive).map_err(|e| Refused::Unreadable(e.to_string()))?;
    let items = without_top(list(&mut file)?)?;
    check_tree(&items)?;
    fs::create_dir(into).map_err(Refused::Disk)?;
    let unpacked = write(&mut file, &items, into).and_then(|()| read(into));
    if unpacked.is_err() {
        if let Err(e) = folders::delete(into) {
            crate::log::line(&format!("external widgets: {}: {e}", into.display()));
        }
    }
    unpacked
}

/// The entries of the archive, checked one by one, without those macOS adds.
fn list(file: &mut File) -> Result<Vec<Item>, Refused> {
    let length = file
        .metadata()
        .map_err(|e| Refused::Unreadable(e.to_string()))?
        .len();
    // Read one at a time: neither a false count nor two equal names are hidden, as they
    // would be by `ZipArchive`.
    let mut archive = ZipIterable::try_new(file, Config::default())?;
    let mut items = Vec::new();
    let mut packed = 0_u64;
    for (count, entry) in archive.files()?.enumerate() {
        if count == MAX_ENTRIES {
            return Err(Refused::TooMany);
        }
        let entry = OwnedZipFileEntry::from(entry?);
        let name = entry.name()?.into_owned();
        if is_link(entry.external_attributes()) {
            return Err(Refused::Link(name));
        }
        // Entries that share their bytes would have a small archive read for hours.
        packed = packed.saturating_add(entry.compressed_size());
        if packed > length {
            return Err(Refused::Unreadable("overlapping entries".into()));
        }
        let Some((names, folder)) = split(&name) else {
            return Err(Refused::Name(name));
        };
        let of_macos = names[0] == "__MACOSX" || names.last().is_some_and(|n| n == ".DS_Store");
        if !of_macos {
            items.push(Item {
                entry,
                names,
                folder,
            });
        }
    }
    Ok(items)
}

/// Whether the attributes of an entry are those of something else than a file or a folder:
/// a link, a device. Both systems' attributes are read, whichever the entry says it is from.
fn is_link(attributes: u32) -> bool {
    const UNIX_TYPE: u32 = 0o170_000;
    const UNIX_FILE: u32 = 0o100_000;
    const UNIX_FOLDER: u32 = 0o040_000;
    /// `FILE_ATTRIBUTE_REPARSE_POINT`.
    const WINDOWS_LINK: u32 = 0x400;
    let unix = (attributes >> 16) & UNIX_TYPE;
    !matches!(unix, 0 | UNIX_FILE | UNIX_FOLDER) || attributes & WINDOWS_LINK != 0
}

/// The names that the path of an entry goes through, and whether it is a folder; `None`
/// when one is not plain or the whole is too long. A backslash separates too: PowerShell 5
/// writes them, and Windows would read them so.
fn split(path: &str) -> Option<(Vec<String>, bool)> {
    if path.encode_utf16().count() > MAX_PATH {
        return None;
    }
    let path = path.replace('\\', "/");
    let (path, folder) = match path.strip_suffix('/') {
        Some(path) => (path, true),
        None => (path.as_str(), false),
    };
    let names: Vec<_> = path.split('/').map(str::to_owned).collect();
    names
        .iter()
        .all(|name| is_plain_name(name))
        .then_some((names, folder))
}

/// `name` as Windows compares it: without case.
fn folded(name: &str) -> String {
    name.chars()
        .flat_map(char::to_uppercase)
        .flat_map(char::to_lowercase)
        .collect()
}

/// `items` as the widget's folder will hold them: without the one top folder, if the widget
/// is in one.
fn without_top(mut items: Vec<Item>) -> Result<Vec<Item>, Refused> {
    let manifest_at = |depth: usize| {
        items.iter().any(|item| {
            let is_manifest = item
                .names
                .last()
                .is_some_and(|n| folded(n) == scan::MANIFEST);
            is_manifest && !item.folder && (depth == 0 || item.names.len() == depth)
        })
    };
    if manifest_at(1) {
        return Ok(items);
    }
    if !manifest_at(0) {
        return Err(Refused::NotAWidget);
    }
    let top = folded(&items[0].names[0]);
    let one_top = items
        .iter()
        .all(|item| folded(&item.names[0]) == top && (item.folder || item.names.len() > 1));
    if !manifest_at(2) || !one_top {
        return Err(Refused::Misplaced);
    }
    for item in &mut items {
        item.names.remove(0);
    }
    items.retain(|item| !item.names.is_empty());
    Ok(items)
}

/// Checks that no file takes the place of another or of a folder, and that the files and
/// folders to make, those only named in a path included, are not too many.
fn check_tree(items: &[Item]) -> Result<(), Refused> {
    let mut is_folder = HashMap::new();
    for item in items {
        let mut path = String::new();
        for (i, name) in item.names.iter().enumerate() {
            path = path + "/" + &folded(name);
            let folder = item.folder || i + 1 < item.names.len();
            match is_folder.insert(path.clone(), folder) {
                None if is_folder.len() > MAX_ENTRIES => return Err(Refused::TooMany),
                None => {}
                Some(true) if folder => {}
                Some(_) => return Err(Refused::Twice(item.names.join("/"))),
            }
        }
    }
    Ok(())
}

/// Writes `items` under `into`, up to [`MAX_BYTES`] in all.
fn write(file: &mut File, items: &[Item], into: &Path) -> Result<(), Refused> {
    let mut left = MAX_BYTES;
    for item in items {
        let path = item.names.iter().fold(into.to_owned(), |p, n| p.join(n));
        let folder = if item.folder {
            Some(&*path)
        } else {
            path.parent()
        };
        fs::create_dir_all(folder.unwrap_or(into)).map_err(Refused::Disk)?;
        if item.folder {
            continue;
        }
        let entry = item.entry.as_ref();
        let mut source = entry.with_reader(&mut *file, ZipReadOptions::new())?;
        // Never over a file already there, should Windows see one where `check_tree` did not.
        let mut target = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|e| match e.kind() {
                io::ErrorKind::AlreadyExists => Refused::Twice(item.names.join("/")),
                _ => Refused::Disk(e),
            })?;
        copy(&mut source, &mut target, &mut left)?;
    }
    Ok(())
}

/// Copies `source` whole into `target`, taking its bytes off `left`.
fn copy(source: &mut impl Read, target: &mut File, left: &mut u64) -> Result<(), Refused> {
    let mut buffer = vec![0; 64 * 1024];
    loop {
        let read = match source.read(&mut buffer) {
            Ok(0) => return Ok(()),
            Ok(read) => read,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            // The archive's checksum is checked at the end, which fails here too.
            Err(e) => return Err(Refused::Unreadable(e.to_string())),
        };
        *left = left.checked_sub(read as u64).ok_or(Refused::TooLarge)?;
        target.write_all(&buffer[..read]).map_err(Refused::Disk)?;
    }
}

/// The manifest of the widget unpacked in `folder`.
fn read(folder: &Path) -> Result<Manifest, Refused> {
    scan::read_with(folder, parse_packed)
        .map_err(|(_, e)| Refused::Disk(e))?
        .map_err(Refused::Widget)
}

#[cfg(test)]
mod tests;
