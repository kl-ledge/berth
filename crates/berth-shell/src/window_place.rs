//! Another application's window, for Berth's window placement: its geometry with the
//! visible frame, whether Berth may place it, restoring it from maximized, and moving it
//! without waiting for it.
//!
//! It decides no place: the rectangle comes from `berth-core::placement`, and when to
//! move is the app's business.

use std::thread;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromRect, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetShellWindow, GetWindowLongW, GetWindowPlacement, GetWindowRect, IsIconic, IsWindowVisible,
    IsZoomed, SetWindowPos, ShowWindowAsync, GWL_EXSTYLE, GWL_STYLE, SWP_ASYNCWINDOWPOS,
    SWP_NOACTIVATE, SWP_NOOWNERZORDER, SWP_NOZORDER, SW_RESTORE, WINDOWPLACEMENT,
    WPF_RESTORETOMAXIMIZED, WS_CAPTION, WS_EX_TOOLWINDOW, WS_THICKFRAME,
};

use crate::focus::is_own_window;
use crate::fullscreen::{class_name, covered_monitor, is_cloaked, is_shell_host};
use crate::log::log_line;
use crate::monitors::rect_tuple;
use crate::process::window_image_path;
use crate::window_actions::shell::is_shell_class;
use crate::WindowHandle;

/// Where a window is, as `(x, y, width, height)` rectangles in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowGeometry {
    /// The window's rectangle (`GetWindowRect`), invisible resize borders included: what
    /// `SetWindowPos` takes.
    pub window: (i32, i32, i32, i32),
    /// The frame the user sees (DWM's extended frame bounds), or `window` when DWM does
    /// not give it.
    pub frame: (i32, i32, i32, i32),
    /// Whether the window can be resized (`WS_THICKFRAME`).
    pub resizable: bool,
    /// Whether the window is maximized (`IsZoomed`).
    pub maximized: bool,
}

/// The geometry of `window`; `None` for a window that no longer exists.
pub fn window_geometry(window: WindowHandle) -> Option<WindowGeometry> {
    let hwnd = window.hwnd();
    let mut rect = RECT::default();
    // SAFETY: `rect` is a RECT owned by this frame; a stale handle makes the call fail.
    unsafe { GetWindowRect(hwnd, &mut rect) }.ok()?;
    // A top-level window's rectangle includes invisible resize borders; DWM's extended
    // frame bounds exclude them, and are what the user sees.
    // Source: <https://learn.microsoft.com/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute>
    // and <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-getwindowrect>
    let mut frame = RECT::default();
    // SAFETY: `frame` is a RECT and the size passed is its own.
    let framed = unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            &mut frame as *mut RECT as *mut _,
            std::mem::size_of::<RECT>() as u32,
        )
    };
    if framed.is_err() {
        frame = rect;
    }
    // SAFETY: both take a window handle by value; a stale handle yields 0 and FALSE.
    let (style, zoomed) = unsafe { (GetWindowLongW(hwnd, GWL_STYLE) as u32, IsZoomed(hwnd)) };
    Some(WindowGeometry {
        window: rect_tuple(&rect),
        frame: rect_tuple(&frame),
        resizable: style & WS_THICKFRAME.0 != 0,
        maximized: zoomed.as_bool(),
    })
}

/// The frame the user sees of `window` (as [`WindowGeometry::frame`]) when it is a window
/// that can sit on the dock: shown, neither minimized nor cloaked, and not the shell's
/// (the desktop, the taskbars, the shell window, Windows Search and the Start menu).
/// `None` otherwise, and for a window that no longer exists. Berth's own windows are not
/// told apart here: what they mean is the caller's business.
pub fn front_frame(window: WindowHandle) -> Option<(i32, i32, i32, i32)> {
    let hwnd = window.hwnd();
    // SAFETY: each call takes a window handle by value; a stale handle yields FALSE.
    let (shown, shell) = unsafe {
        (
            IsWindowVisible(hwnd).as_bool() && !IsIconic(hwnd).as_bool(),
            GetShellWindow(),
        )
    };
    if !shown
        || hwnd == shell
        || is_cloaked(hwnd)
        || is_shell_class(&class_name(hwnd))
        || window_image_path(window.0).is_some_and(|path| is_shell_host(&path))
    {
        return None;
    }
    window_geometry(window).map(|geometry| geometry.frame)
}

/// Where a window stands, or would reopen if it is minimized; rectangles are
/// `(x, y, width, height)` in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RestingPlace {
    /// The window's rectangle, invisible borders included; the work area for one that would
    /// reopen maximized, whose exact rectangle is not known before.
    pub rect: (i32, i32, i32, i32),
    /// Whether it is, or would reopen, maximized.
    pub maximized: bool,
    /// Whether it is minimized: `rect` is then what Windows remembers.
    pub minimized: bool,
    /// The work area of its screen.
    pub work: (i32, i32, i32, i32),
}

/// Where `window` stands, or would reopen; `None` for a window that no longer exists.
pub fn resting_place(window: WindowHandle) -> Option<RestingPlace> {
    let hwnd = window.hwnd();
    // SAFETY: a window handle by value; a stale handle answers false.
    let minimized = unsafe { IsIconic(hwnd) }.as_bool();
    if !minimized {
        let geometry = window_geometry(window)?;
        let (_, work) = screen_of(&tuple_rect(geometry.window))?;
        return Some(RestingPlace {
            rect: geometry.window,
            maximized: geometry.maximized,
            minimized,
            work,
        });
    }
    let mut placement = WINDOWPLACEMENT {
        length: std::mem::size_of::<WINDOWPLACEMENT>() as u32,
        ..Default::default()
    };
    // SAFETY: `placement` is owned by this frame and says its own size; a stale handle
    // makes the call fail.
    unsafe { GetWindowPlacement(hwnd, &mut placement) }.ok()?;
    let (bounds, work) = screen_of(&placement.rcNormalPosition)?;
    // SAFETY: reads a style by value.
    let tool = unsafe { GetWindowLongW(hwnd, GWL_EXSTYLE) } as u32 & WS_EX_TOOLWINDOW.0 != 0;
    let maximized = placement.flags.contains(WPF_RESTORETOMAXIMIZED);
    let normal = rect_tuple(&placement.rcNormalPosition);
    let rect = match (maximized, tool) {
        (true, _) => work,
        (false, true) => normal,
        (false, false) => from_workspace(normal, bounds, work),
    };
    Some(RestingPlace {
        rect,
        maximized,
        minimized,
        work,
    })
}

/// `(x, y, width, height)` in physical pixels.
type Px = (i32, i32, i32, i32);

/// `rect` on the screen, from workspace coordinates: `GetWindowPlacement` counts from the
/// work area's corner, except for a tool window. On a screen whose top a bar reserves, the
/// two differ by that bar.
/// Source: <https://learn.microsoft.com/windows/win32/api/winuser/ns-winuser-windowplacement>
fn from_workspace((x, y, w, h): Px, bounds: Px, work: Px) -> Px {
    (x + work.0 - bounds.0, y + work.1 - bounds.1, w, h)
}

/// The bounds and the work area of the screen `rect` is on, or of the nearest one.
fn screen_of(rect: &RECT) -> Option<(Px, Px)> {
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: `rect` and `info` live for the calls, and `info` says its own size.
    let read = unsafe {
        let monitor = MonitorFromRect(rect, MONITOR_DEFAULTTONEAREST);
        GetMonitorInfoW(monitor, &mut info)
    };
    read.as_bool()
        .then(|| (rect_tuple(&info.rcMonitor), rect_tuple(&info.rcWork)))
}

fn tuple_rect((x, y, w, h): Px) -> RECT {
    RECT {
        left: x,
        top: y,
        right: x + w,
        bottom: y + h,
    }
}

/// Whether Berth may place `window`, by keyboard or by mouse.
///
/// Never placed: Berth's own windows but `own`, the one the caller names (its settings
/// window behaves as an application's), the shell's (desktop, taskbars), a minimized,
/// hidden or cloaked window, a fullscreen window, and a window without a title bar
/// (`WS_CAPTION`). A window that no longer exists is not placeable either.
pub fn placeable(window: WindowHandle, own: Option<WindowHandle>) -> bool {
    let hwnd = window.hwnd();
    // SAFETY: each call takes a window handle by value; a stale handle yields FALSE or 0.
    let (shown, style) = unsafe {
        (
            IsWindowVisible(hwnd).as_bool() && !IsIconic(hwnd).as_bool(),
            GetWindowLongW(hwnd, GWL_STYLE) as u32,
        )
    };
    shown
        && has_caption(style)
        && (own == Some(window) || !is_own_window(window))
        && !is_shell_class(&class_name(hwnd))
        && !is_cloaked(hwnd)
        && covered_monitor(hwnd).is_none()
}

/// Whether `style` carries a whole title bar: `WS_CAPTION` is `WS_BORDER | WS_DLGFRAME`,
/// and a window with only one of the two has none.
/// Source: <https://learn.microsoft.com/windows/win32/winmsg/window-styles>
fn has_caption(style: u32) -> bool {
    style & WS_CAPTION.0 == WS_CAPTION.0
}

/// How often [`restore_and_wait`] looks whether the window is restored.
const RESTORE_POLL: Duration = Duration::from_millis(10);

/// Restores a maximized `window` and waits, at most `bound`, until it is restored;
/// returns whether it is no longer maximized.
///
/// A maximized window's invisible borders differ from its restored ones (9 px on every
/// side at 125 % against 8/0/8/8), and the restored ones cannot be read before it is
/// restored, so a placement first restores, then reads the geometry again.
///
/// The restore is posted to the window's thread (`ShowWindowAsync`, `SW_RESTORE`, which
/// activates the window); this thread then polls `IsZoomed` and `GetWindowRect` every
/// 10 ms, never sending the window a message, so a frozen application costs `bound` and
/// no more. It waits until the window is no longer maximized and its rectangle has left
/// the maximized one. The second condition is a defensive assumption, not measured at
/// the bench yet: no documentation says the window is moved by the time `IsZoomed`
/// answers false. When the restore cannot be posted, it returns `false` at once.
/// Sources: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-showwindowasync>,
/// <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-iszoomed>
///
/// Blocks for up to `bound`: never call it on the main thread.
pub fn restore_and_wait(window: WindowHandle, bound: Duration) -> bool {
    let hwnd = window.hwnd();
    let rect_now = || {
        let mut rect = RECT::default();
        // SAFETY: `rect` is a RECT owned by this frame; a stale handle makes the call fail.
        unsafe { GetWindowRect(hwnd, &mut rect) }
            .ok()
            .map(|()| rect_tuple(&rect))
    };
    // SAFETY: takes a window handle by value; a stale handle answers false.
    let zoomed = || unsafe { IsZoomed(hwnd) }.as_bool();
    let maximized_rect = rect_now();
    // SAFETY: takes a window handle by value; a stale handle makes the call fail.
    if !unsafe { ShowWindowAsync(hwnd, SW_RESTORE) }.as_bool() {
        log_line(&format!("place: cannot restore window {:#x}", window.0));
        return false;
    }
    let deadline = Instant::now() + bound;
    while Instant::now() < deadline {
        let rect = rect_now();
        // A window gone mid-wait has nothing left to wait for.
        if rect.is_none() || (!zoomed() && rect != maximized_rect) {
            break;
        }
        thread::sleep(RESTORE_POLL);
    }
    !zoomed()
}

/// Moves `window` to `outer`, its `(x, y, width, height)` rectangle as `SetWindowPos`
/// takes it (invisible borders included), first restoring it when `restore_first`.
///
/// Neither call waits for another thread's window: both requests are queued to that
/// window's thread, in this order, so a frozen application never blocks the caller. The
/// move keeps the window's place in the z-order and does not activate it; the restore
/// does: `SW_RESTORE` activates the window as it shows it, so with `restore_first` the
/// window comes to the front. A refusal is written to the run log and nothing else
/// happens.
/// Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-showwindow>
pub fn move_window(window: WindowHandle, outer: (i32, i32, i32, i32), restore_first: bool) {
    let hwnd = window.hwnd();
    // ShowWindowAsync posts the show request to the window's thread instead of waiting.
    // Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-showwindowasync>
    // SAFETY: takes a window handle by value; a stale handle makes the call fail.
    if restore_first && !unsafe { ShowWindowAsync(hwnd, SW_RESTORE) }.as_bool() {
        log_line(&format!("place: cannot restore window {:#x}", window.0));
    }
    let (x, y, width, height) = outer;
    // With SWP_ASYNCWINDOWPOS, a window of another input queue gets the request posted to
    // its thread, so a hung application does not block the caller.
    // Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-setwindowpos>
    // SAFETY: takes a window handle by value and touches no memory of ours.
    let moved = unsafe {
        SetWindowPos(
            hwnd,
            None,
            x,
            y,
            width,
            height,
            SWP_ASYNCWINDOWPOS | SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
        )
    };
    // User Interface Privilege Isolation keeps a process from driving the windows of a
    // higher integrity level (an application run as administrator); a posted request may
    // also be dropped silently, which nothing here can see.
    // Source: <https://learn.microsoft.com/previous-versions/dotnet/articles/bb625963(v=msdn.10)>
    if let Err(error) = moved {
        log_line(&format!(
            "place: cannot move window {:#x}: {error}",
            window.0
        ));
    }
}

#[cfg(test)]
mod tests;
