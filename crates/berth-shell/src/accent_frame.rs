//! The accent frame: a click-through layered window that shows the placement preview as
//! the mockup draws it, a rounded frame stroked with Berth's accent colour and filled with
//! it at 12 %, whatever the Transparence.
//!
//! It wears no glass: its pixels, painted by [`paint_frame`], are composed by Windows with
//! per-pixel alpha through `UpdateLayeredWindow` from a 32-bit `CreateDIBSection` bitmap,
//! and `show_below`'s opacity fades the whole frame without painting it again. It never
//! takes a region (`SetWindowRgn`, CLAUDE.md rule 9), a click or the focus. Its title,
//! [`TITLE`], lets the bench find it.
//! Sources: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-updatelayeredwindow>,
//! <https://learn.microsoft.com/windows/win32/api/wingdi/nf-wingdi-createdibsection>

use std::cell::RefCell;
use std::io;

use berth_core::motion::{FRAME_FILL_PCT, FRAME_RADIUS_PX, FRAME_STROKE_PX};
use windows::core::w;

use crate::layered::Layered;
use crate::WindowHandle;

mod paint;

pub use paint::{paint_frame, paint_outline};

/// The frame's window title, as the bench's window lister shows it.
pub const TITLE: &str = "Berth placement";

/// How the frame is drawn, in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameStyle {
    /// The accent colour, red, green, blue.
    pub rgb: [u8; 3],
    /// Width of the stroke along the edge, drawn at full strength.
    pub stroke_px: i32,
    /// Corner radius.
    pub radius_px: i32,
    /// Alpha of the fill inside the stroke, 0 to 255.
    pub fill_alpha: u8,
    /// The stroke in dashes and nothing inside: a place that cannot be taken.
    pub dashed: bool,
}

impl FrameStyle {
    /// The mockup's frame for `rgb` on a screen at `dpi_scale` (1.0 at 96 DPI): stroke
    /// `FRAME_STROKE_PX` and radius `FRAME_RADIUS_PX` times the scale, rounded (the stroke
    /// at least 1), fill `FRAME_FILL_PCT` of 255, rounded (31).
    pub fn at_scale(rgb: [u8; 3], dpi_scale: f64) -> FrameStyle {
        FrameStyle {
            rgb,
            stroke_px: ((FRAME_STROKE_PX * dpi_scale).round() as i32).max(1),
            radius_px: (FRAME_RADIUS_PX * dpi_scale).round() as i32,
            fill_alpha: (f64::from(FRAME_FILL_PCT) * 255.0 / 100.0).round() as u8,
            dashed: false,
        }
    }

    /// This style with its stroke in dashes, unfilled, when `dashed`.
    pub fn dashed(self, dashed: bool) -> FrameStyle {
        FrameStyle { dashed, ..self }
    }
}

/// The last pixels painted, kept with the size and style they were painted for.
#[derive(Debug)]
struct Painted {
    size: (i32, i32),
    style: FrameStyle,
    pixels: Vec<u32>,
}

/// Whether the frame's pixels must go to Windows again, given the size and style `last`
/// sent and whether the window is `visible`: a hidden or never-shown frame, a new size or
/// a new style takes a whole bitmap; a visible frame that only fades or moves takes the
/// blend alone.
fn needs_pixels(
    last: Option<((i32, i32), FrameStyle)>,
    size: (i32, i32),
    style: FrameStyle,
    visible: bool,
) -> bool {
    !visible || last != Some((size, style))
}

/// An open accent frame; dropping it destroys its window. Main thread of the window only
/// (not `Send`).
#[derive(Debug)]
pub struct AccentFrame {
    window: Layered,
    painted: RefCell<Option<Painted>>,
}

impl AccentFrame {
    /// Opens a hidden, unowned frame.
    ///
    /// # Errors
    ///
    /// When the window class cannot be registered or the window cannot be created.
    pub fn open() -> io::Result<AccentFrame> {
        Ok(AccentFrame {
            window: Layered::open(w!("BerthPlacement"), TITLE)?,
            painted: RefCell::new(None),
        })
    }

    /// The frame's window, for [`crate::hide`] and to place another window below it.
    pub fn handle(&self) -> WindowHandle {
        self.window.handle()
    }

    /// Shows the frame in `style` on `rect` (x, y, width, height in physical pixels) at
    /// `opacity` (0 to 255), just under `above` in the z-order, without activating it.
    /// The pixels are painted again only when the size or the style changes, and sent to
    /// Windows again only then or when the frame was hidden: a fade or a move of a
    /// visible frame sends the blend alone.
    ///
    /// # Errors
    ///
    /// When `rect` is empty, or when Windows refuses the bitmap or the update.
    pub fn show_below(
        &self,
        rect: (i32, i32, i32, i32),
        style: FrameStyle,
        opacity: u8,
        above: WindowHandle,
    ) -> io::Result<()> {
        let size = (rect.2, rect.3);
        let mut painted = self.painted.borrow_mut();
        let last = painted.as_ref().map(|p| (p.size, p.style));
        if !needs_pixels(last, size, style, self.window.is_visible()) {
            return self.window.fade_below(rect, opacity, above);
        }
        let current = match painted.take() {
            Some(p) if p.size == size && p.style == style => p,
            _ => Painted {
                size,
                style,
                pixels: paint_frame(size.0, size.1, style),
            },
        };
        let shown = self
            .window
            .show_below(rect, &current.pixels, opacity, above);
        *painted = Some(current);
        shown
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Foundation::RECT;
    use windows::Win32::Graphics::Gdi::{CreateRectRgn, DeleteObject, GetWindowRgn, RGN_ERROR};
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, GetWindowRect, GetWindowTextW, IsWindow, IsWindowVisible, GWL_EXSTYLE,
        WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT,
    };

    const CORAL: [u8; 3] = [0xd6, 0x54, 0x3d];

    #[test]
    fn a_visible_frame_that_only_fades_or_moves_sends_no_pixels() {
        let style = FrameStyle::at_scale(CORAL, 1.0);
        let last = Some(((40, 30), style));
        assert!(!needs_pixels(last, (40, 30), style, true));
        assert!(needs_pixels(last, (40, 30), style, false), "hidden");
        assert!(needs_pixels(None, (40, 30), style, true), "never sent");
        assert!(needs_pixels(last, (41, 30), style, true), "resized");
        let other = FrameStyle::at_scale([0x3d, 0x54, 0xd6], 1.0);
        assert!(needs_pixels(last, (40, 30), other, true), "restyled");
        assert!(needs_pixels(last, (40, 30), style.dashed(true), true));
    }

    #[test]
    fn the_frame_is_click_through_without_focus_or_region() {
        let frame = AccentFrame::open().expect("frame opens");
        let hwnd = frame.handle().hwnd();
        // SAFETY: the frame's window is alive until the drop below; the region is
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
        drop(frame);
        // SAFETY: a handle query; the window is gone.
        assert!(!unsafe { IsWindow(Some(hwnd)) }.as_bool());
    }

    #[test]
    fn the_frame_is_titled_for_the_bench() {
        let frame = AccentFrame::open().expect("frame opens");
        let mut text = [0u16; 32];
        // SAFETY: the frame's window, and a buffer that lives for the call.
        let len = unsafe { GetWindowTextW(frame.handle().hwnd(), &mut text) } as usize;
        assert_eq!(String::from_utf16_lossy(&text[..len]), "Berth placement");
    }

    #[test]
    fn show_below_accepts_an_opacity() {
        let frame = AccentFrame::open().expect("frame opens");
        let style = FrameStyle::at_scale(CORAL, 1.0);
        for opacity in [0, 128, 255] {
            let shown = frame.show_below((0, 0, 40, 30), style, opacity, WindowHandle(0));
            assert!(shown.is_ok(), "opacity {opacity}: {shown:?}");
        }
    }

    #[test]
    fn a_fade_moves_the_frame_and_a_hidden_frame_shows_again() {
        let frame = AccentFrame::open().expect("frame opens");
        let style = FrameStyle::at_scale(CORAL, 1.0);
        let hwnd = frame.handle().hwnd();
        let rect_now = || {
            let mut rect = RECT::default();
            // SAFETY: the frame's window, and a rectangle that lives for the call.
            unsafe { GetWindowRect(hwnd, &mut rect) }.expect("window rect");
            crate::monitors::rect_tuple(&rect)
        };
        frame
            .show_below((0, 0, 40, 30), style, 0, WindowHandle(0))
            .expect("first show");
        frame
            .show_below((5, 6, 40, 30), style, 128, WindowHandle(0))
            .expect("blend alone");
        assert_eq!(rect_now(), (5, 6, 40, 30));
        crate::hide(frame.handle());
        frame
            .show_below((7, 8, 40, 30), style, 255, WindowHandle(0))
            .expect("pixels again");
        assert_eq!(rect_now(), (7, 8, 40, 30));
        // SAFETY: a handle query on the frame's window.
        assert!(unsafe { IsWindowVisible(hwnd) }.as_bool());
    }
}
