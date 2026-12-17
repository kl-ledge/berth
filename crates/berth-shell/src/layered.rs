//! A click-through layered window that shows the pixels it is given, shared by the zone
//! layer and the accent frame.
//!
//! It draws nothing itself; its owner paints the pixels. Windows composes it with
//! per-pixel alpha from `UpdateLayeredWindow`, so it needs no window procedure painting
//! and no DPI handling: it works in physical pixels. It never takes a region
//! (`SetWindowRgn`, CLAUDE.md rule 9), a click or the focus.

use std::ffi::c_void;
use std::io;
use std::marker::PhantomData;
use std::ptr;

use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Foundation::{
    COLORREF, ERROR_CLASS_ALREADY_EXISTS, HINSTANCE, HWND, LPARAM, LRESULT, POINT, SIZE, WPARAM,
};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, SelectObject, AC_SRC_ALPHA,
    AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION, DIB_RGB_COLORS,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, IsWindowVisible, RegisterClassW, SetWindowPos,
    UpdateLayeredWindow, HTTRANSPARENT, MA_NOACTIVATE, SWP_NOACTIVATE, SWP_SHOWWINDOW, ULW_ALPHA,
    WINDOW_EX_STYLE, WM_MOUSEACTIVATE, WM_NCHITTEST, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT, WS_POPUP,
};

use crate::WindowHandle;

/// The window's extended styles. `WS_EX_LAYERED` with `WS_EX_TRANSPARENT` lets every
/// click through, `WS_EX_NOACTIVATE` keeps the focus where it is, and `WS_EX_TOOLWINDOW`
/// keeps it out of the taskbar and Alt+Tab. `WS_EX_TOPMOST` is left out: `show_below`
/// inserts the window after a non-topmost window, which cancels it (SetWindowPos remarks).
/// Source: <https://learn.microsoft.com/windows/win32/winmsg/extended-window-styles>
fn ex_styles() -> WINDOW_EX_STYLE {
    WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW
}

/// An open layered window; dropping it destroys the window. Main thread of the window only.
#[derive(Debug)]
pub(crate) struct Layered {
    handle: WindowHandle,
    /// Keeps the window on the thread that made it, which owns it: not `Send`, not `Sync`.
    _thread: PhantomData<*const ()>,
}

impl Layered {
    /// Opens a hidden, unowned window of `class` (registered on first use) titled `title`.
    ///
    /// # Errors
    ///
    /// When the window class cannot be registered or the window cannot be created.
    pub(crate) fn open(class: PCWSTR, title: &str) -> io::Result<Layered> {
        // SAFETY: `class` is a static string from the callers' `w!`; `wc` lives across
        // RegisterClassW, `title` across CreateWindowExW, and `layer_proc` matches
        // WNDPROC for the program's lifetime.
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
            let title = HSTRING::from(title);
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
            Ok(Layered {
                handle: WindowHandle(hwnd.0 as isize),
                _thread: PhantomData,
            })
        }
    }

    /// The window, for [`crate::hide`] and to place another window below it.
    pub(crate) fn handle(&self) -> WindowHandle {
        self.handle
    }

    /// Shows `pixels` on `rect` (x, y, width, height in physical pixels) at `opacity`
    /// (0 to 255, applied over the pixels' own alpha), just under `above` in the
    /// z-order, without activating the window.
    ///
    /// `pixels` are premultiplied BGRA, one `u32` per pixel, rows top to bottom,
    /// `width × height` of them. They are copied into a 32-bit DIB section that
    /// `UpdateLayeredWindow` composes with per-pixel alpha, times `SourceConstantAlpha`.
    /// Sources: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-updatelayeredwindow>,
    /// <https://learn.microsoft.com/windows/win32/api/wingdi/ns-wingdi-blendfunction>,
    /// <https://learn.microsoft.com/windows/win32/api/wingdi/nf-wingdi-createdibsection>
    ///
    /// # Errors
    ///
    /// When `rect` is empty, when `pixels.len()` is not `width × height`, or when
    /// Windows refuses the bitmap or the update.
    pub(crate) fn show_below(
        &self,
        rect: (i32, i32, i32, i32),
        pixels: &[u32],
        opacity: u8,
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
        let blend = blend(opacity);
        let at = POINT { x, y };
        let size = SIZE { cx: w, cy: h };
        let origin = POINT::default();
        // SAFETY: `info` asks for `w × h` 32-bit pixels, which is `pixels.len()` (checked
        // above), so the copy stays inside the section's bits. The bitmap is selected
        // out of the memory DC before either is deleted, each once. The pointers given to
        // UpdateLayeredWindow live for the call.
        unsafe {
            let dc = CreateCompatibleDC(None);
            if dc.is_invalid() {
                return Err(io::Error::last_os_error());
            }
            let mut bits: *mut c_void = ptr::null_mut();
            let section = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0);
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
        }
        self.stand_below(rect, above)
    }

    /// Moves the window's last pixels to `rect`'s origin at `opacity`, just under `above`,
    /// without sending them again: `UpdateLayeredWindow` takes no source DC and no size
    /// when the shape and content of the window do not change. `rect`'s size must be the
    /// one last shown, on a window still visible.
    /// Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-updatelayeredwindow>
    ///
    /// # Errors
    ///
    /// When Windows refuses the update or the move.
    pub(crate) fn fade_below(
        &self,
        rect: (i32, i32, i32, i32),
        opacity: u8,
        above: WindowHandle,
    ) -> io::Result<()> {
        let blend = blend(opacity);
        let at = POINT {
            x: rect.0,
            y: rect.1,
        };
        // SAFETY: the window this value opened; the pointers live for the call.
        unsafe {
            UpdateLayeredWindow(
                self.handle.hwnd(),
                None,
                Some(&at),
                None,
                None,
                None,
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            )?;
        }
        self.stand_below(rect, above)
    }

    /// Whether the window is shown now.
    pub(crate) fn is_visible(&self) -> bool {
        // SAFETY: a handle query on the window this value opened.
        unsafe { IsWindowVisible(self.handle.hwnd()) }.as_bool()
    }

    /// Shows the window on `rect`, just under `above`, without activating it.
    fn stand_below(&self, rect: (i32, i32, i32, i32), above: WindowHandle) -> io::Result<()> {
        let (x, y, w, h) = rect;
        // SAFETY: integers and handles only; a stale `above` makes the call fail.
        unsafe {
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

/// The per-pixel alpha blend at `opacity`, applied over the pixels' own alpha.
/// Source: <https://learn.microsoft.com/windows/win32/api/wingdi/ns-wingdi-blendfunction>
fn blend(opacity: u8) -> BLENDFUNCTION {
    BLENDFUNCTION {
        BlendOp: AC_SRC_OVER as u8,
        BlendFlags: 0,
        SourceConstantAlpha: opacity,
        AlphaFormat: AC_SRC_ALPHA as u8,
    }
}

impl Drop for Layered {
    fn drop(&mut self) {
        // SAFETY: the window this value opened, destroyed once.
        let _ = unsafe { DestroyWindow(self.handle.hwnd()) };
    }
}

/// Lets every click through to what lies under the window and never activates it.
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
