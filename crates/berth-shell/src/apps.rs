//! Installed applications, as the Start menu lists them: the entries of the Applications
//! folder (`shell:AppsFolder`), each with its name, its identifier and a 48 px icon.
//!
//! The folder holds both desktop programs and packaged (Store) applications, which no
//! listing of the Start menu's shortcut folders would find. This module neither launches
//! an application (see `launch.rs`) nor ranks, filters or caches the list.

use std::collections::HashSet;
use std::io;
use std::thread;

use windows::Win32::Foundation::SIZE;
use windows::Win32::UI::Shell::{
    BHID_EnumItems, FOLDERID_AppsFolder, IEnumShellItems, IShellItem, IShellItemImageFactory,
    SHGetKnownFolderItem, KF_FLAG_DEFAULT, SIGDN, SIGDN_NORMALDISPLAY, SIGDN_PARENTRELATIVEPARSING,
    SIIGBF_ICONONLY,
};

use crate::com::{take_pwstr, Apartment};
use crate::image::bitmap_png;
use crate::log::log_line;

/// Side of the icons read, in pixels: the view shows them at 22 px, so 48 stays sharp at
/// 200 % scale.
const ICON_PX: i32 = 48;

/// An entry of the Applications folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledApp {
    /// Parsing name of the entry within the folder: an application user model id (AUMID)
    /// for a packaged or registered application, otherwise a path (often relative to a
    /// known folder, as `{GUID}\notepad.exe`). `launch(&Launch::App(id))` opens it.
    pub id: String,
    /// Name as the Start menu shows it.
    pub name: String,
    /// The 48 × 48 icon as PNG; `None` when the shell gives no readable icon, or when the
    /// id was among those whose icon the caller already holds.
    pub png: Option<Vec<u8>>,
}

/// Lists the Applications folder (`FOLDERID_AppsFolder`) as the Start menu shows it, with a
/// 48 px icon each, except for the ids in `skip_icons`: the caller holds their icon already,
/// and reading and encoding one again is most of the listing's time. Blocks for up to a few
/// seconds; call it off the main thread.
///
/// The work runs on a thread of its own, a COM single-threaded apartment: the caller's
/// apartment does not matter.
///
/// # Errors
/// When the thread cannot start, or COM or the folder cannot be opened. An entry whose name
/// cannot be read is left out; an unreadable icon only gives `png: None`; an error partway
/// through the listing ends it with the entries read so far, and is logged.
pub fn installed_apps(skip_icons: HashSet<String>) -> io::Result<Vec<InstalledApp>> {
    thread::Builder::new()
        .name("berth-apps".into())
        .spawn(move || read_apps(&skip_icons))?
        .join()
        .map_err(|_| io::Error::other("the applications thread panicked"))?
}

fn read_apps(skip_icons: &HashSet<String>) -> io::Result<Vec<InstalledApp>> {
    let _com = Apartment::sta();
    // SAFETY: a known folder id that outlives the call; no token (the current user).
    let folder: IShellItem =
        unsafe { SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None) }?;
    // BHID_EnumItems enumerates a folder item's children as IShellItem.
    // Source: <https://learn.microsoft.com/windows/win32/api/shobjidl_core/nf-shobjidl_core-ishellitem-bindtohandler>
    // SAFETY: no bind context; the handler id outlives the call.
    let items: IEnumShellItems = unsafe { folder.BindToHandler(None, &BHID_EnumItems) }?;
    let mut apps = Vec::new();
    loop {
        let mut one = [None];
        // SAFETY: `one` has room for one item. The end of the list is S_FALSE with nothing
        // fetched, which leaves `one` empty.
        if let Err(error) = unsafe { items.Next(&mut one, None) } {
            // A broken entry partway keeps the applications already read.
            log_line(&format!(
                "apps: listing stopped after {} entries: {error}",
                apps.len()
            ));
            break;
        }
        let [Some(item)] = one else { break };
        if let Some(app) = read_app(&item, skip_icons) {
            apps.push(app);
        }
    }
    Ok(apps)
}

fn read_app(item: &IShellItem, skip_icons: &HashSet<String>) -> Option<InstalledApp> {
    let name = display_name(item, SIGDN_NORMALDISPLAY)?;
    // The parsing name relative to the Applications folder is what `shell:AppsFolder\<id>`
    // opens: an AUMID, or a known-folder-relative path for an unpackaged program.
    // Source: <https://learn.microsoft.com/windows/win32/api/shobjidl_core/ne-shobjidl_core-sigdn>
    let id = display_name(item, SIGDN_PARENTRELATIVEPARSING)?;
    let png = if skip_icons.contains(&id) {
        None
    } else {
        icon(item)
    };
    Some(InstalledApp { id, name, png })
}

/// One of the item's names; `None` when the shell gives none or an empty one.
fn display_name(item: &IShellItem, kind: SIGDN) -> Option<String> {
    // SAFETY: `kind` is a SIGDN value; the returned string is ours to free.
    let name = unsafe { item.GetDisplayName(kind) }.ok()?;
    // SAFETY: a NUL-terminated string allocated by the shell with CoTaskMemAlloc, ours and
    // not used again.
    // Source: <https://learn.microsoft.com/windows/win32/api/shobjidl_core/nf-shobjidl_core-ishellitem-getdisplayname>
    let text = unsafe { take_pwstr(name) };
    text.ok().filter(|t| !t.trim().is_empty())
}

/// The item's icon, never a thumbnail of its content (`SIIGBF_ICONONLY`), as PNG.
fn icon(item: &IShellItem) -> Option<Vec<u8>> {
    use windows::core::Interface;

    let factory: IShellItemImageFactory = item.cast().ok()?;
    let size = SIZE {
        cx: ICON_PX,
        cy: ICON_PX,
    };
    // SAFETY: plain values in; the bitmap returned is ours and `bitmap_png` deletes it.
    // Source: <https://learn.microsoft.com/windows/win32/api/shobjidl_core/nf-shobjidl_core-ishellitemimagefactory-getimage>
    let bitmap = unsafe { factory.GetImage(size, SIIGBF_ICONONLY) }.ok()?;
    bitmap_png(bitmap)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installed_apps_include_explorer() {
        let apps = installed_apps(HashSet::new()).unwrap();
        assert!(apps.len() > 10, "{} apps", apps.len());
        assert!(
            apps.iter()
                .any(|a| a.id.to_lowercase().contains("explorer"))
                || apps.iter().any(|a| a.name.contains("Explorateur")),
            "no File Explorer"
        );
        let with_icon = apps.iter().filter(|a| a.png.is_some()).count();
        assert!(
            with_icon * 2 > apps.len(),
            "{with_icon} icons for {} apps",
            apps.len()
        );
    }

    #[test]
    fn skipped_ids_come_without_icon() {
        let skip: HashSet<String> = installed_apps(HashSet::new())
            .unwrap()
            .into_iter()
            .map(|a| a.id)
            .collect();
        let again = installed_apps(skip).unwrap();
        assert!(!again.is_empty());
        assert!(again.iter().all(|a| a.png.is_none()));
    }
}
