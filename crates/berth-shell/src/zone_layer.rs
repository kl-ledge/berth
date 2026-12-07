//! The zone layer: a click-through layered window that shows the pixels it is given,
//! for the drop zones drawn while Ctrl is held during a window drag.
//!
//! It draws nothing itself and decides no place; its caller paints the pixels. Windows
//! composes it with per-pixel alpha from `UpdateLayeredWindow`, so it needs no window
//! procedure painting and no DPI handling: it works in physical pixels. It never takes
//! a region (`SetWindowRgn`, CLAUDE.md rule 9). Its title, [`TITLE`], lets the bench
//! find it.

use std::ffi::c_void;
use std::io;
use std::marker::PhantomData;
use std::ptr;

use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::{
    COLORREF, ERROR_CLASS_ALREADY_EXISTS, HINSTANCE, HWND, LPARAM, LRESULT, POINT, SIZE, WPARAM,
};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, SelectObject, AC_SRC_ALPHA,
    AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION, DIB_RGB_COLORS,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, RegisterClassW, SetWindowPos,
    UpdateLayeredWindow, HTTRANSPARENT, MA_NOACTIVATE, SWP_NOACTIVATE, SWP_SHOWWINDOW, ULW_ALPHA,
    WINDOW_EX_STYLE, WM_MOUSEACTIVATE, WM_NCHITTEST, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT, WS_POPUP,
};

use crate::WindowHandle;

/// The layer's window title, as the bench's window lister shows it.
pub const TITLE: &str = "Berth zones";

/// The layer's extended styles. `WS_EX_LAYERED` with `WS_EX_TRANSPARENT` lets every
/// click through, `WS_EX_NOACTIVATE` keeps the focus on the dragged window, and
/// `WS_EX_TOOLWINDOW` keeps it out of the taskbar and Alt+Tab. `WS_EX_TOPMOST` is left out:
/// `show_below` inserts the layer after a non-topmost window, which cancels it
/// (SetWindowPos remarks).
/// Source: <https://learn.microsoft.com/windows/win32/winmsg/extended-window-styles>
fn ex_styles() -> WINDOW_EX_STYLE {
    WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW
}

/// An open zone layer; dropping it destroys its window. Main thread of the window only.
#[derive(Debug)]
pub struct ZoneLayer {
    handle: WindowHandle,
    /// Keeps the layer on the thread that made it, which owns its window: not `Send`,
    /// not `Sync`.
    _thread: PhantomData<*const ()>,
}

impl ZoneLayer {
    /// Opens a hidden, unowned layer.
    ///
    /// # Errors
    ///
    /// When the window class cannot be registered or the window cannot be created.
    pub fn open() -> io::Result<ZoneLayer> {
        let class = w!("BerthZones");
        // SAFETY: static strings; `wc` lives across RegisterClassW, and `layer_proc`
        // matches WNDPROC for the program's lifetime.
        unsafe {
            let instance = HINSTANCE(GetModuleHandleW(None)?.0);
            let wc = WNDCLASSW {
                lpfnWndProc: Some(layer_proc),
                hInstance: instance,
                lpszClassName: class,
                ..Default::default()
            };
            if RegisterClassW(&wc) == 0 {
                let error = io::Error::last_os_error();
                if error.raw_os_error() != Some(ERROR_CLASS_ALREADY_EXISTS.0 as i32) {
                    return Err(error);
                }
            }
            let title = HSTRING::from(TITLE);
            let hwnd = CreateWindowExW(
                ex_styles(),
                class,
                PCWSTR(title.as_ptr()),
                WS_POPUP,
                0,
                0,
                0,
                0,
                None,
                None,
                Some(instance),
                None,
            )?;
            Ok(ZoneLayer {
                handle: WindowHandle(hwnd.0 as isize),
                _thread: PhantomData,
            })
        }
    }

    /// The layer's window, for [`crate::hide`] and to place another window below it.
    pub fn handle(&self) -> WindowHandle {
        self.handle
    }

    /// Shows `pixels` on `rect` (x, y, width, height in physical pixels), just under
    /// `above` in the z-order, without activating the layer.
    ///
    /// `pixels` are premultiplied BGRA, one `u32` per pixel, rows top to bottom,
    /// `width × height` of them. They are copied into a 32-bit DIB section that
    /// `UpdateLayeredWindow` composes with per-pixel alpha.
    /// Sources: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-updatelayeredwindow>,
    /// <https://learn.microsoft.com/windows/win32/api/wingdi/nf-wingdi-createdibsection>
    ///
    /// # Errors
    ///
    /// When `rect` is empty, when `pixels.len()` is not `width × height`, or when
    /// Windows refuses the bitmap or the update.
    pub fn show_below(
        &self,
        rect: (i32, i32, i32, i32),
        pixels: &[u32],
        above: WindowHandle,
    ) -> io::Result<()> {
        let (x, y, w, h) = rect;
        let count = usize::try_from(w)
            .ok()
            .zip(usize::try_from(h).ok())
            .map(|(w, h)| w * h)
            .filter(|&n| n > 0);
        if count != Some(pixels.len()) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("{} pixels for a {w} × {h} layer", pixels.len()),
            ));
        }
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                // A negative height asks for the rows top to bottom.
                // Source: <https://learn.microsoft.com/windows/win32/api/wingdi/ns-wingdi-bitmapinfoheader>
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let at = POINT { x, y };
        let size = SIZE { cx: w, cy: h };
        let origin = POINT::default();
        // SAFETY: `info` asks for `w × h` 32-bit pixels, which is `pixels.len()` (checked
        // above), so the copy stays inside the section's bits. The bitmap is selected
        // out of the memory DC before either is deleted, each once. The pointers given to
        // UpdateLayeredWindow live for the call; a stale `above` makes SetWindowPos fail.
        unsafe {
            let dc = CreateCompatibleDC(None);
            if dc.is_invalid() {
                return Err(io::Error::last_os_error());
            }
            let mut bits: *mut c_void = ptr::null_mut();
            let section = CreateDIBSection(
                Some(dc),
                &info,
                DIB_RGB_COLORS,
                &mut bits,
                None,
                0,
            );
            let bitmap = match section {
                Ok(bitmap) if !bits.is_null() => bitmap,
                Ok(bitmap) => {
                    let _ = DeleteObject(bitmap.into());
                    let _ = DeleteDC(dc);
                    return Err(io::Error::other("no bits in the layer's bitmap"));
                }
                Err(e) => {
                    let _ = DeleteDC(dc);
                    return Err(e.into());
                }
            };
            ptr::copy_nonoverlapping(pixels.as_ptr(), bits.cast::<u32>(), pixels.len());
            let old = SelectObject(dc, bitmap.into());
            let updated = UpdateLayeredWindow(
                self.handle.hwnd(),
                None,
                Some(&at),
                Some(&size),
                Some(dc),
                Some(&origin),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            );
            let _ = SelectObject(dc, old);
            let _ = DeleteObject(bitmap.into());
            let _ = DeleteDC(dc);
            updated?;
            SetWindowPos(
                self.handle.hwnd(),
                Some(above.hwnd()),
                x,
                y,
                w,
                h,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            )?;
        }
        Ok(())
    }
}

impl Drop for ZoneLayer {
    fn drop(&mut self) {
        // SAFETY: the layer's own window, destroyed once.
        let _ = unsafe { DestroyWindow(self.handle.hwnd()) };
    }
}

/// Lets every click through to what lies under the layer and never activates it.
unsafe extern "system" fn layer_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_NCHITTEST => LRESULT(HTTRANSPARENT as isize),
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        // SAFETY: the default procedure of the same window, with the same arguments.
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Graphics::Gdi::{CreateRectRgn, GetWindowRgn, RGN_ERROR};
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, GetWindowTextW, IsWindow, IsWindowVisible, GWL_EXSTYLE,
    };

    #[test]
    fn layer_is_click_through_and_has_no_region() {
        let layer = ZoneLayer::open().expect("layer opens");
        let hwnd = layer.handle().hwnd();
        // SAFETY: the layer's window is alive until the drop below; the region is
        // deleted after the call that reads into it.
        unsafe {
            let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
            for flag in [
                WS_EX_LAYERED,
                WS_EX_TRANSPARENT,
                WS_EX_NOACTIVATE,
                WS_EX_TOOLWINDOW,
            ] {
                assert_eq!(style & flag.0, flag.0, "{flag:?}");
            }
            let region = CreateRectRgn(0, 0, 0, 0);
            assert_eq!(GetWindowRgn(hwnd, region), RGN_ERROR);
            let _ = DeleteObject(region.into());
            assert!(!IsWindowVisible(hwnd).as_bool());
        }
        let shown = layer.show_below((0, 0, 4, 2), &[0; 8], WindowHandle(0));
        assert!(shown.is_ok());
        let short = layer.show_below((0, 0, 4, 2), &[0; 7], WindowHandle(0));
        assert!(short.is_err());
        drop(layer);
        // SAFETY: a handle query; the window is gone.
        assert!(!unsafe { IsWindow(Some(hwnd)) }.as_bool());
    }

    #[test]
    fn layer_is_titled_for_the_bench() {
        let layer = ZoneLayer::open().expect("layer opens");
        let mut text = [0u16; 32];
        // SAFETY: the layer's window, and a buffer that lives for the call.
        let len = unsafe { GetWindowTextW(layer.handle().hwnd(), &mut text) } as usize;
        assert_eq!(String::from_utf16_lossy(&text[..len]), TITLE);
    }
}
