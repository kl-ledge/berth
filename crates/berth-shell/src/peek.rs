//! A window shown at its real size and place without touching it: its live DWM picture
//! ([`Thumbnail`]), drawn in an empty native window ([`Plate`]) laid over the others.
//!
//! The source is never moved, restored, raised or activated, and its pixels are never read.
//! When a peek opens and goes is its caller's business (ADR 0022).

use std::io;

use berth_core::dock::{picture_rect, reopened_rect};
use berth_core::layout::Rect;

use crate::window_place::{resting_place, RestingPlace};
use crate::{Plate, Thumbnail, WindowHandle};

type Px = (i32, i32, i32, i32);

/// The picture of one window over the others; dropping it removes it. Main thread only.
#[derive(Debug)]
pub struct Peek {
    /// Before the plate it is drawn in, so that it is unregistered first.
    picture: Thumbnail,
    plate: Plate,
    /// Where the plate stands on the screen.
    at: Px,
    /// Where the picture goes in the plate, whose edges cut what exceeds.
    inside: Px,
}

impl Peek {
    /// Prepares the picture of `source` where that window stands, or would reopen when it
    /// is minimized. Nothing shows until [`Peek::draw`].
    ///
    /// # Errors
    ///
    /// When `source` is gone, DWM refuses or has no picture of it (a window of a more
    /// privileged process), or the plate cannot be created.
    pub fn open(source: WindowHandle) -> io::Result<Peek> {
        let place = resting_place(source).ok_or_else(|| io::Error::other("no place"))?;
        // No owner: a window that leaves the topmost band takes its owner along.
        let plate = Plate::open(WindowHandle(0))?;
        plate.appear_at_once();
        let picture = Thumbnail::register(plate.handle(), source)?;
        let size = picture
            .source_size()
            .ok_or_else(|| io::Error::other("no picture"))?;
        let (at, inside) = layout(&place, size).ok_or_else(|| io::Error::other("off screen"))?;
        Ok(Peek {
            picture,
            plate,
            at,
            inside,
        })
    }

    /// Draws the picture at `opacity` (255 is opaque), and shows the plate over every
    /// window that is not topmost: under Berth's docks, bars and panels, which are.
    ///
    /// # Errors
    ///
    /// When the source is gone.
    pub fn draw(&self, opacity: u8) -> io::Result<()> {
        self.picture.show_at(self.inside, opacity)?;
        self.plate.show_over_windows(self.at);
        Ok(())
    }
}

/// Where the plate stands, and where the picture of size `source` goes inside it. A
/// maximized window spills over the edges of its screen: its plate stops at the work area,
/// and never reaches the next screen. `None` when nothing is left to show.
fn layout(place: &RestingPlace, source: (i32, i32)) -> Option<(Px, Px)> {
    let rect = |(x, y, w, h): Px| Rect { x, y, w, h };
    let picture = if place.minimized && !place.maximized {
        reopened_rect(rect(place.rect), source, rect(place.work))
    } else {
        picture_rect(rect(place.rect), source, place.maximized)
    };
    let (mut left, mut top) = (picture.x, picture.y);
    let (mut right, mut bottom) = (picture.x + picture.w, picture.y + picture.h);
    if place.maximized {
        let (wx, wy, ww, wh) = place.work;
        (left, top) = (left.max(wx), top.max(wy));
        (right, bottom) = (right.min(wx + ww), bottom.min(wy + wh));
    }
    (right > left && bottom > top).then_some((
        (left, top, right - left, bottom - top),
        (picture.x - left, picture.y - top, picture.w, picture.h),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desktop_layer::tests::{destroy, test_window};
    use crate::{foreground_window, show};
    use windows::Win32::Foundation::RECT;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, GetWindowRect, IsWindow, GWL_EXSTYLE, WS_EX_NOACTIVATE, WS_EX_TOPMOST,
    };

    #[test]
    fn a_peek_covers_its_source_under_the_topmost_windows_and_goes_with_its_drop() {
        let source = test_window(WS_EX_NOACTIVATE.0, (40, 60, 300, 200));
        show(source);
        let before = foreground_window();
        let peek = Peek::open(source).expect("peek");
        peek.draw(255).expect("draw");
        let hwnd = peek.plate.handle().hwnd();
        let mut rect = RECT::default();
        // SAFETY: the plate is alive until the drop below; `rect` lives for the call.
        let style = unsafe {
            GetWindowRect(hwnd, &mut rect).expect("rect");
            GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32
        };
        assert_eq!(crate::monitors::rect_tuple(&rect), (40, 60, 300, 200));
        assert_eq!(style & WS_EX_TOPMOST.0, 0);
        assert_ne!(style & WS_EX_NOACTIVATE.0, 0);
        assert_ne!(foreground_window(), Some(peek.plate.handle()));
        assert_eq!(foreground_window(), before);
        drop(peek);
        // SAFETY: a handle query; the window is gone.
        assert!(!unsafe { IsWindow(Some(hwnd)) }.as_bool());
        destroy(source);
    }

    #[test]
    fn a_stale_source_is_refused() {
        assert!(Peek::open(WindowHandle(0)).is_err());
    }

    fn place(rect: Px, maximized: bool) -> RestingPlace {
        RestingPlace {
            rect,
            maximized,
            minimized: false,
            work: (0, 40, 1920, 1040),
        }
    }

    #[test]
    fn a_maximized_window_is_cut_at_its_work_area() {
        let place = place((-8, 32, 1936, 1056), true);
        assert_eq!(
            layout(&place, (1936, 1056)),
            Some(((0, 40, 1920, 1040), (-8, -8, 1936, 1056)))
        );
    }

    #[test]
    fn another_window_may_cross_the_edges_of_its_screen() {
        let place = place((1800, 100, 400, 300), false);
        assert_eq!(
            layout(&place, (400, 300)),
            Some(((1800, 100, 400, 300), (0, 0, 400, 300)))
        );
    }
}
