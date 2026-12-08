//! The query to the Windows Search index, through WinRT's `Windows.Storage.Search`: the
//! user's profile, searched deep, from the index only, newest first.
//!
//! Blocks until the index answers; the timeout belongs to the caller (`find_files`). It
//! builds no filter of its own and does not touch files outside the index's answer.

use std::io;

use windows::core::HSTRING;
use windows::Storage::Search::{FolderDepth, IndexerOption, QueryOptions, SortEntry};
use windows::Storage::StorageFolder;
use windows::Win32::UI::Shell::{FOLDERID_Profile, SHGetKnownFolderPath, KF_FLAG_DEFAULT};

use super::{folder_of, FoundFile};
use crate::com::{take_pwstr, Apartment};

/// At most `limit` files of the user's profile that match the AQS `filter`, most recently
/// modified first.
///
/// # Errors
/// When the profile, the folder or the index cannot be read.
pub(super) fn query(filter: &str, limit: u32) -> io::Result<Vec<FoundFile>> {
    // WinRT storage objects are agile: the MTA serves them without a message loop.
    let _com = Apartment::mta();
    let profile = HSTRING::from(profile_dir()?);
    let folder = StorageFolder::GetFolderFromPathAsync(&profile)?.join()?;
    let options = QueryOptions::new()?;
    options.SetFolderDepth(FolderDepth::Deep)?;
    // OnlyUseIndexer answers from the index alone and never walks the disk, so a folder
    // left out of the index gives nothing rather than a slow scan.
    // Source: <https://learn.microsoft.com/uwp/api/windows.storage.search.indexeroption>
    options.SetIndexerOption(IndexerOption::OnlyUseIndexer)?;
    options.SetApplicationSearchFilter(&HSTRING::from(filter))?;
    let order = options.SortOrder()?;
    order.Clear()?;
    order.Append(&SortEntry {
        PropertyName: HSTRING::from("System.DateModified"),
        AscendingOrder: false,
    })?;
    let result = folder.CreateFileQueryWithOptions(&options)?;
    let files = result.GetFilesAsync(0, limit)?.join()?;
    let mut found = Vec::new();
    for file in files {
        let path = file.Path()?.to_string();
        found.push(FoundFile {
            folder: folder_of(&path),
            name: file.Name()?.to_string(),
            path,
        });
    }
    Ok(found)
}

/// The user's profile folder (`C:\Users\<name>`).
fn profile_dir() -> io::Result<String> {
    // SAFETY: a known folder id that outlives the call; no token (the current user).
    let path = unsafe { SHGetKnownFolderPath(&FOLDERID_Profile, KF_FLAG_DEFAULT, None) }?;
    // SAFETY: a NUL-terminated string the shell allocated with CoTaskMemAlloc, ours and not
    // used again.
    // Source: <https://learn.microsoft.com/windows/win32/api/shlobj_core/nf-shlobj_core-shgetknownfolderpath>
    let text = unsafe { take_pwstr(path) };
    text.map_err(io::Error::other)
}
