//! The windows the native taskbar would show a button for, with the application each one
//! belongs to.
//!
//! Reads window styles, the DWM cloak and the shell's property store; never sends a message
//! to a window, so a frozen application cannot block it. It does not group windows by
//! application nor decide what the dock shows: that is `berth-core`'s.

use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_ID;
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindow, GetWindowLongPtrW, GetWindowTextLengthW, GetWindowThreadProcessId,
    IsWindowVisible, GWL_EXSTYLE, GW_OWNER, WS_EX_APPWINDOW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
};

use crate::app_info::is_frame_host;
use crate::com::Apartment;
use crate::elevation_prompt::{consent_path, is_elevation_prompt};
use crate::process::image_path;
use crate::remote_app::is_remote_app_host;
use crate::window_property::window_text_property;
use crate::WindowHandle;

/// Which application a window belongs to, as the dock groups it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppIdentity {
    /// Full path of the executable, in its original case.
    Exe(String),
    /// Application User Model ID of a Store application hosted by
    /// `ApplicationFrameHost.exe`, or of a remote application (WSLg, RemoteApp) shown by
    /// the Remote Desktop client `msrdc.exe`.
    Aumid(String),
}

/// A window the taskbar would show, and its application.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskWindow {
    /// The window; it may be gone by the time it is used.
    pub window: WindowHandle,
    /// Process id of its owner.
    pub pid: u32,
    /// Its application.
    pub app: AppIdentity,
}

/// What decides whether a top-level window has a taskbar button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowTraits {
    /// `IsWindowVisible`.
    pub visible: bool,
    /// DWM cloaks it: a suspended Store application, or a window of another virtual desktop.
    pub cloaked: bool,
    /// It has an owner window (a dialog, a palette).
    pub owned: bool,
    /// `WS_EX_TOOLWINDOW`.
    pub tool: bool,
    /// `WS_EX_APPWINDOW`, which forces a button.
    pub app_window: bool,
    /// `WS_EX_NOACTIVATE`.
    pub no_activate: bool,
    /// Its title is not empty.
    pub titled: bool,
}

/// Whether a window with `traits` has a taskbar button: visible, not cloaked, titled, and
/// either forced by `WS_EX_APPWINDOW` or unowned, not a tool window and activatable.
/// Source: <https://learn.microsoft.com/windows/win32/shell/taskbar#managing-taskbar-buttons>
pub fn shows_in_taskbar(traits: WindowTraits) -> bool {
    traits.visible
        && !traits.cloaked
        && traits.titled
        && (traits.app_window || (!traits.owned && !traits.tool && !traits.no_activate))
}

/// The windows the taskbar would show, topmost first, without this process's own.
/// A window whose process Windows does not reveal (protected), or a Store frame without an
/// AUMID, is left out, except the pending UAC prompt, listed as `consent.exe`'s; a window of the Remote Desktop client without an AUMID (its own
/// session window) counts as the client's.
pub fn task_windows() -> Vec<TaskWindow> {
    task_windows_with(&[])
}

/// [`task_windows`], plus those of this process's windows that `listed_own` names, when
/// they show in the taskbar: the settings window, which the dock lists like another
/// program's. The rest of this process's windows (bars, dock, tiles, menus) stay out.
pub fn task_windows_with(listed_own: &[WindowHandle]) -> Vec<TaskWindow> {
    let _com = Apartment::mta();
    shown(listed_own)
        .into_iter()
        .filter_map(|(hwnd, pid)| {
            let path = image_path(pid);
            let aumid = if path.as_deref().is_some_and(hosts_apps) {
                window_aumid(hwnd)
            } else {
                None
            };
            let window = WindowHandle(hwnd.0 as isize);
            let prompt = path.is_none() && is_elevation_prompt(window);
            identify(window, pid, path, aumid, prompt)
        })
        .collect()
}

/// The handles of the windows [`task_windows`] would consider, before reading which
/// application they belong to: cheap enough for the event listener after every change.
pub(crate) fn listed_handles() -> Vec<isize> {
    // The listener's hooks skip this process's windows: none of its own to remember.
    shown(&[])
        .into_iter()
        .map(|(hwnd, _)| hwnd.0 as isize)
        .collect()
}

/// What [`collect`] fills during one enumeration.
struct Collect<'a> {
    /// The windows kept, with their owner's id.
    shown: Vec<(HWND, u32)>,
    /// This process's windows that may be kept.
    listed_own: &'a [WindowHandle],
}

/// The windows of other processes, and those of `listed_own`, that show in the taskbar,
/// with their owner's id, topmost first.
fn shown(listed_own: &[WindowHandle]) -> Vec<(HWND, u32)> {
    let mut collected = Collect {
        shown: Vec::new(),
        listed_own,
    };
    // SAFETY: the callback receives the pointer to `collected`, which outlives the call;
    // it runs on this thread, inside EnumWindows. A failed enumeration just ends early.
    let _ = unsafe {
        EnumWindows(
            Some(collect),
            LPARAM(&mut collected as *mut Collect as isize),
        )
    };
    collected.shown
}

/// Whether a window of process `pid` may be listed: one of another process, or one of
/// this process (`own_pid`) that the caller names (`listed_own`). Process 0 owns no
/// window a person can use.
fn may_list(pid: u32, own_pid: u32, listed_own: bool) -> bool {
    pid != 0 && (pid != own_pid || listed_own)
}

/// Whether the executable shows the windows of other applications, each window carrying
/// the AUMID of its own.
fn hosts_apps(path: &str) -> bool {
    is_frame_host(path) || is_remote_app_host(path)
}

/// The task window for `window` of process `pid`, given its executable's path and, for a
/// host of other applications, its AUMID. `None` without a path, or for a Store frame
/// without an AUMID; a pending UAC prompt (`prompt`), whose process cannot be read,
/// counts as `consent.exe`'s.
fn identify(
    window: WindowHandle,
    pid: u32,
    path: Option<String>,
    aumid: Option<String>,
    prompt: bool,
) -> Option<TaskWindow> {
    let path = match path {
        Some(path) => path,
        None if prompt => consent_path(),
        None => return None,
    };
    let app = match aumid {
        Some(id) if hosts_apps(&path) => AppIdentity::Aumid(id),
        None if is_frame_host(&path) => return None,
        _ => AppIdentity::Exe(path),
    };
    Some(TaskWindow { window, pid, app })
}

/// # Safety
/// Called by `EnumWindows` with the `LPARAM` made in [`shown`].
unsafe extern "system" fn collect(hwnd: HWND, lparam: LPARAM) -> windows::core::BOOL {
    // SAFETY: `lparam` is the `Collect` passed by `shown`, alive and not aliased during
    // the enumeration.
    let collected = unsafe { &mut *(lparam.0 as *mut Collect) };
    let mut pid = 0u32;
    // SAFETY: `pid` is a valid out-pointer.
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    let named = collected
        .listed_own
        .contains(&WindowHandle(hwnd.0 as isize));
    if may_list(pid, std::process::id(), named) && shows_in_taskbar(traits(hwnd)) {
        collected.shown.push((hwnd, pid));
    }
    true.into()
}

/// Reads the traits of `hwnd`; a stale handle reads as invisible.
fn traits(hwnd: HWND) -> WindowTraits {
    // SAFETY: window handles by value; GW_OWNER yields an error for no owner.
    let (visible, owned, ex_style, title_len) = unsafe {
        (
            IsWindowVisible(hwnd).as_bool(),
            GetWindow(hwnd, GW_OWNER).is_ok_and(|owner| !owner.is_invalid()),
            GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32,
            GetWindowTextLengthW(hwnd),
        )
    };
    WindowTraits {
        visible,
        cloaked: visible && is_cloaked(hwnd),
        owned,
        tool: ex_style & WS_EX_TOOLWINDOW.0 != 0,
        app_window: ex_style & WS_EX_APPWINDOW.0 != 0,
        no_activate: ex_style & WS_EX_NOACTIVATE.0 != 0,
        titled: title_len > 0,
    }
}

/// Whether DWM cloaks `hwnd` (any reason: the application, the shell, its parent).
/// Source: <https://learn.microsoft.com/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute>
pub(crate) fn is_cloaked(hwnd: HWND) -> bool {
    let mut cloaked = 0u32;
    // SAFETY: `cloaked` is a writable u32, the size DWMWA_CLOAKED fills.
    let read = unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            (&mut cloaked as *mut u32).cast(),
            size_of::<u32>() as u32,
        )
    };
    read.is_ok() && cloaked != 0
}

/// The AUMID the shell associates with `hwnd`; for an `ApplicationFrameHost.exe` frame,
/// that of the hosted application. Needs COM on the calling thread.
fn window_aumid(hwnd: HWND) -> Option<String> {
    window_text_property(hwnd, &PKEY_AppUserModel_ID)
}

#[cfg(test)]
mod tests;
