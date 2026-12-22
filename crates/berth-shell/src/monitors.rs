//! Monitor enumeration: bounds, work area, scale and a stable identifier per screen.
//!
//! Reads the current layout only; changes are reported by [`crate::EventListener`].
//! Every coordinate is in physical pixels, which requires the process to be
//! per-monitor DPI aware (see [`init_dpi_awareness`]).

use crate::{is_window, WindowHandle};
use windows::core::{BOOL, PCWSTR};
use windows::Win32::Foundation::{LPARAM, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayDevicesW, EnumDisplayMonitors, GetMonitorInfoW, MonitorFromPoint, MonitorFromWindow,
    DISPLAY_DEVICEW, DISPLAY_DEVICE_ACTIVE, HDC, HMONITOR, MONITORINFO, MONITORINFOEXW,
    MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::UI::HiDpi::{
    GetDpiForMonitor, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
    MDT_EFFECTIVE_DPI,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EDD_GET_DEVICE_INTERFACE_NAME, MONITORINFOF_PRIMARY,
};

/// One display as Windows reports it, in physical pixels.
#[derive(Debug, Clone, PartialEq)]
pub struct Monitor {
    /// Stable identifier: the monitor's device interface path, or the device name when
    /// Windows gives no interface path.
    pub id: String,
    /// GDI device name, such as `\\.\DISPLAY2`; it can change when screens are re-plugged.
    pub device: String,
    /// Whole screen as (x, y, width, height).
    pub bounds: (i32, i32, i32, i32),
    /// Screen minus reserved space (taskbar, app bars) as (x, y, width, height).
    pub work: (i32, i32, i32, i32),
    /// Effective scale: 1.0 at 96 DPI, 1.25 at 125 %.
    pub dpi_scale: f64,
    /// Whether this is the primary display.
    pub primary: bool,
}

/// The screen a window is on, by its raw `HMONITOR` value: cheap to read and to compare,
/// and good only for the current layout. [`screen_id`] gives the identifier to keep.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Screen(pub isize);

/// Declares the process "per monitor v2" DPI aware, so that every coordinate this crate
/// reads or writes is in physical pixels.
///
/// Call once at start, before any window is created. Calling it again, or after a manifest
/// already set the awareness (Tauri does), fails with `ERROR_ACCESS_DENIED`; that error is
/// ignored because the awareness is then already set.
/// Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-setprocessdpiawarenesscontext>
pub fn init_dpi_awareness() {
    // SAFETY: takes a constant awareness context and touches no memory of ours.
    let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
}

/// Lists the displays attached to the desktop, in the order Windows enumerates them.
///
/// A display whose information cannot be read is left out.
pub fn monitors() -> Vec<Monitor> {
    handles().into_iter().filter_map(monitor_for).collect()
}

/// The screen `window` is on, or the nearest one when it is off every screen; `None` when
/// the window no longer exists. A minimized window answers with the screen it was on before.
///
/// Cheap enough for every step of a window drag: it reads no description of the screen.
/// Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-monitorfromwindow>
pub fn window_screen(window: WindowHandle) -> Option<Screen> {
    if !is_window(window) {
        return None;
    }
    // SAFETY: no pointer arguments. For a window destroyed since the check above the result is
    // unspecified; `screen_id` answers `None` for a handle Windows does not know.
    let monitor = unsafe { MonitorFromWindow(window.hwnd(), MONITOR_DEFAULTTONEAREST) };
    Some(Screen(monitor.0 as isize))
}

/// The [`Monitor::id`] of `screen`; `None` when Windows no longer knows it (the layout
/// changed since it was read).
pub fn screen_id(screen: Screen) -> Option<String> {
    monitor_for(HMONITOR(screen.0 as *mut _)).map(|m| m.id)
}

/// The handle of the display whose [`Monitor::id`] is `id`; `None` when no attached display
/// has it (unplugged).
pub(crate) fn handle_of(id: &str) -> Option<HMONITOR> {
    handles()
        .into_iter()
        .find(|&handle| monitor_for(handle).is_some_and(|m| m.id == id))
}

/// Every display handle, in the order Windows enumerates them.
fn handles() -> Vec<HMONITOR> {
    let mut handles: Vec<HMONITOR> = Vec::new();
    // SAFETY: `collect` runs synchronously inside this call and only pushes into `handles`,
    // which outlives the call; the LPARAM carries a pointer to it and nothing else.
    unsafe {
        let _ = EnumDisplayMonitors(
            None,
            None,
            Some(collect),
            LPARAM(&mut handles as *mut Vec<HMONITOR> as isize),
        );
    }
    handles
}

/// # Safety
/// Called only by `EnumDisplayMonitors` from [`handles`], whose LPARAM points to a live
/// `Vec<HMONITOR>` not otherwise borrowed during the enumeration.
unsafe extern "system" fn collect(monitor: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> BOOL {
    // SAFETY: see the function's contract above.
    let handles = unsafe { &mut *(data.0 as *mut Vec<HMONITOR>) };
    handles.push(monitor);
    true.into()
}

/// Reads one display's description; `None` when Windows no longer knows the handle.
pub(crate) fn monitor_for(handle: HMONITOR) -> Option<Monitor> {
    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
    // SAFETY: `info` is a MONITORINFOEXW whose cbSize says so, which GetMonitorInfoW accepts
    // through a MONITORINFO pointer.
    // Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-getmonitorinfow>
    let ok =
        unsafe { GetMonitorInfoW(handle, &mut info as *mut MONITORINFOEXW as *mut MONITORINFO) };
    if !ok.as_bool() {
        return None;
    }
    let device = wide_to_string(&info.szDevice);
    let (mut dpi_x, mut dpi_y) = (96u32, 96u32);
    // SAFETY: both out-pointers are valid locals.
    let dpi = unsafe { GetDpiForMonitor(handle, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y) };
    let dpi_scale = if dpi.is_ok() {
        f64::from(dpi_x) / 96.0
    } else {
        1.0
    };
    Some(Monitor {
        id: interface_path(&info.szDevice).unwrap_or_else(|| device.clone()),
        device,
        bounds: rect_tuple(&info.monitorInfo.rcMonitor),
        work: rect_tuple(&info.monitorInfo.rcWork),
        dpi_scale,
        primary: info.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0,
    })
}

/// The scale of the screen under `point` (physical pixels), or of the nearest one; 1 when
/// Windows does not say.
pub(crate) fn scale_at(point: (i32, i32)) -> f64 {
    let point = POINT {
        x: point.0,
        y: point.1,
    };
    // SAFETY: no pointer arguments.
    let monitor = unsafe { MonitorFromPoint(point, MONITOR_DEFAULTTONEAREST) };
    monitor_for(monitor).map_or(1.0, |m| m.dpi_scale)
}

/// Device interface path of the active monitor attached to a GDI display device.
///
/// With `EDD_GET_DEVICE_INTERFACE_NAME`, `DeviceID` holds the monitor's interface path,
/// which stays the same across reboots and re-plugging, unlike `\\.\DISPLAYn`.
/// Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-enumdisplaydevicesw>
fn interface_path(device: &[u16; 32]) -> Option<String> {
    (0u32..)
        .map_while(|index| {
            let mut dd = DISPLAY_DEVICEW {
                cb: std::mem::size_of::<DISPLAY_DEVICEW>() as u32,
                ..Default::default()
            };
            // SAFETY: `device` is a NUL-terminated name from MONITORINFOEXW and `dd` is a
            // sized DISPLAY_DEVICEW that lives for the call.
            let found = unsafe {
                EnumDisplayDevicesW(
                    PCWSTR(device.as_ptr()),
                    index,
                    &mut dd,
                    EDD_GET_DEVICE_INTERFACE_NAME,
                )
            };
            found.as_bool().then_some(dd)
        })
        .filter(|dd| dd.StateFlags.0 & DISPLAY_DEVICE_ACTIVE.0 != 0)
        .map(|dd| wide_to_string(&dd.DeviceID))
        .find(|id| !id.is_empty())
}

/// Converts a Win32 rectangle to (x, y, width, height).
pub(crate) fn rect_tuple(r: &RECT) -> (i32, i32, i32, i32) {
    (r.left, r.top, r.right - r.left, r.bottom - r.top)
}

/// Reads a NUL-terminated UTF-16 buffer.
pub(crate) fn wide_to_string(buf: &[u16]) -> String {
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..len])
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Foundation::RECT;

    #[test]
    fn rect_becomes_origin_and_size() {
        let r = RECT {
            left: -2160,
            top: 10,
            right: 0,
            bottom: 3850,
        };
        assert_eq!(rect_tuple(&r), (-2160, 10, 2160, 3840));
    }

    #[test]
    fn wide_string_stops_at_nul() {
        let mut buf = [0u16; 8];
        for (i, c) in "AB".encode_utf16().enumerate() {
            buf[i] = c;
        }
        assert_eq!(wide_to_string(&buf), "AB");
    }

    #[test]
    fn monitors_have_one_primary_and_work_inside_bounds() {
        init_dpi_awareness();
        let all = monitors();
        assert!(!all.is_empty());
        assert_eq!(all.iter().filter(|m| m.primary).count(), 1);
        for m in &all {
            assert!(!m.id.is_empty() && !m.device.is_empty());
            assert!(m.dpi_scale >= 1.0);
            let (bx, by, bw, bh) = m.bounds;
            let (wx, wy, ww, wh) = m.work;
            assert!(wx >= bx && wy >= by && wx + ww <= bx + bw && wy + wh <= by + bh);
        }
        let mut ids: Vec<_> = all.iter().map(|m| &m.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), all.len());
    }

    #[test]
    fn a_window_s_screen_is_a_listed_monitor() {
        init_dpi_awareness();
        let primary = monitors().into_iter().find(|m| m.primary).unwrap();
        let (x, y, ..) = primary.bounds;
        let window = crate::desktop_layer::tests::test_window(0, (x, y, 200, 200));
        let id = window_screen(window).and_then(screen_id);
        crate::desktop_layer::tests::destroy(window);
        assert_eq!(id, Some(primary.id));
    }

    #[test]
    fn no_window_has_no_screen() {
        assert_eq!(window_screen(WindowHandle(0)), None);
    }
}
