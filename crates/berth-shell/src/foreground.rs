//! Classification of the foreground window: desktop, ours, or covering a whole monitor.
//!
//! Reads the window's state only; delivering the result is [`crate::EventListener`]'s job.

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{GetClassNameW, GetWindowThreadProcessId};

use crate::fullscreen::{covered_monitor, is_desktop_class, log_cover};
use crate::{ShellEvent, WindowHandle};

/// Describes the window that just came to the foreground.
///
/// Berth's own windows never count as fullscreen: they are not what the bars make way for.
pub(crate) fn foreground_event(window: HWND) -> ShellEvent {
    let mut class = [0u16; 256];
    let mut pid = 0u32;
    // SAFETY: `class` and `pid` are valid out-buffers; a stale handle only makes the
    // calls return 0.
    let len = unsafe {
        GetWindowThreadProcessId(window, Some(&mut pid));
        GetClassNameW(window, &mut class)
    };
    let class = String::from_utf16_lossy(&class[..len.max(0) as usize]);
    let desktop = is_desktop_class(&class);
    let own = pid == std::process::id();
    let fullscreen_on = if desktop || own {
        None
    } else {
        covered_monitor(window)
    };
    if let Some(monitor) = &fullscreen_on {
        log_cover(window, monitor);
    }
    ShellEvent::ForegroundChanged {
        window: WindowHandle(window.0 as isize),
        desktop,
        own,
        fullscreen_on,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn foreground_event_carries_the_window() {
        // Pure decoding of a never-shown window: the real foreground is not touched. A live
        // switch of the foreground is a bench scenario (see the probe's events mode).
        let window = crate::desktop_layer::tests::test_window(0, (0, 0, 10, 10));
        let event = foreground_event(window.hwnd());
        crate::desktop_layer::tests::destroy(window);
        assert!(matches!(
            event,
            ShellEvent::ForegroundChanged { window: w, .. } if w == window
        ));
    }
}
