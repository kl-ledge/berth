//! Classification of the foreground window: desktop, ours, or covering a whole monitor.
//!
//! Reads the window's state only; delivering the result is [`crate::EventListener`]'s job.

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS};
use windows::Win32::Graphics::Gdi::{MonitorFromWindow, MONITOR_DEFAULTTONULL};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetShellWindow, GetWindowRect, GetWindowThreadProcessId,
};

use crate::monitors::{monitor_for, rect_tuple};
use crate::{ShellEvent, WindowHandle};

/// Describes the window that just came to the foreground.
///
/// Berth's own windows never count as fullscreen: they are not what the bars make way for.
pub(crate) fn foreground_event(window: HWND) -> ShellEvent {
    let mut class = [0u16; 256];
    let mut pid = 0u32;
    // SAFETY: `class` and `pid` are valid out-buffers; a stale handle only makes the
    // calls return 0.
    let (len, shell) = unsafe {
        let len = GetClassNameW(window, &mut class);
        GetWindowThreadProcessId(window, Some(&mut pid));
        (len, GetShellWindow())
    };
    let class = String::from_utf16_lossy(&class[..len.max(0) as usize]);
    let desktop = is_desktop_class(&class);
    let own = pid == std::process::id();
    let fullscreen_on = if desktop || own || window == shell {
        None
    } else {
        fullscreen_monitor(window)
    };
    ShellEvent::ForegroundChanged {
        window: WindowHandle(window.0 as isize),
        desktop,
        own,
        fullscreen_on,
    }
}

/// Monitor entirely covered by `window`, judged on the visible frame.
///
/// The DWM frame excludes the invisible resize borders; GetWindowRect includes them, which
/// makes a maximized window look about 8 px larger than its work area.
/// Source: <https://learn.microsoft.com/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute>
fn fullscreen_monitor(window: HWND) -> Option<String> {
    let mut frame = RECT::default();
    // SAFETY: `frame` is a RECT and the size passed is its own.
    let measured = unsafe {
        DwmGetWindowAttribute(
            window,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            &mut frame as *mut RECT as *mut _,
            std::mem::size_of::<RECT>() as u32,
        )
        .or_else(|_| GetWindowRect(window, &mut frame))
    };
    measured.ok()?;
    // SAFETY: no pointer arguments; an unknown window yields a null handle.
    let handle = unsafe { MonitorFromWindow(window, MONITOR_DEFAULTTONULL) };
    if handle.is_invalid() {
        return None;
    }
    let monitor = monitor_for(handle)?;
    covers(rect_tuple(&frame), monitor.bounds).then_some(monitor.id)
}

/// Whether a window class is the desktop's: `Progman`, or `WorkerW` once Win+D or a
/// wallpaper engine has spawned it.
fn is_desktop_class(class: &str) -> bool {
    matches!(class, "Progman" | "WorkerW")
}

/// Whether `window` covers all of `bounds`; both are (x, y, width, height).
fn covers(window: (i32, i32, i32, i32), bounds: (i32, i32, i32, i32)) -> bool {
    let (wx, wy, ww, wh) = window;
    let (bx, by, bw, bh) = bounds;
    wx <= bx && wy <= by && wx + ww >= bx + bw && wy + wh >= by + bh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_classes_are_progman_and_workerw() {
        assert!(is_desktop_class("Progman"));
        assert!(is_desktop_class("WorkerW"));
        assert!(!is_desktop_class("Chrome_WidgetWin_1"));
    }

    #[test]
    fn own_window_covering_a_monitor_is_not_reported_fullscreen() {
        use windows::core::w;
        use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, WS_POPUP};

        crate::init_dpi_awareness();
        let primary = crate::monitors().into_iter().find(|m| m.primary).unwrap();
        let (x, y, width, height) = primary.bounds;
        // SAFETY: a never-shown popup of the system STATIC class, destroyed below on this
        // thread.
        let window = unsafe {
            CreateWindowExW(
                Default::default(),
                w!("STATIC"),
                w!("berth-shell test"),
                WS_POPUP,
                x,
                y,
                width,
                height,
                None,
                None,
                None,
                None,
            )
        }
        .expect("test window");
        let event = foreground_event(window);
        // SAFETY: created above on this thread.
        let _ = unsafe { DestroyWindow(window) };
        assert_eq!(
            event,
            ShellEvent::ForegroundChanged {
                window: WindowHandle(window.0 as isize),
                desktop: false,
                own: true,
                fullscreen_on: None
            }
        );
    }

    #[test]
    fn fullscreen_means_covering_the_whole_monitor() {
        let monitor = (0, 0, 3840, 2160);
        assert!(covers((0, 0, 3840, 2160), monitor));
        assert!(covers((-8, -8, 3856, 2176), monitor));
        assert!(!covers((0, 0, 3840, 2100), monitor));
        assert!(!covers((-2160, 0, 2160, 3840), monitor));
    }
}
