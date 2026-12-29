//! Fullscreen windows: which monitor a window covers, and which observations of it to send.
//!
//! Reads windows and keeps the listener's memory of them; delivering the observations is
//! [`crate::EventListener`]'s job, and deciding what the bars do is `berth-core`'s.

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Dwm::{
    DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS,
};
use windows::Win32::Graphics::Gdi::{MonitorFromWindow, MONITOR_DEFAULTTONULL};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetShellWindow, GetWindowLongW, GetWindowRect, IsIconic, IsWindowVisible,
    IsZoomed, GWL_EXSTYLE, GWL_STYLE, WS_CAPTION, WS_EX_LAYERED, WS_EX_TRANSPARENT,
};

use crate::focus::is_own_window;
use crate::log::log_line;
use crate::monitors::{monitor_for, rect_tuple};
use crate::process::window_image_path;
use crate::WindowHandle;

/// Identifier of the monitor `window` covers entirely, if it is a window the bars should
/// make way for.
///
/// Not counted: a hidden, minimised or cloaked window, a maximized window with a caption,
/// this process's windows, the desktop (`Progman`, `WorkerW`), the shell window, Windows
/// Search and the Start menu, and click-through overlays (see [`is_click_through`]).
pub(crate) fn covered_monitor(window: HWND) -> Option<String> {
    // SAFETY: both take a window handle by value; a stale handle yields FALSE.
    let shown = unsafe { IsWindowVisible(window).as_bool() && !IsIconic(window).as_bool() };
    // SAFETY: takes a window handle by value; a stale handle yields 0 and FALSE.
    let (style, zoomed) = unsafe {
        (
            GetWindowLongW(window, GWL_STYLE) as u32,
            IsZoomed(window).as_bool(),
        )
    };
    if !shown
        || is_cloaked(window)
        || is_click_through(ex_style(window))
        || is_maximized_window(style, zoomed)
    {
        return None;
    }
    let monitor = geometric_cover(window)?;
    // SAFETY: takes no arguments.
    let shell = unsafe { GetShellWindow() };
    let excluded = window == shell
        || is_own_window(WindowHandle(window.0 as isize))
        || is_desktop_class(&class_name(window))
        || window_image_path(window.0 as isize).is_some_and(|path| is_shell_host(&path));
    (!excluded).then_some(monitor)
}

/// Writes to the run log which window is taken as covering `monitor`, so that a bar
/// hidden by a misdetection can be traced to its window.
pub(crate) fn log_cover(window: HWND, monitor: &str) {
    log_line(&format!(
        "fullscreen: window {:#x} (class {}, {}) covers {monitor}",
        window.0 as usize,
        class_name(window),
        window_image_path(window.0 as isize).unwrap_or_default()
    ));
}

/// Identifier of the monitor `window` covers entirely, as [`crate::ShellEvent`] reports
/// it in `fullscreen_on` and `covers`; `None` for a window the bars need not make way for.
///
/// For a caller that must look at a window outside the listener's events, such as the
/// foreground window when an app bar hears that a fullscreen application opened.
pub fn fullscreen_monitor(window: WindowHandle) -> Option<String> {
    let monitor = covered_monitor(window.hwnd());
    if let Some(monitor) = &monitor {
        log_cover(window.hwnd(), monitor);
    }
    monitor
}

/// Monitor entirely covered by `window`'s visible frame, whatever the window is.
///
/// The DWM frame excludes the invisible resize borders; GetWindowRect includes them, which
/// makes a maximized window look about 8 px larger than its work area.
/// Source: <https://learn.microsoft.com/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute>
fn geometric_cover(window: HWND) -> Option<String> {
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

/// Whether DWM hides the window although it is "visible": a UWP app suspended on another
/// virtual desktop, or a window kept around by its app while out of sight.
/// Source: <https://learn.microsoft.com/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute>
pub(crate) fn is_cloaked(window: HWND) -> bool {
    let mut cloaked = 0u32;
    // SAFETY: `cloaked` is a u32, the size DWMWA_CLOAKED writes, and the size passed.
    let read = unsafe {
        DwmGetWindowAttribute(
            window,
            DWMWA_CLOAKED,
            &mut cloaked as *mut u32 as *mut _,
            std::mem::size_of::<u32>() as u32,
        )
    };
    read.is_ok() && cloaked != 0
}

fn ex_style(window: HWND) -> u32 {
    // SAFETY: takes a window handle by value; a stale handle yields 0.
    unsafe { GetWindowLongW(window, GWL_EXSTYLE) as u32 }
}

/// The class name of `window`; empty for a stale handle.
pub(crate) fn class_name(window: HWND) -> String {
    let mut class = [0u16; 256];
    // SAFETY: `class` is a writable buffer whose length the binding passes.
    let len = unsafe { GetClassNameW(window, &mut class) };
    String::from_utf16_lossy(&class[..len.max(0) as usize])
}

/// Whether `window` is the desktop (`Progman` or `WorkerW`), as `ForegroundChanged`
/// reports it in `desktop`; for a window read outside the listener's events.
pub fn is_desktop(window: WindowHandle) -> bool {
    is_desktop_class(&class_name(window.hwnd()))
}

/// Whether a window class is the desktop's: `Progman`, or `WorkerW` once Win+D or a
/// wallpaper engine has spawned it.
pub(crate) fn is_desktop_class(class: &str) -> bool {
    matches!(class, "Progman" | "WorkerW")
}

/// Whether a window with this extended style lets clicks through to what is below: an
/// overlay (game counter, screen dimmer) that may span a monitor without hiding it.
fn is_click_through(ex_style: u32) -> bool {
    let both = WS_EX_LAYERED.0 | WS_EX_TRANSPARENT.0;
    ex_style & both == both
}

/// Whether a window of style `style`, maximized or not (`zoomed`), is a maximized
/// application window: it may cover its monitor when no app bar reserves space (the
/// taskbar hidden, bench B5) without being fullscreen.
///
/// Chromium drops `WS_CAPTION` when it enters fullscreen, and fullscreen games are
/// captionless popups, so they still count.
fn is_maximized_window(style: u32, zoomed: bool) -> bool {
    zoomed && style & WS_CAPTION.0 == WS_CAPTION.0
}

/// Whether `path` is one of the shell's full-screen hosts (Windows Search, the Start menu),
/// which cover a monitor while open without being a fullscreen application.
pub(crate) fn is_shell_host(path: &str) -> bool {
    let name = path.rsplit(['\\', '/']).next().unwrap_or(path);
    ["SearchHost.exe", "StartMenuExperienceHost.exe"]
        .iter()
        .any(|host| name.eq_ignore_ascii_case(host))
}

/// Whether `window` belongs to the Start menu or to Windows' search. The two cannot be told
/// apart: the Start menu's search field is a window of the search's process, and has the
/// foreground when the Start menu opens. Reads the owner's executable path only.
pub fn is_start_menu(window: WindowHandle) -> bool {
    window_image_path(window.0).is_some_and(|path| is_shell_host(&path))
}

/// Whether `window` covers all of `bounds`, within 1 px on each edge; both are
/// (x, y, width, height). The slack is for Chromium and Electron, whose fullscreen frame
/// can fall one pixel short of the monitor.
fn covers(window: (i32, i32, i32, i32), bounds: (i32, i32, i32, i32)) -> bool {
    let (wx, wy, ww, wh) = window;
    let (bx, by, bw, bh) = bounds;
    wx <= bx + 1 && wy <= by + 1 && wx + ww >= bx + bw - 1 && wy + wh >= by + bh - 1
}

/// The listener's memory of fullscreen windows: which ones it reported covering a monitor,
/// and the last observation it sent, so that a window moving without changing what it
/// covers sends nothing more.
#[derive(Debug, Default)]
pub(crate) struct Tracker {
    covering: Vec<isize>,
    last: Option<(isize, Option<String>)>,
}

impl Tracker {
    /// Records that `window` now covers `covers`; returns whether to send the observation,
    /// that is whether it differs from the last one sent.
    pub(crate) fn record(&mut self, window: isize, covers: Option<String>) -> bool {
        self.covering.retain(|&w| w != window);
        if covers.is_some() {
            self.covering.push(window);
        }
        let observation = Some((window, covers));
        let changed = self.last != observation;
        self.last = observation;
        changed
    }

    /// Whether `window` was last reported covering a monitor.
    fn is_covering(&self, window: isize) -> bool {
        self.covering.contains(&window)
    }

    /// Records that the covering window `window` covers nothing any more; returns the
    /// windows to look at again ([`Tracker::to_recheck`]), or `None` when it covered
    /// nothing, so that there is nothing to send.
    pub(crate) fn release(
        &mut self,
        window: isize,
        foreground: Option<isize>,
    ) -> Option<Vec<isize>> {
        if !self.is_covering(window) {
            return None;
        }
        self.record(window, None);
        Some(self.to_recheck(window, foreground))
    }

    /// The windows to look at again once the covering window `gone` is destroyed,
    /// minimised, hidden or cloaked (after recording it as covering nothing): the other
    /// covering windows, then `foreground`; never `gone` itself, which at
    /// `EVENT_SYSTEM_MINIMIZESTART` is often still in front and not minimised yet, so it
    /// would claim its monitor back.
    ///
    /// `berth-core` keeps one window per monitor: a second window covering the same monitor
    /// displaced the first, which would not be claimed again when the second goes. Observing
    /// them again lets one still covering the monitor claim it.
    fn to_recheck(&self, gone: isize, foreground: Option<isize>) -> Vec<isize> {
        let mut windows = self.covering.clone();
        windows.retain(|&w| w != gone);
        if let Some(foreground) = foreground.filter(|&f| f != gone && !windows.contains(&f)) {
            windows.push(foreground);
        }
        windows
    }
}

#[cfg(test)]
mod tests;
