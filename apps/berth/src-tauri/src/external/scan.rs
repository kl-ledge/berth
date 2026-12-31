//! Reads the widgets folder: which widgets are there, and whether their files changed.
//!
//! A folder that cannot be used is reported with the French line saying why. Names that
//! start with a dot are ignored at every level: Berth unpacks there, and editors and git
//! write there without changing the widget.

use std::collections::{BTreeMap, VecDeque};
use std::fs::{self, DirEntry, File};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{self, Read};
use std::path::Path;

use berth_core::core::Found;
use berth_core::external::{parse_manifest, Manifest, ManifestError, MANIFEST_MAX_BYTES};
use berth_core::layout::WidgetKind;

/// The file that makes a folder a widget.
pub const MANIFEST: &str = "widget.json";
/// The view's module.
const VIEW: &str = "view.js";

/// Files and folders watched per widget, as many as an archive may hold. The nearest to the top come
/// first, so a large folder dropped beside `view.js` does not hide it.
const MAX_WATCHED: usize = 2_000;

/// What one look at the widgets folder gave.
pub struct Scan {
    /// The widgets, good or in error.
    pub found: Vec<Found>,
    /// The read errors, by folder: the file may be good, and has to be tried again.
    pub unread: BTreeMap<String, String>,
}

/// Reads the widgets under `root`; none when it does not exist.
pub fn scan(root: &Path) -> Scan {
    let mut unread = BTreeMap::new();
    let found = widgets(root)
        .map(|(folder, entry)| {
            let path = entry.path();
            // Before the files are read: a change in between shows at the next look.
            let revision = revision(&path);
            let parse = |bytes: &[u8]| parse_manifest(&folder, bytes);
            let manifest = read_with(&path, parse).unwrap_or_else(|(file, e)| {
                unread.insert(folder.clone(), format!("{file}: {e}"));
                Err(format!("{file} n’est pas lisible."))
            });
            Found {
                folder,
                manifest,
                revision,
            }
        })
        .collect();
    Scan { found, unread }
}

/// The revision of each widget under `root`, by folder, without reading any file.
pub fn revisions(root: &Path) -> BTreeMap<String, u32> {
    widgets(root)
        .map(|(folder, entry)| (folder, revision(&entry.path())))
        .collect()
}

/// The folders under `root` that hold a `widget.json`, with their names.
fn widgets(root: &Path) -> impl Iterator<Item = (String, DirEntry)> {
    entries(root).filter(|(_, entry)| entry.path().join(MANIFEST).is_file())
}

/// What `folder` holds under a name that is Unicode and does not start with a dot.
fn entries(folder: &Path) -> impl Iterator<Item = (String, DirEntry)> {
    fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| Some((entry.file_name().into_string().ok()?, entry)))
        .filter(|(name, _)| !name.starts_with('.'))
}

/// The manifest of the widget at `path`, as `parse` reads it, or the French line saying why
/// it cannot be used.
///
/// # Errors
///
/// The file that could not be read, and why; it may be good.
pub(super) fn read_with(
    path: &Path,
    parse: impl FnOnce(&[u8]) -> Result<Manifest, ManifestError>,
) -> Result<Result<Manifest, String>, (&'static str, io::Error)> {
    let bytes = read_manifest(path).map_err(|e| (MANIFEST, e))?;
    let manifest = match parse(&bytes) {
        Ok(manifest) => manifest,
        Err(e) => return Ok(Err(e.to_string())),
    };
    if !has_file(path, VIEW).map_err(|e| (VIEW, e))? {
        return Ok(Err(format!("{VIEW} est absent.")));
    }
    if let Some(program) = &manifest.program {
        if !has_file(path, &program.path).map_err(|e| ("Le programme", e))? {
            let name = program.path.rsplit('/').next().unwrap_or_default();
            return Ok(Err(format!("{name} est absent.")));
        }
    }
    Ok(Ok(manifest))
}

/// The manifest of the widget `id` under `root`, if its folder is there and good.
pub fn manifest_of(root: &Path, id: &WidgetKind) -> Option<Manifest> {
    let parse = |bytes: &[u8]| parse_manifest(id.as_str(), bytes);
    read_with(&root.join(id.as_str()), parse).ok()?.ok()
}

fn has_file(folder: &Path, name: &str) -> io::Result<bool> {
    match fs::metadata(folder.join(name)) {
        Ok(meta) => Ok(meta.is_file()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}

/// The bytes of `widget.json`, cut just past the size that `parse_manifest` refuses.
fn read_manifest(folder: &Path) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(folder.join(MANIFEST))?
        .take(MANIFEST_MAX_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// A number that changes with the names, sizes and dates of the files under `folder`.
/// Links are not followed.
fn revision(folder: &Path) -> u32 {
    let mut files = Vec::new();
    let mut seen = 0;
    let mut folders = VecDeque::from([(String::new(), folder.to_owned())]);
    while let Some((prefix, folder)) = folders.pop_front() {
        for (name, entry) in entries(&folder) {
            if seen == MAX_WATCHED {
                break;
            }
            seen += 1;
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            let name = format!("{prefix}/{name}");
            if meta.is_dir() {
                folders.push_back((name, entry.path()));
            } else {
                files.push((name, meta.len(), meta.modified().ok()));
            }
        }
    }
    files.sort();
    let mut hasher = DefaultHasher::new();
    files.hash(&mut hasher);
    // Half of the hash is enough to tell two states apart, and a view can hold it.
    hasher.finish() as u32
}

#[cfg(test)]
mod tests;
