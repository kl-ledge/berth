//! The windows the native taskbar would show a button for, with the application each one
//! belongs to.
//!
//! Reads window styles, the DWM cloak and the shell's property store; never sends a message
//! to a window, so a frozen application cannot block it. It does not group windows by
//! application nor decide what the dock shows: that is `berth-core`'s.

use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_ID;
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::Com::StructuredStorage::{PropVariantClear, PropVariantToStringAlloc};
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindow, GetWindowLongPtrW, GetWindowTextLengthW, GetWindowThreadProcessId,
    IsWindowVisible, GWL_EXSTYLE, GW_OWNER, WS_EX_APPWINDOW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
};

use crate::app_info::is_frame_host;
use crate::com::Apartment;
use crate::process::image_path;
use crate::WindowHandle;

/// Which application a window belongs to, as the dock groups it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppIdentity {
    /// Full path of the executable, in its original case.
    Exe(String),
    /// Application User Model ID of a Store application hosted by
    /// `ApplicationFrameHost.exe`.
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
/// AUMID, is left out.
pub fn task_windows() -> Vec<TaskWindow> {
    let _com = Apartment::mta();
    shown()
        .into_iter()
        .filter_map(|(hwnd, pid)| {
            let path = image_path(pid);
            let aumid = if path.as_deref().is_some_and(is_frame_host) {
                window_aumid(hwnd)
            } else {
                None
            };
            identify(WindowHandle(hwnd.0 as isize), pid, path, aumid)
        })
        .collect()
}

/// The handles of the windows [`task_windows`] would consider, before reading which
/// application they belong to: cheap enough for the event listener after every change.
pub(crate) fn listed_handles() -> Vec<isize> {
    shown()
        .into_iter()
        .map(|(hwnd, _)| hwnd.0 as isize)
        .collect()
}

/// The windows of other processes that show in the taskbar, with their owner's id,
/// topmost first.
fn shown() -> Vec<(HWND, u32)> {
    let mut shown: Vec<(HWND, u32)> = Vec::new();
    // SAFETY: the callback receives the pointer to `shown`, which outlives the call; it
    // runs on this thread, inside EnumWindows. A failed enumeration just ends early.
    let _ = unsafe { EnumWindows(Some(collect), LPARAM(&mut shown as *mut Vec<_> as isize)) };
    shown
}

/// The task window for `window` of process `pid`, given its executable's path and, for a
/// Store frame, its AUMID. `None` without a path, or for a frame without an AUMID.
fn identify(
    window: WindowHandle,
    pid: u32,
    path: Option<String>,
    aumid: Option<String>,
) -> Option<TaskWindow> {
    let path = path?;
    let app = if is_frame_host(&path) {
        AppIdentity::Aumid(aumid?)
    } else {
        AppIdentity::Exe(path)
    };
    Some(TaskWindow { window, pid, app })
}

/// # Safety
/// Called by `EnumWindows` with the `LPARAM` made in [`shown`].
unsafe extern "system" fn collect(hwnd: HWND, lparam: LPARAM) -> windows::core::BOOL {
    // SAFETY: `lparam` is the vector passed by `shown`, alive and not aliased during
    // the enumeration.
    let shown = unsafe { &mut *(lparam.0 as *mut Vec<(HWND, u32)>) };
    let mut pid = 0u32;
    // SAFETY: `pid` is a valid out-pointer.
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    if pid != 0 && pid != std::process::id() && shows_in_taskbar(traits(hwnd)) {
        shown.push((hwnd, pid));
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
fn is_cloaked(hwnd: HWND) -> bool {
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
/// Source: <https://learn.microsoft.com/windows/win32/api/shellapi/nf-shellapi-shgetpropertystoreforwindow>
fn window_aumid(hwnd: HWND) -> Option<String> {
    // SAFETY: a window handle by value; a stale one makes the call fail.
    let store: IPropertyStore = unsafe { SHGetPropertyStoreForWindow(hwnd) }.ok()?;
    // SAFETY: the key is a static PROPERTYKEY.
    let mut value = unsafe { store.GetValue(&PKEY_AppUserModel_ID) }.ok()?;
    // SAFETY: `value` was filled by GetValue; the string it yields is ours to free.
    let text = unsafe { PropVariantToStringAlloc(&value) }.ok().map(|s| {
        // SAFETY: a NUL-terminated string, read before it is freed.
        let text = unsafe { s.to_string() }.unwrap_or_default();
        // SAFETY: allocated by PropVariantToStringAlloc with the COM allocator, freed once.
        unsafe { CoTaskMemFree(Some(s.0 as *const _)) };
        text
    });
    // SAFETY: clears the value GetValue filled; PROPVARIANT has no Drop of its own.
    let _ = unsafe { PropVariantClear(&mut value) };
    text.filter(|t| !t.is_empty())
}

#[cfg(test)]
mod tests;
