//! The name of an executable, read from its version resource (`FileDescription`, else
//! `ProductName`), else its file name. Reads the file only: no window, no process.

use std::ffi::c_void;
use std::path::Path;

use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Storage::FileSystem::{
    GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW,
};

/// The name of the executable at `path` ([`display_name`]); empty for an empty path.
/// Reads the file's version resource, no window.
pub(crate) fn executable_name(path: &str) -> String {
    display_name(version_names(path), path)
}

/// The names an executable's version resource gives.
#[derive(Debug, Default)]
struct VersionNames {
    /// `FileDescription`.
    description: Option<String>,
    /// `ProductName`.
    product: Option<String>,
}

/// The description, else the product name, else the file name without its extension.
///
/// A name that repeats the file name with its extension says nothing: packaged
/// applications often carry one, such as Paint from the Store, whose `FileDescription` is
/// « mspaint.exe » and whose `ProductName` is « Paint ». A name equal to the stem is kept
/// (« Notepad » for `Notepad.exe`): the product name is often a generic one, such as
/// « Microsoft® Windows® Operating System ».
fn display_name(names: VersionNames, path: &str) -> String {
    let file = Path::new(path);
    let stem = file
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let says_something = |name: &String| {
        !name.is_empty()
            && file
                .file_name()
                .is_none_or(|f| !name.eq_ignore_ascii_case(&f.to_string_lossy()))
    };
    [names.description, names.product]
        .into_iter()
        .flatten()
        .map(|name| name.trim().to_owned())
        .find(says_something)
        .unwrap_or(stem)
}

/// The names of the executable at `path`, from one read of its version resource.
fn version_names(path: &str) -> VersionNames {
    let Some(block) = version_block(path) else {
        return VersionNames::default();
    };
    VersionNames {
        description: version_string(&block, "FileDescription"),
        product: version_string(&block, "ProductName"),
    }
}

/// The executable's version resource; `None` when it has none.
fn version_block(path: &str) -> Option<Vec<u8>> {
    let path = HSTRING::from(path);
    // SAFETY: `path` is a NUL-terminated UTF-16 string that outlives the call.
    let size = unsafe { GetFileVersionInfoSizeW(&path, None) };
    if size == 0 {
        return None;
    }
    let mut block = vec![0u8; size as usize];
    // SAFETY: `block` is writable for `size` bytes, the size just reported.
    unsafe { GetFileVersionInfoW(&path, None, size, block.as_mut_ptr().cast()) }.ok()?;
    Some(block)
}

/// The string `name` of a version `block`, in the first language it declares that has
/// one, else US English.
fn version_string(block: &[u8], name: &str) -> Option<String> {
    let mut languages = translations(block);
    languages.push((0x0409, 0x04B0));
    languages.iter().find_map(|&(language, codepage)| {
        let key = format!("\\StringFileInfo\\{language:04x}{codepage:04x}\\{name}");
        let (ptr, len) = query(block, &key)?;
        // `ptr` lies inside `block` (VerQueryValueW's contract), but `len` comes from the
        // executable and is checked against the block by `string_at`.
        let offset = (ptr as usize).checked_sub(block.as_ptr() as usize)?;
        string_at(block, offset, len as usize)
    })
}

/// The string of `len` UTF-16 units (NUL included) at byte `offset` of `block`, up to its
/// first NUL. `None` when the units overrun the block or no NUL ends the string. Reads
/// bytes, so no alignment is assumed: the block is only byte-aligned.
fn string_at(block: &[u8], offset: usize, len: usize) -> Option<String> {
    let end = offset.checked_add(len.checked_mul(2)?)?;
    let bytes = block.get(offset..end)?;
    let units: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&pair| u16::from_le_bytes(pair))
        .take_while(|&unit| unit != 0)
        .collect();
    (units.len() < len).then(|| String::from_utf16_lossy(&units))
}

/// The (language, code page) pairs the version resource declares.
fn translations(block: &[u8]) -> Vec<(u16, u16)> {
    let Some((ptr, len)) = query(block, "\\VarFileInfo\\Translation") else {
        return Vec::new();
    };
    let Some(offset) = (ptr as usize).checked_sub(block.as_ptr() as usize) else {
        return Vec::new();
    };
    pairs_at(block, offset, len as usize)
}

/// The (language, code page) pairs in the `len` bytes at `offset` of `block`. `len` comes
/// from the executable: pairs that would reach past the block are dropped.
fn pairs_at(block: &[u8], offset: usize, len: usize) -> Vec<(u16, u16)> {
    let len = len.min(block.len().saturating_sub(offset));
    let Some(bytes) = block.get(offset..offset.saturating_add(len)) else {
        return Vec::new();
    };
    bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|p| {
            (
                u16::from_le_bytes([p[0], p[1]]),
                u16::from_le_bytes([p[2], p[3]]),
            )
        })
        .collect()
}

/// Looks `sub_block` up in a version block: where the value starts and its length (units
/// for strings, bytes for the translation table).
fn query(block: &[u8], sub_block: &str) -> Option<(*const c_void, u32)> {
    let key = HSTRING::from(sub_block);
    let mut ptr: *mut c_void = std::ptr::null_mut();
    let mut len = 0u32;
    // SAFETY: `block` came from GetFileVersionInfoW; the out-pointers are valid, and the
    // returned pointer stays inside `block`, which the caller keeps alive.
    let found = unsafe {
        VerQueryValueW(
            block.as_ptr().cast(),
            PCWSTR(key.as_ptr()),
            &mut ptr,
            &mut len,
        )
    };
    (found.as_bool() && !ptr.is_null() && len > 0).then_some((ptr.cast_const(), len))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(description: Option<&str>, product: Option<&str>) -> VersionNames {
        VersionNames {
            description: description.map(Into::into),
            product: product.map(Into::into),
        }
    }

    #[test]
    fn the_description_wins_over_the_file_name() {
        let notepad = r"C:\a\notepad.exe";
        assert_eq!(
            display_name(names(Some(" Notepad "), Some("Windows")), notepad),
            "Notepad"
        );
        assert_eq!(display_name(names(None, None), notepad), "notepad");
        assert_eq!(
            display_name(names(Some("  "), None), r"C:\a\Foo Bar.exe"),
            "Foo Bar"
        );
    }

    #[test]
    fn a_description_equal_to_the_stem_is_a_name() {
        let generic = Some("Microsoft® Windows® Operating System");
        assert_eq!(
            display_name(names(Some("Notepad"), generic), r"C:\a\Notepad.exe"),
            "Notepad"
        );
        assert_eq!(
            display_name(names(Some("mspaint"), Some("Paint")), r"C:\a\mspaint.exe"),
            "mspaint"
        );
    }

    #[test]
    fn a_description_that_repeats_the_file_name_gives_way_to_the_product() {
        // Paint from the Store: FileDescription "mspaint.exe", ProductName "Paint".
        let paint = r"C:\Program Files\WindowsApps\Microsoft.Paint_11.2609.441.0_x64__8wekyb3d8bbwe\PaintApp\mspaint.exe";
        assert_eq!(
            display_name(names(Some("mspaint.exe"), Some("Paint")), paint),
            "Paint"
        );
        assert_eq!(display_name(names(None, Some("Paint")), paint), "Paint");
        // A product that repeats the file name says nothing either.
        assert_eq!(
            display_name(names(Some("mspaint.exe"), Some("mspaint.exe")), paint),
            "mspaint"
        );
    }

    #[test]
    fn a_string_is_read_at_any_offset_up_to_its_nul() {
        // "Hi" then NUL, little-endian, starting at an odd offset.
        let block = [9, 9, b'H', 0, b'i', 0, 0, 0, 7];
        assert_eq!(string_at(&block, 2, 3), Some("Hi".into()));
        assert_eq!(string_at(&block, 2, 4), None);
    }

    #[test]
    fn a_string_that_overruns_or_has_no_nul_is_refused() {
        let block = [b'H', 0, b'i', 0, 0, 0];
        assert_eq!(string_at(&block, 0, 4), None);
        assert_eq!(string_at(&block, 4, 2), None);
        assert_eq!(string_at(&block, 0, usize::MAX), None);
        assert_eq!(string_at(&block, usize::MAX, 1), None);
        assert_eq!(string_at(&[b'H', 0, b'i', 0], 0, 2), None);
    }

    #[test]
    fn translation_pairs_never_reach_past_the_block() {
        let block = [9, 0x09, 0x04, 0xB0, 0x04, 0x0C, 0x00, 0xE4, 0x04, 5];
        assert_eq!(pairs_at(&block, 1, 4), [(0x0409, 0x04B0)]);
        assert_eq!(pairs_at(&block, 1, 8), [(0x0409, 0x04B0), (0x000C, 0x04E4)]);
        // Declared length past the end: only the whole pairs inside the block count.
        assert_eq!(pairs_at(&block, 1, 4000).len(), 2);
        assert_eq!(pairs_at(&block, 9, 4), []);
        assert_eq!(pairs_at(&block, usize::MAX, usize::MAX), []);
    }

    #[test]
    fn a_system_executable_has_a_description() {
        let explorer = std::env::var("SystemRoot").unwrap() + r"\explorer.exe";
        assert!(version_names(&explorer)
            .description
            .is_some_and(|d| !d.is_empty()));
    }
}
