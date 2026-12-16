//! A plate painted solid, for a surface that wears no glass (the placement preview under
//! Opaque).
//!
//! A plate is composed by DWM with per-pixel alpha: [`Plate::open`] turns blur-behind on
//! over an empty region, so its black background is see-through and only the glass shows.
//! Neither glass can be made solid: the bench measured the accent's acrylic at tint 0xff
//! as see-through as at 0xb3 (2026-12-16 retest, 87 over white and 37 over black in the
//! dark theme, like translucent; `docs/recette/dock-accent.md` already saw its tint change
//! almost nothing), and DWM's system backdrop takes no tint at all. A solid plate turns
//! blur-behind off, so DWM composes the window opaque again, wears neither glass, and
//! fills its client area with the colour on `WM_ERASEBKGND`.
//! Sources: <https://learn.microsoft.com/windows/win32/api/dwmapi/nf-dwmapi-dwmenableblurbehindwindow>,
//! <https://learn.microsoft.com/windows/win32/winmsg/wm-erasebkgnd>

use std::cell::RefCell;
use std::collections::HashMap;
use std::io;

use windows::Win32::Foundation::{COLORREF, HWND, RECT};
use windows::Win32::Graphics::Dwm::{
    DwmEnableBlurBehindWindow, DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE,
    DWM_BB_BLURREGION, DWM_BB_ENABLE, DWM_BLURBEHIND, DWM_WINDOW_CORNER_PREFERENCE,
};
use windows::Win32::Graphics::Gdi::{
    CreateRectRgn, CreateSolidBrush, DeleteObject, FillRect, InvalidateRect, HDC,
};
use windows::Win32::UI::WindowsAndMessaging::GetClientRect;

use super::Plate;
use crate::glass::corner_preference;
use crate::Corners;

thread_local! {
    /// The colour each solid plate of this thread is filled with, by window handle.
    static FILLS: RefCell<HashMap<isize, COLORREF>> = RefCell::default();
}

/// `0x00BBGGRR`, as GDI takes a colour.
fn colorref([r, g, b]: [u8; 3]) -> COLORREF {
    COLORREF(u32::from(r) | u32::from(g) << 8 | u32::from(b) << 16)
}

impl Plate {
    /// Paints the plate solid in `rgb` with DWM's `corners`, or gives it back its
    /// see-through background (`None`), on which a glass shows. The caller takes the
    /// glass off first ([`crate::set_glass`], [`crate::set_accent`]): a solid plate
    /// wears none. Call it on the plate's thread, where its window procedure paints.
    ///
    /// # Errors
    /// When DWM refuses to turn blur-behind off or on.
    pub fn set_fill(&self, rgb: Option<[u8; 3]>, corners: Corners) -> io::Result<()> {
        let hwnd = self.handle.hwnd();
        let _ = FILLS.try_with(|fills| match rgb {
            Some(rgb) => fills.borrow_mut().insert(self.handle.0, colorref(rgb)),
            None => fills.borrow_mut().remove(&self.handle.0),
        });
        blur_behind(hwnd, rgb.is_none())?;
        if rgb.is_some() {
            let corner = corner_preference(Some(corners));
            // SAFETY: DWM reads the preference from a reference that lives for the call;
            // a refused corner leaves square corners, no error.
            let _ = unsafe {
                DwmSetWindowAttribute(
                    hwnd,
                    DWMWA_WINDOW_CORNER_PREFERENCE,
                    std::ptr::from_ref(&corner).cast(),
                    size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
                )
            };
        }
        // SAFETY: the plate's own window; the whole client area is painted again.
        let _ = unsafe { InvalidateRect(Some(hwnd), None, true) };
        Ok(())
    }

    /// The colour the plate is filled with, `None` while see-through.
    pub fn fill(&self) -> Option<[u8; 3]> {
        FILLS
            .try_with(|fills| fills.borrow().get(&self.handle.0).copied())
            .ok()
            .flatten()
            .map(|c| [c.0 as u8, (c.0 >> 8) as u8, (c.0 >> 16) as u8])
    }
}

/// Turns DWM's per-pixel alpha composition of `hwnd` on (blur-behind over an empty
/// region: the background is see-through) or off (the window is opaque).
pub(super) fn blur_behind(hwnd: HWND, on: bool) -> io::Result<()> {
    // SAFETY: the region lives until DWM has copied it, then is deleted; the structure
    // is a reference that lives for the call.
    unsafe {
        let empty = CreateRectRgn(0, 0, -1, -1);
        let blur = DWM_BLURBEHIND {
            dwFlags: if on {
                DWM_BB_ENABLE | DWM_BB_BLURREGION
            } else {
                DWM_BB_ENABLE
            },
            fEnable: on.into(),
            hRgnBlur: empty,
            fTransitionOnMaximized: false.into(),
        };
        let result = DwmEnableBlurBehindWindow(hwnd, &blur);
        let _ = DeleteObject(empty.into());
        result.map_err(io::Error::from)
    }
}

/// Fills the client area of a solid plate on `WM_ERASEBKGND`; returns false for a
/// see-through one, whose default erase paints the black that DWM composes away.
pub(super) fn erase(hwnd: HWND, hdc: HDC) -> bool {
    let Some(color) = FILLS
        .try_with(|fills| fills.borrow().get(&(hwnd.0 as isize)).copied())
        .ok()
        .flatten()
    else {
        return false;
    };
    let mut rect = RECT::default();
    // SAFETY: the device context Windows passed with the message, for the call; the
    // brush is deleted once used.
    unsafe {
        if GetClientRect(hwnd, &mut rect).is_err() {
            return false;
        }
        let brush = CreateSolidBrush(color);
        FillRect(hdc, &rect, brush);
        let _ = DeleteObject(brush.into());
    }
    true
}

/// Forgets the fill of a plate that goes away.
pub(super) fn forget(handle: isize) {
    let _ = FILLS.try_with(|fills| fills.borrow_mut().remove(&handle));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::WindowHandle;

    #[test]
    fn a_gdi_colour_is_bgr() {
        assert_eq!(colorref([0x2c, 0x29, 0x24]), COLORREF(0x0024_292c));
    }

    #[test]
    fn a_plate_goes_solid_and_back_to_see_through() {
        let plate = Plate::open(WindowHandle(0)).expect("plate");
        assert_eq!(plate.fill(), None);
        plate
            .set_fill(Some([0xff, 0xfe, 0xfb]), Corners::Round)
            .expect("solid");
        assert_eq!(plate.fill(), Some([0xff, 0xfe, 0xfb]));
        plate.set_fill(None, Corners::Round).expect("see-through");
        assert_eq!(plate.fill(), None);
    }
}
