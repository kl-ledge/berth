//! The zone layer: a click-through layered window that shows the pixels it is given,
//! for the drop zones drawn while Ctrl is held during a window drag.
//!
//! It draws nothing itself and decides no place; its caller paints the pixels. It is a
//! [`Layered`] window shown at full opacity: Windows composes it with per-pixel alpha
//! from `UpdateLayeredWindow`, in physical pixels, and it never takes a region
//! (`SetWindowRgn`, CLAUDE.md rule 9). Its title, [`TITLE`], lets the bench find it.

use std::io;

use windows::core::w;
#[cfg(test)]
use windows::Win32::Graphics::Gdi::DeleteObject;
#[cfg(test)]
use windows::Win32::UI::WindowsAndMessaging::{
    WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT,
};

use crate::layered::Layered;
use crate::WindowHandle;

/// The layer's window title, as the bench's window lister shows it.
pub const TITLE: &str = "Berth zones";

/// An open zone layer; dropping it destroys its window. Main thread of the window only.
#[derive(Debug)]
pub struct ZoneLayer {
    window: Layered,
}

impl ZoneLayer {
    /// Opens a hidden, unowned layer.
    ///
    /// # Errors
    ///
    /// When the window class cannot be registered or the window cannot be created.
    pub fn open() -> io::Result<ZoneLayer> {
        Ok(ZoneLayer {
            window: Layered::open(w!("BerthZones"), TITLE)?,
        })
    }

    /// The layer's window, for [`crate::hide`] and to place another window below it.
    pub fn handle(&self) -> WindowHandle {
        self.window.handle()
    }

    /// Shows `pixels` on `rect` (x, y, width, height in physical pixels), just under
    /// `above` in the z-order, without activating the layer.
    ///
    /// `pixels` are premultiplied BGRA, one `u32` per pixel, rows top to bottom,
    /// `width × height` of them, composed with per-pixel alpha by `UpdateLayeredWindow`.
    /// Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-updatelayeredwindow>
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
        self.window.show_below(rect, pixels, 255, above)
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
