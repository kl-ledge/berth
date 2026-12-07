//! Whether an entry of the Applications folder already runs, and the window the user would
//! expect to come forward when it does.
//!
//! An entry is recognised by its application user model id (AUMID), read from each window
//! and else from its process, or, for a classic shortcut, by the executable it starts. The
//! comparison itself is in `matching`. This module neither launches nor activates
//! anything: the caller decides what to do with the window.

mod matching;

use std::time::Duration;

use windows::core::{HSTRING, PWSTR};
use windows::Win32::Foundation::{CloseHandle, ERROR_SUCCESS, HWND, LPARAM, PROPERTYKEY};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows::Win32::Storage::EnhancedStorage::{
    PKEY_AppUserModel_ID, PKEY_Link_Arguments, PKEY_Link_TargetParsingPath,
};
use windows::Win32::Storage::Packaging::Appx::GetApplicationUserModelId;
use windows::Win32::System::Com::StructuredStorage::PropVariantToStringAlloc;
use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow};
use windows::Win32::UI::Shell::{IShellItem2, SHCreateItemFromParsingName};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindow, GetWindowLongPtrW, GetWindowTextLengthW, GetWindowThreadProcessId,
    IsWindowVisible, GWL_EXSTYLE, GW_OWNER, WS_EX_TOOLWINDOW,
};

use crate::com::{take_pwstr, Apartment};
use crate::fullscreen::class_name;
use crate::log::log_line;
use crate::process::image_path;
use crate::worker::with_timeout;
use crate::WindowHandle;
use matching::{
    identity, is_candidate, is_shell_class, matches, AppIdentity, Shape, WindowIdentity,
};

/// How long the search may take; past it the entry counts as not running.
const TIMEOUT: Duration = Duration::from_secs(2);

/// Longest AUMID, terminating NUL included (`APPLICATION_USER_MODEL_ID_MAX_LENGTH`).
/// Source: <https://learn.microsoft.com/windows/win32/api/appmodel/nf-appmodel-getapplicationusermodelid>
const AUMID_MAX: usize = 130;

/// The window of the running application that Applications folder entry `app_id`
/// (`InstalledApp::id`) starts: the topmost visible, unowned, titled top-level window
/// with a taskbar button that belongs to it, which is the one used last. `None` when none
/// does, when nothing identifies the entry, or when the search fails or takes longer than
/// two seconds (logged): the caller then launches it, as it would have anyway.
///
/// Blocks; call it off the main thread. It runs on a COM single-threaded apartment of its
/// own. Windows of this process are never returned.
pub fn running_window_for(app_id: &str) -> Option<WindowHandle> {
    let id = app_id.to_owned();
    let found = with_timeout("berth-running", TIMEOUT, move || {
        let _com = Apartment::sta();
        let app = app_identity(&id);
        if app == AppIdentity::default() {
            return Ok(None);
        }
        Ok(top_level_windows()
            .into_iter()
            .find(|&hwnd| belongs(hwnd, &app))
            .map(|hwnd| WindowHandle(hwnd.0 as isize)))
    });
    found.unwrap_or_else(|e| {
        log_line(&format!("running: {app_id}: {e}"));
        None
    })
}

/// Reads what identifies the entry from its item in the Applications folder.
fn app_identity(id: &str) -> AppIdentity {
    let path = HSTRING::from(format!("shell:AppsFolder\\{id}"));
    // Source: <https://learn.microsoft.com/windows/win32/api/shobjidl_core/nf-shobjidl_core-shcreateitemfromparsingname>
    // SAFETY: a NUL-terminated path that outlives the call; no bind context.
    let item: Option<IShellItem2> = unsafe { SHCreateItemFromParsingName(&path, None) }.ok();
    let read = |key: &PROPERTYKEY| -> Option<String> {
        // IShellItem2::GetString fails for a property the item does not have, and returns
        // a string allocated with CoTaskMemAlloc otherwise.
        // Source: <https://learn.microsoft.com/windows/win32/api/shobjidl_core/nf-shobjidl_core-ishellitem2-getstring>
        // SAFETY: the key outlives the call.
        let text = unsafe { item.as_ref()?.GetString(key) }.ok()?;
        // SAFETY: a NUL-terminated string from CoTaskMemAlloc, ours and not used again.
        unsafe { take_pwstr(text) }.ok()
    };
    identity(
        id,
        read(&PKEY_AppUserModel_ID),
        read(&PKEY_Link_TargetParsingPath),
        read(&PKEY_Link_Arguments),
    )
}

/// Whether `hwnd` is a candidate window of another process that belongs to `app`.
fn belongs(hwnd: HWND, app: &AppIdentity) -> bool {
    let mut pid = 0u32;
    // SAFETY: `pid` is a valid out-pointer; a stale handle leaves it at 0.
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    if pid == 0 || pid == std::process::id() || !is_candidate(shape(hwnd)) {
        return false;
    }
    let window = WindowIdentity {
        aumid: window_aumid(hwnd).or_else(|| process_aumid(pid)),
        image: image_path(pid),
    };
    matches(app, &window)
}

/// Every top-level window, topmost first.
fn top_level_windows() -> Vec<HWND> {
    let mut found: Vec<HWND> = Vec::new();
    // EnumWindows lists top-level windows in Z order, topmost first.
    // Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-enumwindows>
    // SAFETY: the callback receives the pointer to `found`, which outlives the call and is
    // used by it alone; a failed enumeration just ends early.
    let _ = unsafe { EnumWindows(Some(collect), LPARAM(&raw mut found as isize)) };
    found
}

/// # Safety
/// Called by `EnumWindows` with the `LPARAM` made in [`top_level_windows`].
unsafe extern "system" fn collect(hwnd: HWND, lparam: LPARAM) -> windows::core::BOOL {
    // SAFETY: `lparam` is the `Vec<HWND>` pointer passed by `top_level_windows`, alive and
    // not aliased during the enumeration.
    let found = unsafe { &mut *(lparam.0 as *mut Vec<HWND>) };
    found.push(hwnd);
    true.into()
}

fn shape(hwnd: HWND) -> Shape {
    let mut cloaked = 0u32;
    // A window DWM cloaks is not shown though IsWindowVisible says it is: one on another
    // virtual desktop, or the frame of a suspended Store application.
    // Source: <https://learn.microsoft.com/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute>
    // SAFETY: `cloaked` is writable for the size given; the rest take a handle by value.
    // GetWindowTextLengthW sends no message to a window of another process.
    unsafe {
        let _ = DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            (&raw mut cloaked).cast(),
            size_of::<u32>() as u32,
        );
        Shape {
            visible: IsWindowVisible(hwnd).as_bool(),
            owned: GetWindow(hwnd, GW_OWNER).is_ok_and(|owner| !owner.is_invalid()),
            tool: GetWindowLongPtrW(hwnd, GWL_EXSTYLE) & WS_EX_TOOLWINDOW.0 as isize != 0,
            cloaked: cloaked != 0,
            titled: GetWindowTextLengthW(hwnd) > 0,
            shell: is_shell_class(&class_name(hwnd)),
        }
    }
}

/// The AUMID a window carries in its property store, which the taskbar groups it by; Store
/// applications' frames and many desktop programs set it.
/// Source: <https://learn.microsoft.com/windows/win32/shell/appids#where-to-assign-an-appusermodelid>
fn window_aumid(hwnd: HWND) -> Option<String> {
    // Source: <https://learn.microsoft.com/windows/win32/api/shellapi/nf-shellapi-shgetpropertystoreforwindow>
    // SAFETY: a window handle by value; a stale one makes the call fail.
    let store: IPropertyStore = unsafe { SHGetPropertyStoreForWindow(hwnd) }.ok()?;
    // SAFETY: the key outlives the call; the PROPVARIANT is cleared when dropped.
    let value = unsafe { store.GetValue(&PKEY_AppUserModel_ID) }.ok()?;
    // SAFETY: `value` outlives the call.
    let text = unsafe { PropVariantToStringAlloc(&value) }.ok()?;
    // SAFETY: a NUL-terminated string from CoTaskMemAlloc, ours and not used again.
    unsafe { take_pwstr(text) }.ok().filter(|t| !t.is_empty())
}

/// The AUMID of a packaged process; `None` for an unpackaged one
/// (`APPMODEL_ERROR_NO_APPLICATION`) or one Windows does not let us query.
fn process_aumid(pid: u32) -> Option<String> {
    // SAFETY: plain call; the handle is closed below.
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok()?;
    let mut text = [0u16; AUMID_MAX];
    let mut len = AUMID_MAX as u32;
    // Source: <https://learn.microsoft.com/windows/win32/api/appmodel/nf-appmodel-getapplicationusermodelid>
    // SAFETY: `text` is writable for `len` units; the call sets `len` to the units it
    // wrote, the terminating NUL included.
    let read =
        unsafe { GetApplicationUserModelId(process, &mut len, Some(PWSTR(text.as_mut_ptr()))) };
    // SAFETY: opened above, closed once.
    let _ = unsafe { CloseHandle(process) };
    if read != ERROR_SUCCESS {
        return None;
    }
    let len = (len as usize).saturating_sub(1).min(AUMID_MAX);
    Some(String::from_utf16_lossy(&text[..len])).filter(|t| !t.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_entry_runs_nowhere() {
        assert_eq!(
            running_window_for("Berth.NoSuchApp_0000000000000!App"),
            None
        );
        assert_eq!(running_window_for(""), None);
    }

    #[test]
    fn a_window_of_this_process_is_never_returned() {
        let window = crate::desktop_layer::tests::test_window(0, (0, 0, 10, 10));
        let own = belongs(
            window.hwnd(),
            &AppIdentity {
                aumid: None,
                target: std::env::current_exe()
                    .ok()
                    .map(|p| p.display().to_string()),
            },
        );
        crate::desktop_layer::tests::destroy(window);
        assert!(!own);
    }
}
