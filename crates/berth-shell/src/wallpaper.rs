//! The desktop picture Windows shows on a screen, small enough for a view.
//!
//! Reads the picture Windows itself is set to: a program that draws its own desktop
//! (Wallpaper Engine) is not seen. It neither caches the picture nor follows its changes.

use windows::core::HSTRING;
use windows::Win32::Foundation::SIZE;
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};
use windows::Win32::UI::Shell::{
    DesktopWallpaper, IDesktopWallpaper, IShellItemImageFactory, SHCreateItemFromParsingName,
    SIIGBF_RESIZETOFIT, SIIGBF_THUMBNAILONLY,
};

use crate::com::{take_pwstr, Apartment};
use crate::image::{bitmap_png, BITMAP_MAX_PX};
use crate::log::log_line;

/// The desktop picture of `monitor` (a [`crate::Monitor::id`]) as PNG, whole, shrunk to at
/// most 1024 px on a side. `None`, with one line in the log, when that screen has no
/// picture (a plain colour) or it cannot be read.
///
/// Reads a file and may decode a large picture: call it off the main thread. Joins the MTA
/// for the length of the call when the thread has not joined COM.
pub fn wallpaper_png(monitor: &str) -> Option<Vec<u8>> {
    let _com = Apartment::mta();
    let png = picture_path(monitor).and_then(|path| picture_png(&path));
    // The reason alone: the path may name the user.
    png.map_err(|reason| log_line(&format!("wallpaper: {reason}")))
        .ok()
}

/// The path of the picture shown on `monitor`.
fn picture_path(monitor: &str) -> Result<String, String> {
    // The monitor's id is its device interface path, which is what this interface takes.
    // Source: <https://learn.microsoft.com/windows/win32/api/shobjidl_core/nf-shobjidl_core-idesktopwallpaper-getwallpaper>
    let monitor = HSTRING::from(monitor);
    // SAFETY: COM is joined by the caller; no aggregation.
    let desktop: IDesktopWallpaper =
        unsafe { CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL) }
            .map_err(|e| format!("not available: {e}"))?;
    // SAFETY: `monitor` is a NUL-terminated string that outlives the call.
    let path = unsafe { desktop.GetWallpaper(&monitor) }.map_err(|e| format!("not told: {e}"))?;
    if path.is_null() {
        return Err("no picture".into());
    }
    // SAFETY: a NUL-terminated string allocated by COM for its caller, ours and not used again.
    let path = unsafe { take_pwstr(path) }.map_err(|e| format!("unreadable path: {e}"))?;
    if path.is_empty() {
        return Err("no picture".into());
    }
    Ok(path)
}

/// The picture at `path` as PNG, shrunk to fit [`BITMAP_MAX_PX`] on each side.
fn picture_png(path: &str) -> Result<Vec<u8>, String> {
    let path = HSTRING::from(path);
    // SAFETY: `path` is a NUL-terminated string that outlives the call; no bind context.
    let factory: IShellItemImageFactory = unsafe { SHCreateItemFromParsingName(&path, None) }
        .map_err(|e| format!("not found: {e}"))?;
    let size = SIZE {
        cx: BITMAP_MAX_PX,
        cy: BITMAP_MAX_PX,
    };
    // RESIZETOFIT keeps the proportions; THUMBNAILONLY fails rather than answer the icon of
    // the file's type.
    // Source: <https://learn.microsoft.com/windows/win32/api/shobjidl_core/nf-shobjidl_core-ishellitemimagefactory-getimage>
    // SAFETY: plain values in; the bitmap it returns is ours and `bitmap_png` deletes it.
    let bitmap = unsafe { factory.GetImage(size, SIIGBF_RESIZETOFIT | SIIGBF_THUMBNAILONLY) }
        .map_err(|e| format!("no image: {e}"))?;
    bitmap_png(bitmap).ok_or_else(|| "not encoded".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::image::encode_png;

    fn png_size(png: &[u8]) -> (u32, u32) {
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        let be = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
        (be(16), be(20))
    }

    #[test]
    fn a_large_picture_is_shrunk_whole() {
        let _com = Apartment::mta();
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("wall.png");
        let png = encode_png(&[0x80; 2048 * 1024 * 4], 2048, 1024).unwrap();
        std::fs::write(&file, png).unwrap();
        let shrunk = picture_png(file.to_str().unwrap()).unwrap();
        assert_eq!(png_size(&shrunk), (1024, 512));
    }

    #[test]
    fn a_missing_file_or_one_that_is_no_picture_gives_a_reason() {
        let _com = Apartment::mta();
        let dir = tempfile::tempdir().unwrap();
        assert!(picture_png(dir.path().join("gone.jpg").to_str().unwrap()).is_err());
        // Its icon is not its picture.
        let file = dir.path().join("data.bin");
        std::fs::write(&file, b"not a picture").unwrap();
        assert!(picture_png(file.to_str().unwrap()).is_err());
    }

    #[test]
    fn the_picture_of_each_screen_fits() {
        // An unknown screen is not tried: Windows answers it with the picture all screens
        // share, when they share one.
        for monitor in crate::monitors() {
            // A plain colour gives none.
            if let Some(png) = wallpaper_png(&monitor.id) {
                let (width, height) = png_size(&png);
                assert!(width <= 1024 && height <= 1024, "{width} x {height}");
            }
        }
    }
}
