//! A live picture of one window, drawn by DWM inside another: the dock's window previews.
//!
//! DWM composes the picture itself, from the source window's own surface, so this crate
//! never reads the source's pixels. It registers, sizes and unregisters; which windows to
//! show, where, and when is its caller's business.

use std::io;

use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Dwm::{
    DwmQueryThumbnailSourceSize, DwmRegisterThumbnail, DwmUnregisterThumbnail,
    DwmUpdateThumbnailProperties, DWM_THUMBNAIL_PROPERTIES, DWM_TNP_OPACITY,
    DWM_TNP_RECTDESTINATION, DWM_TNP_SOURCECLIENTAREAONLY, DWM_TNP_VISIBLE,
};

use crate::WindowHandle;

/// A live picture of one window, drawn by DWM in another; dropping it removes it.
#[derive(Debug)]
pub struct Thumbnail {
    id: isize,
}

impl Thumbnail {
    /// Registers a thumbnail of `source` that DWM will draw inside `destination`. Nothing is
    /// drawn until [`Thumbnail::show`].
    ///
    /// The relationship lasts until the thumbnail is dropped, or until either window is
    /// destroyed. Create it and drop it on the thread that owns `destination`: DWM ties the
    /// thumbnail to that window, and the app does both there.
    /// Source: <https://learn.microsoft.com/windows/win32/api/dwmapi/nf-dwmapi-dwmregisterthumbnail>
    ///
    /// # Errors
    ///
    /// When either window is gone, or DWM refuses the pair (a window of a more privileged
    /// process, or the same window on both sides).
    pub fn register(destination: WindowHandle, source: WindowHandle) -> io::Result<Thumbnail> {
        // SAFETY: two window handles and an out value DWM fills; a stale handle makes the
        // call fail, and a handle that now names another window only draws that one.
        let id = unsafe { DwmRegisterThumbnail(destination.hwnd(), source.hwnd()) }
            .map_err(io::Error::from)?;
        Ok(Thumbnail { id })
    }

    /// Width and height in physical px; `None` when DWM has none, or either is 0.
    ///
    /// DWM measures the whole window, frame and title bar included. A window minimized one
    /// second earlier kept its size and its picture in the trial of ADR 0016; one minimized
    /// for long was not measured.
    /// Source: <https://learn.microsoft.com/windows/win32/api/dwmapi/nf-dwmapi-dwmquerythumbnailsourcesize>
    pub fn source_size(&self) -> Option<(i32, i32)> {
        // SAFETY: the id this value registered and has not yet unregistered; DWM fills the
        // SIZE it returns.
        let size = unsafe { DwmQueryThumbnailSourceSize(self.id) }.ok()?;
        (size.cx > 0 && size.cy > 0).then_some((size.cx, size.cy))
    }

    /// Draws it on `rect` (x, y, width, height), physical px from the destination's client
    /// origin.
    ///
    /// The whole source window is drawn, its frame included (`fSourceClientAreaOnly` is
    /// off), stretched to `rect`: DWM does not keep the source's aspect ratio, so the caller
    /// does. `rect` must have a width and a height above 0. Calling it again moves or
    /// resizes the picture.
    /// Source: <https://learn.microsoft.com/windows/win32/api/dwmapi/nf-dwmapi-dwmupdatethumbnailproperties>,
    /// <https://learn.microsoft.com/windows/win32/api/dwmapi/ns-dwmapi-dwm_thumbnail_properties>
    ///
    /// # Errors
    ///
    /// When the destination or the source is gone.
    pub fn show(&self, rect: (i32, i32, i32, i32)) -> io::Result<()> {
        self.show_at(rect, 255)
    }

    /// Draws it as [`Thumbnail::show`] does, at `opacity`: 0 is see-through, 255 opaque.
    ///
    /// # Errors
    ///
    /// When the destination or the source is gone.
    pub fn show_at(&self, rect: (i32, i32, i32, i32), opacity: u8) -> io::Result<()> {
        let (x, y, width, height) = rect;
        let properties = DWM_THUMBNAIL_PROPERTIES {
            dwFlags: DWM_TNP_RECTDESTINATION
                | DWM_TNP_OPACITY
                | DWM_TNP_VISIBLE
                | DWM_TNP_SOURCECLIENTAREAONLY,
            opacity,
            rcDestination: RECT {
                left: x,
                top: y,
                right: x + width,
                bottom: y + height,
            },
            fVisible: true.into(),
            fSourceClientAreaOnly: false.into(),
            ..Default::default()
        };
        // SAFETY: the id this value registered; `properties` lives for the call.
        unsafe { DwmUpdateThumbnailProperties(self.id, &properties) }.map_err(io::Error::from)
    }
}

impl Drop for Thumbnail {
    fn drop(&mut self) {
        // SAFETY: the id this value registered, unregistered once; it fails harmlessly when
        // a destroyed window already took it away.
        // Source: <https://learn.microsoft.com/windows/win32/api/dwmapi/nf-dwmapi-dwmunregisterthumbnail>
        let _ = unsafe { DwmUnregisterThumbnail(self.id) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Plate;

    #[test]
    fn a_shown_plate_gives_a_thumbnail_of_its_size() {
        let source = Plate::open(WindowHandle(0)).expect("source");
        let destination = Plate::open(WindowHandle(0)).expect("destination");
        source.place_below((40, 100, 200, 60), destination.handle());
        let thumbnail =
            Thumbnail::register(destination.handle(), source.handle()).expect("register");
        assert_eq!(thumbnail.source_size(), Some((200, 60)));
        thumbnail.show((0, 0, 100, 30)).expect("show");
    }

    #[test]
    fn a_stale_source_is_refused() {
        let destination = Plate::open(WindowHandle(0)).expect("destination");
        assert!(Thumbnail::register(destination.handle(), WindowHandle(0)).is_err());
    }
}
