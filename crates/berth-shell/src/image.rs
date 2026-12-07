//! Images handed to the views: icon handles read into pixels, pixels encoded as PNG.
//!
//! Encoding goes through WinRT's `Windows.Graphics.Imaging` (WIC), which needs no extra
//! crate; a thread that calls it must have joined COM (the MTA, as the media and tray
//! threads do). This module does not scale, cache or decide which image to read.

use windows::Graphics::Imaging::{BitmapAlphaMode, BitmapEncoder, BitmapPixelFormat};
use windows::Storage::Streams::{DataReader, InMemoryRandomAccessStream};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, DeleteDC, DeleteObject, GetDIBits, GetObjectW, BITMAP, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HBITMAP, HDC,
};
use windows::Win32::UI::WindowsAndMessaging::{GetIconInfo, HICON, ICONINFO};

/// An icon larger than this on a side is not a notification icon; it is left out.
const ICON_MAX_PX: i32 = 256;

/// Encodes straight-alpha RGBA pixels, `width` × `height`, row after row from the top, as
/// PNG. `None` when `rgba` does not hold exactly that many pixels or WIC fails.
pub(crate) fn encode_png(rgba: &[u8], width: u32, height: u32) -> Option<Vec<u8>> {
    let len = (width as usize)
        .checked_mul(height as usize)?
        .checked_mul(4)?;
    if len == 0 || rgba.len() != len {
        return None;
    }
    encode(rgba, width, height).ok()
}

fn encode(rgba: &[u8], width: u32, height: u32) -> windows::core::Result<Vec<u8>> {
    let out = InMemoryRandomAccessStream::new()?;
    let encoder = BitmapEncoder::CreateAsync(BitmapEncoder::PngEncoderId()?, &out)?.join()?;
    encoder.SetPixelData(
        BitmapPixelFormat::Rgba8,
        BitmapAlphaMode::Straight,
        width,
        height,
        96.0,
        96.0,
        rgba,
    )?;
    encoder.FlushAsync()?.join()?;
    let size = u32::try_from(out.Size()?)
        .map_err(|_| windows::core::Error::from(windows::Win32::Foundation::E_INVALIDARG))?;
    let reader = DataReader::CreateDataReader(&out.GetInputStreamAt(0)?)?;
    reader.LoadAsync(size)?.join()?;
    let mut png = vec![0; size as usize];
    reader.ReadBytes(&mut png)?;
    Ok(png)
}

/// The image of `icon` as PNG, at its own size. `None` when the handle is not an icon,
/// is a monochrome icon (no colour bitmap; none of today's notification icons) or is
/// larger than 256 px.
///
/// The icon may belong to another process: icon handles are shared by the session.
pub(crate) fn icon_png(icon: HICON) -> Option<Vec<u8>> {
    let mut info = ICONINFO::default();
    // SAFETY: `info` is a valid out-pointer; a stale handle makes the call fail.
    unsafe { GetIconInfo(icon, &mut info) }.ok()?;
    // GetIconInfo hands out copies of both bitmaps, which the caller deletes.
    // Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-geticoninfo>
    let png = read_icon(&info);
    // SAFETY: both bitmaps came from GetIconInfo above and are deleted once; a null one is
    // refused harmlessly.
    unsafe {
        let _ = DeleteObject(info.hbmColor.into());
        let _ = DeleteObject(info.hbmMask.into());
    }
    png
}

fn read_icon(info: &ICONINFO) -> Option<Vec<u8>> {
    if info.hbmColor.is_invalid() {
        return None;
    }
    let (width, height) = bitmap_size(info.hbmColor)?;
    if !(1..=ICON_MAX_PX).contains(&width) || !(1..=ICON_MAX_PX).contains(&height) {
        return None;
    }
    // SAFETY: a memory DC compatible with the screen, deleted below.
    let dc = unsafe { CreateCompatibleDC(None) };
    if dc.is_invalid() {
        return None;
    }
    let color = pixels(dc, info.hbmColor, width, height);
    let mask = pixels(dc, info.hbmMask, width, height);
    // SAFETY: created above, deleted once.
    let _ = unsafe { DeleteDC(dc) };
    let mut rgba = color?;
    to_rgba(&mut rgba, mask.as_deref());
    // Within 1..=256, checked above.
    encode_png(&rgba, width as u32, height as u32)
}

/// The image of a 32-bit `bitmap` as PNG, at its own size, top row first whatever the
/// bitmap's own row order (`pixels` asks for top-down rows). `None` when the handle is not
/// a bitmap or a side exceeds 1024 px. The caller keeps and deletes the bitmap.
///
/// Its alpha is taken as premultiplied unless a colour channel exceeds its alpha, which
/// premultiplied data never does. Microsoft Learn does not document the alpha format of
/// the bitmap `IShellItemImageFactory::GetImage` returns; with `SIIGBF_ICONONLY`, the
/// icons of Explorer and of Settings measured straight on Windows 11 (lot 3 probe):
/// <https://learn.microsoft.com/windows/win32/api/shobjidl_core/nf-shobjidl_core-ishellitemimagefactory-getimage>
pub(crate) fn bitmap_png(bitmap: HBITMAP) -> Option<Vec<u8>> {
    let (width, height) = bitmap_size(bitmap)?;
    // A top-down DIB section may report a negative height.
    let height = height.abs();
    if !(1..=1024).contains(&width) || !(1..=1024).contains(&height) {
        return None;
    }
    // SAFETY: a memory DC compatible with the screen, deleted below.
    let dc = unsafe { CreateCompatibleDC(None) };
    if dc.is_invalid() {
        return None;
    }
    let read = pixels(dc, bitmap, width, height);
    // SAFETY: created above, deleted once.
    let _ = unsafe { DeleteDC(dc) };
    let mut rgba = read?;
    to_rgba(&mut rgba, None);
    unpremultiply(&mut rgba);
    // Within 1..=1024, checked above.
    encode_png(&rgba, width as u32, height as u32)
}

/// Turns premultiplied RGBA into straight RGBA in place; leaves pixels untouched when some
/// colour channel exceeds its alpha, proof that they were straight already.
fn unpremultiply(rgba: &mut [u8]) {
    let px = rgba.as_chunks_mut::<4>().0;
    if px.iter().any(|p| p[..3].iter().any(|&c| c > p[3])) {
        return;
    }
    for p in px.iter_mut().filter(|p| p[3] != 0 && p[3] != 255) {
        let a = u32::from(p[3]);
        for c in &mut p[..3] {
            *c = ((u32::from(*c) * 255 + a / 2) / a).min(255) as u8;
        }
    }
}

fn bitmap_size(bitmap: HBITMAP) -> Option<(i32, i32)> {
    let mut bm = BITMAP::default();
    // SAFETY: `bm` is a writable BITMAP whose size is passed with it.
    let read = unsafe {
        GetObjectW(
            bitmap.into(),
            size_of::<BITMAP>() as i32,
            Some((&mut bm as *mut BITMAP).cast()),
        )
    };
    (read != 0).then_some((bm.bmWidth, bm.bmHeight))
}

/// The first `height` rows of `bitmap` as 32-bit BGRA, top row first.
fn pixels(dc: HDC, bitmap: HBITMAP, width: i32, height: i32) -> Option<Vec<u8>> {
    if bitmap.is_invalid() {
        return None;
    }
    let mut info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            // A negative height asks for the rows top to bottom.
            // Source: <https://learn.microsoft.com/windows/win32/api/wingdi/ns-wingdi-bitmapinfoheader>
            biHeight: -height,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut out = vec![0u8; width as usize * height as usize * 4];
    // SAFETY: `out` holds exactly `height` rows of `width` 32-bit pixels, the format
    // `info` asks for; the bitmap is selected into no DC (a copy or a bitmap handed to us).
    let rows = unsafe {
        GetDIBits(
            dc,
            bitmap,
            0,
            height as u32,
            Some(out.as_mut_ptr().cast()),
            &mut info,
            DIB_RGB_COLORS,
        )
    };
    (rows == height).then_some(out)
}

/// Turns the colour bitmap's BGRA into RGBA in place. When every alpha is zero (an icon
/// drawn without alpha), the alpha comes from `mask`: a black mask pixel is opaque, a white
/// one transparent.
fn to_rgba(pixels: &mut [u8], mask: Option<&[u8]>) {
    let no_alpha = pixels.as_chunks::<4>().0.iter().all(|p| p[3] == 0);
    for (n, p) in pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        p.swap(0, 2);
        if no_alpha {
            let transparent = mask.and_then(|m| m.get(4 * n)).is_some_and(|&b| b != 0);
            p[3] = if transparent { 0 } else { 255 };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png_size(png: &[u8]) -> (u32, u32) {
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        let be = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
        (be(16), be(20))
    }

    #[test]
    fn pixels_are_encoded_as_a_png_of_their_size() {
        let png = encode_png(&[0x80; 3 * 2 * 4], 3, 2).unwrap();
        assert_eq!(png_size(&png), (3, 2));
    }

    #[test]
    fn a_buffer_of_the_wrong_length_is_not_encoded() {
        assert_eq!(encode_png(&[0; 15], 2, 2), None);
        assert_eq!(encode_png(&[], 0, 0), None);
    }

    #[test]
    fn colour_is_swapped_and_alpha_kept_when_present() {
        let mut px = vec![1, 2, 3, 0, 4, 5, 6, 200];
        to_rgba(&mut px, Some(&[0xFF; 8]));
        assert_eq!(px, [3, 2, 1, 0, 6, 5, 4, 200]);
    }

    #[test]
    fn missing_alpha_comes_from_the_mask() {
        let mut px = vec![1, 2, 3, 0, 4, 5, 6, 0];
        let mask = [0, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0];
        to_rgba(&mut px, Some(&mask));
        assert_eq!(px, [3, 2, 1, 255, 6, 5, 4, 0]);
    }

    #[test]
    fn premultiplied_alpha_is_undone() {
        let mut px = vec![64, 32, 0, 128, 10, 20, 30, 255, 0, 0, 0, 0];
        unpremultiply(&mut px);
        assert_eq!(px, [128, 64, 0, 128, 10, 20, 30, 255, 0, 0, 0, 0]);
    }

    #[test]
    fn straight_alpha_is_left_alone() {
        let mut px = vec![200, 32, 0, 128, 10, 20, 30, 255];
        unpremultiply(&mut px);
        assert_eq!(px, [200, 32, 0, 128, 10, 20, 30, 255]);
    }

    #[test]
    fn a_system_icon_comes_out_as_a_png() {
        use windows::Win32::UI::WindowsAndMessaging::{LoadIconW, IDI_APPLICATION};

        // SAFETY: a shared system icon, which must not be destroyed and is not.
        let icon = unsafe { LoadIconW(None, IDI_APPLICATION) }.unwrap();
        let (width, height) = png_size(&icon_png(icon).unwrap());
        assert!(width >= 16 && width == height, "{width} x {height}");
    }

    #[test]
    fn a_handle_that_is_no_icon_gives_no_image() {
        assert_eq!(icon_png(HICON(std::ptr::null_mut())), None);
    }
}
