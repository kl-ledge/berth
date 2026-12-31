//! Images handed to the views: icon and bitmap handles read into pixels, pixels encoded as
//! PNG.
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

/// A shell bitmap larger than this on a side is left out: the dock asks for 128 px with
/// `SIIGBF_BIGGERSIZEOK`, so the shell may hand over a larger image; the desktop picture is
/// asked for at this very size.
pub(crate) const BITMAP_MAX_PX: i32 = 1024;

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

/// The image of a 32-bit `bitmap` as PNG, at its own size, then deletes the bitmap, which
/// the caller hands over. `None` when the handle is not a bitmap or is larger than 1024 px.
///
/// Made for the bitmaps of `IShellItemImageFactory::GetImage`: their colour is premultiplied
/// by their alpha, and a bitmap whose every alpha is zero carries no alpha at all.
pub(crate) fn bitmap_png(bitmap: HBITMAP) -> Option<Vec<u8>> {
    let png = read_bitmap(bitmap);
    // SAFETY: the caller handed the bitmap over; it is deleted once. A null or stale
    // handle is refused harmlessly.
    let _ = unsafe { DeleteObject(bitmap.into()) };
    png
}

fn read_bitmap(bitmap: HBITMAP) -> Option<Vec<u8>> {
    if bitmap.is_invalid() {
        return None;
    }
    let (width, height) = bitmap_size(bitmap)?;
    // A top-down DIB is described with a negative height; only its magnitude counts here,
    // `pixels` asking for the rows top-down whatever the bitmap's own order.
    // Source: <https://learn.microsoft.com/windows/win32/api/wingdi/ns-wingdi-bitmapinfoheader>
    let height = height.abs();
    if !(1..=BITMAP_MAX_PX).contains(&width) || !(1..=BITMAP_MAX_PX).contains(&height) {
        return None;
    }
    // SAFETY: a memory DC compatible with the screen, deleted below.
    let dc = unsafe { CreateCompatibleDC(None) };
    if dc.is_invalid() {
        return None;
    }
    let pixels = pixels(dc, bitmap, width, height);
    // SAFETY: created above, deleted once.
    let _ = unsafe { DeleteDC(dc) };
    let mut rgba = pixels?;
    premultiplied_to_rgba(&mut rgba);
    // Within 1..=1024, checked above.
    encode_png(&rgba, width as u32, height as u32)
}

/// Turns premultiplied BGRA into straight RGBA in place. When every alpha is zero the
/// bitmap has no alpha and comes out opaque; when a colour exceeds its alpha the colour
/// cannot have been premultiplied, so it is kept as it is.
fn premultiplied_to_rgba(pixels: &mut [u8]) {
    let chunks = pixels.as_chunks_mut::<4>().0;
    let no_alpha = chunks.iter().all(|p| p[3] == 0);
    let premultiplied = !no_alpha && chunks.iter().all(|p| p[..3].iter().all(|&c| c <= p[3]));
    for p in chunks {
        p.swap(0, 2);
        if no_alpha {
            p[3] = 255;
        } else if premultiplied && p[3] != 0 && p[3] != 255 {
            let a = u32::from(p[3]);
            for c in &mut p[..3] {
                // Rounded; never above 255 since c <= a.
                *c = ((u32::from(*c) * 255 + a / 2) / a) as u8;
            }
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
    // `info` asks for; the bitmap is selected into no DC (GetIconInfo's own copy, or a
    // bitmap handed over by its maker).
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
mod tests;
