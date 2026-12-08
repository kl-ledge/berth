//! Moving the plate together with the window it stands under, in one batch, so that
//! neither is drawn a frame ahead of the other (the dock's slide, ADR 0012).

use windows::Win32::UI::WindowsAndMessaging::{
    BeginDeferWindowPos, DeferWindowPos, EndDeferWindowPos, SWP_NOACTIVATE, SWP_NOZORDER,
    SWP_SHOWWINDOW,
};

use super::{Plate, ORIGINS};
use crate::WindowHandle;

impl Plate {
    /// Moves `above` to `above_rect` and the plate to `rect` (x, y, width, height in
    /// physical pixels) at once, the plate shown just under `above`, neither activated. The
    /// plate keeps its new origin as [`Plate::place_below`] would.
    ///
    /// `DeferWindowPos` applies every move of the batch in one screen update, which is
    /// what keeps the glass glued to the shell while both slide. When the batch cannot be
    /// built, each window is moved on its own.
    /// Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-deferwindowpos>
    ///
    /// Call it on the plate's thread, where its window procedure reads the origin.
    pub fn move_with(
        &self,
        rect: (i32, i32, i32, i32),
        above: WindowHandle,
        above_rect: (i32, i32, i32, i32),
    ) {
        let (x, y, w, h) = rect;
        let (ax, ay, aw, ah) = above_rect;
        let _ = ORIGINS.try_with(|origins| origins.borrow_mut().insert(self.handle.0, (x, y)));
        // SAFETY: integers and handles only; a stale handle makes a call fail, and a batch
        // that failed is consumed by the failing call, never ended twice.
        let batched = unsafe {
            BeginDeferWindowPos(2)
                .and_then(|batch| {
                    DeferWindowPos(
                        batch,
                        above.hwnd(),
                        None,
                        ax,
                        ay,
                        aw,
                        ah,
                        SWP_NOACTIVATE | SWP_NOZORDER,
                    )
                })
                .and_then(|batch| {
                    DeferWindowPos(
                        batch,
                        self.handle.hwnd(),
                        Some(above.hwnd()),
                        x,
                        y,
                        w,
                        h,
                        SWP_NOACTIVATE | SWP_SHOWWINDOW,
                    )
                })
                .and_then(|batch| EndDeferWindowPos(batch))
        };
        if batched.is_err() {
            crate::place(above, above_rect);
            self.place_below(rect, above);
        }
    }
}

#[cfg(test)]
mod tests {
    use windows::Win32::Foundation::RECT;
    use windows::Win32::UI::WindowsAndMessaging::{GetWindow, GetWindowRect, GW_HWNDNEXT};

    use super::*;

    fn rect_of(window: WindowHandle) -> (i32, i32, i32, i32) {
        let mut rect = RECT::default();
        // SAFETY: a live window, and a rectangle that lives for the call.
        unsafe { GetWindowRect(window.hwnd(), &mut rect) }.expect("window rect");
        (
            rect.left,
            rect.top,
            rect.right - rect.left,
            rect.bottom - rect.top,
        )
    }

    #[test]
    fn the_plate_and_its_window_move_together_and_stay_stacked() {
        // A second plate stands in for the dock window: any top-level window will do.
        let dock = Plate::open(WindowHandle(0)).expect("dock stand-in");
        let plate = Plate::open(WindowHandle(0)).expect("plate");
        plate.place_below((40, 100, 200, 60), dock.handle());
        plate.move_with((40, 130, 200, 60), dock.handle(), (0, 80, 300, 120));
        assert_eq!(rect_of(dock.handle()), (0, 80, 300, 120));
        assert_eq!(rect_of(plate.handle()), (40, 130, 200, 60));
        // SAFETY: a z-order query on a live window.
        let below = unsafe { GetWindow(dock.handle().hwnd(), GW_HWNDNEXT) }.expect("next");
        assert_eq!(below, plate.handle().hwnd());
        // The new origin is pinned: a later move keeps it.
        crate::place(plate.handle(), (500, 500, 200, 60));
        assert_eq!(rect_of(plate.handle()), (40, 130, 200, 60));
    }
}
