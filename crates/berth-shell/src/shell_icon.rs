//! The icon of a launch target (an executable path or `shell:AppsFolder\<AUMID>`), as the
//! shell draws it, at a requested size.
//!
//! Asks the shell item, never the application: it works whether or not the target runs.
//! It does not cache icons nor choose their size.

use windows::core::HSTRING;
use windows::Win32::Foundation::SIZE;
use windows::Win32::Graphics::Gdi::DeleteObject;
use windows::Win32::UI::Shell::{
    IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY,
};

use crate::com::Com;
use crate::image::bitmap_png;

/// Side, in physical pixels, at which the dock asks for icons: enough for the largest dock
/// (150 %) under the magnifier.
pub const DOCK_ICON_PX: u32 = 128;

/// The icon of `target` as PNG, about `px` pixels square (the shell may hand a larger one
/// when it has no image of that size). `None` when the shell does not know the target.
///
/// Joins the MTA for the length of the call when the thread has not joined COM.
pub fn target_icon_png(target: &str, px: u32) -> Option<Vec<u8>> {
    if target.is_empty() || px == 0 {
        return None;
    }
    let _com = Com::mta();
    let side = i32::try_from(px).ok()?;
    let path = HSTRING::from(target);
    // SAFETY: `path` is a NUL-terminated string that outlives the call; no bind context.
    let factory: IShellItemImageFactory =
        unsafe { SHCreateItemFromParsingName(&path, None) }.ok()?;
    // ICONONLY: the icon, never a thumbnail of the file's content; BIGGERSIZEOK: no wait for
    // the shell to scale when it only has a bigger image.
    // Source: <https://learn.microsoft.com/windows/win32/api/shobjidl_core/nf-shobjidl_core-ishellitemimagefactory-getimage>
    // SAFETY: plain call; the bitmap it returns is ours and deleted below.
    let bitmap = unsafe {
        factory.GetImage(
            SIZE { cx: side, cy: side },
            SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK,
        )
    }
    .ok()?;
    let png = bitmap_png(bitmap);
    // SAFETY: the bitmap came from GetImage, which hands ownership to the caller; deleted once.
    let _ = unsafe { DeleteObject(bitmap.into()) };
    png
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png_side(png: &[u8]) -> u32 {
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        u32::from_be_bytes(png[16..20].try_into().unwrap())
    }

    #[test]
    fn explorer_has_an_icon_of_at_least_the_size_asked() {
        let explorer = std::env::var("SystemRoot").unwrap() + r"\explorer.exe";
        let png = target_icon_png(&explorer, DOCK_ICON_PX).expect("icon");
        assert!(png_side(&png) >= DOCK_ICON_PX);
    }

    #[test]
    fn an_unknown_target_has_no_icon() {
        assert_eq!(target_icon_png(r"C:\no\such\berth-target.exe", 32), None);
        assert_eq!(target_icon_png("", 32), None);
    }
}
