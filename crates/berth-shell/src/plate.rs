//! The plate: an empty native window that carries Windows' acrylic behind a smaller
//! surface drawn in another window, such as the dock's shell inside its larger,
//! transparent window (DWM blurs a whole window rectangle, ADR 0004).
//!
//! The plate is built like the tile and bar windows whose acrylic works (tao 0.38, a
//! transparent undecorated window): a captioned window (`WS_CAPTION | WS_SYSMENU`) whose
//! frame is answered away in `WM_NCCALCSIZE`, so the client area is the whole window, and
//! whose surface DWM composes with per-pixel alpha (blur behind an empty region), black
//! being see-through. A captionless `WS_POPUP` plate wore its acrylic flat, as DWM's
//! inactive fallback colour (fix wave A, glass fix).
//!
//! It takes no click and no focus: `WS_EX_NOACTIVATE` (no activation, and no taskbar
//! button), `WS_EX_TRANSPARENT`, and `HTTRANSPARENT` to every hit test. Its title,
//! [`TITLE`], lets the bench find it. Which glass it wears ([`crate::set_glass`]'s
//! acrylic, or on the bench [`crate::set_accent`]'s accent) and where it stands are its
//! caller's business; it never uses `SetWindowRgn`.

use std::cell::RefCell;
use std::collections::HashMap;
use std::io;
use std::marker::PhantomData;

use windows::core::{w, BOOL};
use windows::Win32::Foundation::{
    ERROR_CLASS_ALREADY_EXISTS, HANDLE, HINSTANCE, HWND, LPARAM, LRESULT, POINT, WPARAM,
};
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_TRANSITIONS_FORCEDISABLED, DWMWA_WINDOW_CORNER_PREFERENCE,
    DWMWCP_DONOTROUND,
};
use windows::Win32::Graphics::Gdi::{GetStockObject, BLACK_BRUSH, HBRUSH};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetWindow, RegisterClassW, SetPropW,
    SetWindowPos, GW_OWNER, HTTRANSPARENT, HWND_NOTOPMOST, MA_NOACTIVATE, MINMAXINFO,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_SHOWWINDOW, WINDOWPOS, WINDOW_EX_STYLE, WINDOW_STYLE,
    WM_GETMINMAXINFO, WM_MOUSEACTIVATE, WM_NCCALCSIZE, WM_NCHITTEST, WM_WINDOWPOSCHANGING,
    WNDCLASSW, WS_CAPTION, WS_CLIPSIBLINGS, WS_EX_NOACTIVATE, WS_EX_TOPMOST, WS_EX_TRANSPARENT,
    WS_SYSMENU,
};

mod blur;
mod slide;

use crate::appbar::pinned_origin;
use crate::WindowHandle;

thread_local! {
    /// The origin each open plate of this thread was last placed on, by window handle.
    static ORIGINS: RefCell<HashMap<isize, (i32, i32)>> = RefCell::default();
}

/// The plate's window title, as the bench's window lister shows it.
pub const TITLE: &str = "Berth plate";

/// The plate's styles: those tao gives an undecorated, unfocusable, topmost window
/// (`to_window_styles` in tao 0.38), plus `WS_EX_TRANSPARENT`. DWM draws a system
/// backdrop as acrylic only while the window's frame is active, and a captionless popup
/// wore it as the flat fallback on the bench: the caption gives `WM_NCACTIVATE` a frame
/// to keep active, as on the tiles.
/// Sources: <https://learn.microsoft.com/windows/win32/api/dwmapi/ne-dwmapi-dwm_systembackdrop_type>,
/// <https://learn.microsoft.com/windows/win32/winmsg/wm-ncactivate>
fn styles() -> (WINDOW_STYLE, WINDOW_EX_STYLE) {
    (
        WS_CAPTION | WS_SYSMENU | WS_CLIPSIBLINGS,
        WS_EX_NOACTIVATE | WS_EX_TRANSPARENT | WS_EX_TOPMOST,
    )
}

/// An open plate; dropping it destroys its window. Main thread of the window only.
#[derive(Debug)]
pub struct Plate {
    handle: WindowHandle,
    /// Keeps the plate on the thread that made it, whose window procedure reads the
    /// origin [`Plate::place_below`] records there: not `Send`, not `Sync`.
    _thread: PhantomData<*const ()>,
}

impl Plate {
    /// Opens a hidden plate, owned by the owner of `beside`, so that it lives and dies
    /// with the same owner as the window it stands behind. It is topmost, like the
    /// windows of the bars and the dock: [`Plate::place_below`] can then slip it just
    /// under one of them.
    ///
    /// # Errors
    ///
    /// When the window class cannot be registered or the window cannot be created.
    pub fn open(beside: WindowHandle) -> io::Result<Plate> {
        let class = w!("BerthPlate");
        // SAFETY: static strings; `wc` lives across RegisterClassW, and `plate_proc`
        // matches WNDPROC for the program's lifetime. `GetWindow` takes a handle; a stale
        // `beside` only gives no owner.
        unsafe {
            let instance = HINSTANCE(GetModuleHandleW(None)?.0);
            let wc = WNDCLASSW {
                lpfnWndProc: Some(plate_proc),
                hInstance: instance,
                hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0),
                lpszClassName: class,
                ..Default::default()
            };
            if RegisterClassW(&wc) == 0 {
                let error = io::Error::last_os_error();
                if error.raw_os_error() != Some(ERROR_CLASS_ALREADY_EXISTS.0 as i32) {
                    return Err(error);
                }
            }
            let owner = GetWindow(beside.hwnd(), GW_OWNER).ok();
            let (style, ex_style) = styles();
            let hwnd = CreateWindowExW(
                ex_style,
                class,
                w!("Berth plate"),
                style,
                0,
                0,
                0,
                0,
                owner,
                None,
                Some(instance),
                None,
            )?;
            let plate = Plate {
                handle: WindowHandle(hwnd.0 as isize),
                _thread: PhantomData,
            };
            // Blur behind an empty region makes DWM compose the window with per-pixel
            // alpha and blur nothing itself: the black background is see-through, and the
            // system backdrop shows. tao does the same for a transparent window.
            // Source: <https://learn.microsoft.com/windows/win32/api/dwmapi/nf-dwmapi-dwmenableblurbehindwindow>
            blur::blur_behind(hwnd)?;
            Ok(plate)
        }
    }

    /// The plate's window, for [`crate::set_glass`] and [`crate::hide`].
    pub fn handle(&self) -> WindowHandle {
        self.handle
    }

    /// Shows the plate on `rect` (x, y, width, height in physical pixels), just under
    /// `above` in the z-order, without activating it.
    ///
    /// From then on the plate keeps that origin through every other move, as an app bar
    /// window placed with `AppBar::place` does: a plate standing in a strip that an app
    /// bar reserves again is moved out of it by Windows (second integrated bench, after an
    /// Explorer restart: the dock's plate went from y = 2075 to 2002, right above the
    /// strip). Call it on the plate's thread, where its window procedure reads the origin.
    pub fn place_below(&self, rect: (i32, i32, i32, i32), above: WindowHandle) {
        let (x, y, w, h) = rect;
        // A thread past its thread-locals keeps the plate unpinned rather than aborting.
        let _ = ORIGINS.try_with(|origins| origins.borrow_mut().insert(self.handle.0, (x, y)));
        // SAFETY: integers and handles only; a stale handle makes the call fail.
        let _ = unsafe {
            SetWindowPos(
                self.handle.hwnd(),
                Some(above.hwnd()),
                x,
                y,
                w,
                h,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            )
        };
    }
}

impl Plate {
    /// Has DWM show and hide the plate without its opening and closing animations, which a
    /// captioned window gets, and with square corners: the picture has its own.
    /// Source: <https://learn.microsoft.com/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute>
    pub(crate) fn appear_at_once(&self) {
        let still = BOOL::from(true);
        let corners = DWMWCP_DONOTROUND;
        // SAFETY: the plate's own window; each value lives for its call, with its own size.
        // A refusal leaves Windows' look, which harms nothing.
        unsafe {
            let _ = DwmSetWindowAttribute(
                self.handle.hwnd(),
                DWMWA_TRANSITIONS_FORCEDISABLED,
                (&raw const still).cast(),
                std::mem::size_of_val(&still) as u32,
            );
            let _ = DwmSetWindowAttribute(
                self.handle.hwnd(),
                DWMWA_WINDOW_CORNER_PREFERENCE,
                (&raw const corners).cast(),
                std::mem::size_of_val(&corners) as u32,
            );
        }
    }

    /// Shows the plate on `rect` (x, y, width, height in physical pixels) over every window
    /// that is not topmost, and under those that are, without activating it. For a plate
    /// without an owner only: leaving the topmost band takes the owner out of it too.
    /// Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-setwindowpos>
    ///
    /// The plate may cover a whole screen: it tells the shell first that it is no
    /// fullscreen window, or the taskbar and the bars would step aside for it.
    /// Source: <https://learn.microsoft.com/windows/win32/api/shobjidl_core/nf-shobjidl_core-itaskbarlist2-markfullscreenwindow>
    pub fn show_over_windows(&self, rect: (i32, i32, i32, i32)) {
        let (x, y, w, h) = rect;
        let _ = ORIGINS.try_with(|origins| origins.borrow_mut().insert(self.handle.0, (x, y)));
        // SAFETY: the plate's own window, a static name and a value that is no pointer.
        unsafe {
            let _ = SetPropW(
                self.handle.hwnd(),
                w!("NonRudeHWND"),
                Some(HANDLE(std::ptr::without_provenance_mut(1))),
            );
            let _ = SetWindowPos(
                self.handle.hwnd(),
                Some(HWND_NOTOPMOST),
                x,
                y,
                w,
                h,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
    }
}

impl Drop for Plate {
    fn drop(&mut self) {
        let _ = ORIGINS.try_with(|origins| origins.borrow_mut().remove(&self.handle.0));
        // SAFETY: the plate's own window, destroyed once.
        let _ = unsafe { DestroyWindow(self.handle.hwnd()) };
    }
}

/// Lets every click through to what lies under the plate, never activates it, keeps it on
/// the origin [`Plate::place_below`] gave it, and lets it be as small as asked.
unsafe extern "system" fn plate_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        // Returning 0 keeps the client rectangle equal to the window's: the caption frame
        // that `styles` asks for is never drawn.
        // Source: <https://learn.microsoft.com/windows/win32/dwm/customframe#removing-the-standard-frame>
        WM_NCCALCSIZE => LRESULT(0),
        WM_NCHITTEST => LRESULT(HTTRANSPARENT as isize),
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        // Windows holds a captioned window to a minimum size (`SM_CXMINTRACK`, 136 px at
        // 100 %), even when a program sizes it: a dock of one or two icons is narrower, and
        // its glass stuck out on the right of the shell.
        // Source: <https://learn.microsoft.com/windows/win32/winmsg/wm-getminmaxinfo>
        WM_GETMINMAXINFO => {
            // SAFETY: the default procedure of the same window, with the same arguments; for
            // this message `lParam` points to a MINMAXINFO the procedure may edit.
            unsafe {
                let result = DefWindowProcW(hwnd, msg, wparam, lparam);
                (*(lparam.0 as *mut MINMAXINFO)).ptMinTrackSize = POINT::default();
                result
            }
        }
        WM_WINDOWPOSCHANGING => {
            // SAFETY: for this message `lParam` points to the WINDOWPOS of the coming
            // change, which the procedure may edit.
            // Source: <https://learn.microsoft.com/windows/win32/winmsg/wm-windowposchanging>
            let pos = unsafe { &mut *(lparam.0 as *mut WINDOWPOS) };
            let moves = !pos.flags.contains(SWP_NOMOVE);
            // `try_with`: a panic here, in a window procedure, would abort the process.
            let placed = ORIGINS
                .try_with(|origins| origins.borrow().get(&(hwnd.0 as isize)).copied())
                .ok()
                .flatten();
            if let Some((x, y)) = pinned_origin(moves, placed) {
                (pos.x, pos.y) = (x, y);
            }
            // SAFETY: the default procedure of the same window, with the same arguments.
            unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }
        // SAFETY: the default procedure of the same window, with the same arguments.
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Foundation::RECT;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetClientRect, GetWindowLongPtrW, GetWindowRect, GetWindowTextW, IsWindow, GWL_EXSTYLE,
        GWL_STYLE, SWP_NOZORDER, WS_POPUP,
    };

    #[test]
    fn a_plate_takes_no_click_and_no_focus_and_goes_with_its_drop() {
        let plate = Plate::open(WindowHandle(0)).expect("plate");
        let hwnd = plate.handle().hwnd();
        // SAFETY: the plate's window is alive until the drop below.
        let style = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) } as u32;
        for flag in [WS_EX_NOACTIVATE, WS_EX_TRANSPARENT] {
            assert_eq!(style & flag.0, flag.0);
        }
        drop(plate);
        // SAFETY: a handle query; the window is gone.
        assert!(!unsafe { IsWindow(Some(hwnd)) }.as_bool());
    }

    #[test]
    fn a_plate_is_captioned_like_a_tile_and_all_client() {
        let plate = Plate::open(WindowHandle(0)).expect("plate");
        let hwnd = plate.handle().hwnd();
        // SAFETY: the plate's window is alive for the whole test.
        let style = unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) } as u32;
        assert_eq!(style & WS_CAPTION.0, WS_CAPTION.0);
        assert_eq!(style & WS_POPUP.0, 0);
        plate.place_below((10, 20, 200, 60), WindowHandle(0));
        let (mut window, mut client) = (RECT::default(), RECT::default());
        // SAFETY: the plate's window, and rectangles that live for the calls.
        unsafe {
            GetWindowRect(hwnd, &mut window).expect("window rect");
            GetClientRect(hwnd, &mut client).expect("client rect");
        }
        assert_eq!(
            (client.right, client.bottom),
            (window.right - window.left, window.bottom - window.top)
        );
    }

    #[test]
    fn a_plate_keeps_the_origin_it_was_placed_on() {
        let plate = Plate::open(WindowHandle(0)).expect("plate");
        // The dock's plate at rest on the bench: on the top of the dock strip.
        plate.place_below((1674, 2075, 492, 73), WindowHandle(0));
        // What Windows did once Explorer restarted and the strip was reserved again
        // (second integrated bench): it moved the plate up out of the strip.
        crate::desktop_layer::set_window_pos(
            plate.handle(),
            None,
            (1674, 2002, 492, 73),
            SWP_NOACTIVATE | SWP_NOZORDER,
        );
        let mut rect = RECT::default();
        // SAFETY: the plate's window, and a rectangle that lives for the call.
        unsafe { GetWindowRect(plate.handle().hwnd(), &mut rect) }.expect("window rect");
        assert_eq!(crate::monitors::rect_tuple(&rect), (1674, 2075, 492, 73));
        // Berth's own place still moves it.
        plate.place_below((1700, 2075, 440, 73), WindowHandle(0));
        // SAFETY: as above.
        unsafe { GetWindowRect(plate.handle().hwnd(), &mut rect) }.expect("window rect");
        assert_eq!(crate::monitors::rect_tuple(&rect), (1700, 2075, 440, 73));
    }

    #[test]
    fn a_plate_is_as_small_as_asked() {
        let plate = Plate::open(WindowHandle(0)).expect("plate");
        // A dock of one pinned app and one open one at 100 %, then smaller than Windows'
        // minimum both ways (136 x 39).
        for rect in [(40, 100, 112, 58), (40, 100, 60, 30)] {
            plate.place_below(rect, WindowHandle(0));
            let mut window = RECT::default();
            // SAFETY: the plate's window, and a rectangle that lives for the call.
            unsafe { GetWindowRect(plate.handle().hwnd(), &mut window) }.expect("window rect");
            assert_eq!(crate::monitors::rect_tuple(&window), rect);
        }
    }

    #[test]
    fn a_plate_is_titled_for_the_bench() {
        let plate = Plate::open(WindowHandle(0)).expect("plate");
        let mut text = [0u16; 32];
        // SAFETY: the plate's window, and a buffer that lives for the call.
        let len = unsafe { GetWindowTextW(plate.handle().hwnd(), &mut text) } as usize;
        assert_eq!(String::from_utf16_lossy(&text[..len]), TITLE);
    }
}
