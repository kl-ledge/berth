//! Which application owns a window: its name and its icon, read from its executable, or
//! for a window of a host of other applications, from the window.
//!
//! Never asks the window itself (`WM_GETICON`, `WM_GETTEXT`): that is a message to the
//! window's thread, which blocks for as long as a frozen application does not answer. The
//! one exception is the icon of a remote application's window, which only the Remote
//! Desktop client has and gives with a timeout ([`crate::remote_app`]). This module decides
//! nothing about when to refresh the information.
//!
//! `SHGetFileInfoW` and the PNG encoder need COM: a thread that has not joined it joins the
//! MTA for the length of the call, so any thread may ask (the app asks from its event
//! listener's thread).

mod version;

use std::path::Path;

use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_NORMAL;
use windows::Win32::UI::Shell::{SHGetFileInfoW, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON};
use windows::Win32::UI::WindowsAndMessaging::{
    DestroyIcon, GetWindowTextW, GetWindowThreadProcessId,
};

use crate::com::Apartment;
use crate::elevation_prompt::{is_elevation_prompt, shield_icon_png};
use crate::image::icon_png;
use crate::process::image_path;
use crate::remote_app::{self, is_remote_app_host};
use crate::{WindowHandle, DOCK_ICON_PX};
pub(crate) use version::executable_name;

/// The name of a pending UAC prompt whose window has no title: Windows' own.
const PROMPT_NAME: &str = "Contrôle de compte d'utilisateur";

/// The application that owns a window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppInfo {
    /// Process id of the window's owner.
    pub pid: u32,
    /// Display name: the executable's description, else its product name, else its file
    /// name without extension (a name that repeats the file name does not count); for a
    /// Store application hosted by `ApplicationFrameHost.exe`, the window's title; for a
    /// remote application shown by the Remote Desktop client (WSLg), the name of its Start
    /// menu entry, else the one its window's title ends with; for a pending UAC prompt,
    /// its window's title (« … demande votre autorisation »).
    pub name: String,
    /// The executable's large icon as PNG, or the remote application's, or Windows' shield
    /// for a pending UAC prompt; `None` when Windows gives none.
    pub icon_png: Option<Vec<u8>>,
}

/// Reads the application that owns `window`; `None` when the window is gone or Windows
/// does not reveal the executable of its process (a protected process).
pub fn app_info(window: WindowHandle) -> Option<AppInfo> {
    let _com = Apartment::mta();
    let mut pid = 0u32;
    // SAFETY: `pid` is a valid out-pointer; a stale handle leaves it at 0.
    unsafe { GetWindowThreadProcessId(window.hwnd(), Some(&mut pid)) };
    if pid == 0 {
        return None;
    }
    // Before the executable, which Windows does not reveal for this SYSTEM window.
    if is_elevation_prompt(window) {
        return Some(AppInfo {
            pid,
            name: window_title(window).unwrap_or_else(|| PROMPT_NAME.to_owned()),
            icon_png: shield_icon_png(DOCK_ICON_PX),
        });
    }
    let path = image_path(pid)?;
    if is_remote_app_host(&path) {
        let title = window_title(window);
        let name = remote_app::app_name(window.hwnd(), title.as_deref());
        return Some(AppInfo {
            pid,
            name: name.unwrap_or_else(|| executable_name(&path)),
            icon_png: remote_app::app_icon(window.hwnd()).or_else(|| executable_icon(&path)),
        });
    }
    let hosted_title = if is_frame_host(&path) {
        window_title(window)
    } else {
        None
    };
    let name = hosted_title.unwrap_or_else(|| executable_name(&path));
    Some(AppInfo {
        pid,
        name,
        icon_png: executable_icon(&path),
    })
}

/// Whether the executable is the host of Store applications, whose own description says
/// nothing about the application inside.
pub(crate) fn is_frame_host(path: &str) -> bool {
    Path::new(path)
        .file_name()
        .is_some_and(|n| n.eq_ignore_ascii_case("ApplicationFrameHost.exe"))
}

/// The title of a window of another process. For such a window `GetWindowTextW` reads the
/// caption without a message to the owner, so a frozen window cannot block it.
/// Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-getwindowtextw>
fn window_title(window: WindowHandle) -> Option<String> {
    let mut title = [0u16; 256];
    // SAFETY: `title` is writable for its length.
    let len = unsafe { GetWindowTextW(window.hwnd(), &mut title) };
    let title = String::from_utf16_lossy(&title[..len.max(0) as usize]);
    (!title.trim().is_empty()).then_some(title)
}

/// The executable's large icon, as Explorer shows it, as PNG.
fn executable_icon(path: &str) -> Option<Vec<u8>> {
    let path = HSTRING::from(path);
    let mut info = SHFILEINFOW::default();
    // SAFETY: `info` is a writable SHFILEINFOW of the size passed; `path` is a valid
    // NUL-terminated string.
    let done = unsafe {
        SHGetFileInfoW(
            PCWSTR(path.as_ptr()),
            FILE_ATTRIBUTE_NORMAL,
            Some(&mut info),
            size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON,
        )
    };
    if done == 0 || info.hIcon.is_invalid() {
        return None;
    }
    let png = icon_png(info.hIcon);
    // SAFETY: the icon was created by SHGetFileInfoW for us and is destroyed once.
    let _ = unsafe { DestroyIcon(info.hIcon) };
    png
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};
    use windows::core::w;
    use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, WS_POPUP};

    #[test]
    fn only_the_frame_host_takes_its_name_from_the_window() {
        assert!(is_frame_host(
            r"C:\Windows\System32\ApplicationFrameHost.exe"
        ));
        assert!(is_frame_host(
            r"c:\windows\system32\applicationframehost.EXE"
        ));
        assert!(!is_frame_host(r"C:\Windows\notepad.exe"));
    }

    #[test]
    fn app_info_reads_the_exe_not_the_window() {
        let (sent, received) = std::sync::mpsc::channel();
        let (release, released) = std::sync::mpsc::channel::<()>();
        // The window's thread never pumps messages: anything that sent it a message
        // (WM_GETICON, WM_GETTEXT) would wait until the release or the 10 s cap.
        let frozen = std::thread::spawn(move || {
            crate::init_dpi_awareness();
            // SAFETY: a never-shown popup of the system STATIC class, destroyed below.
            let hwnd = unsafe {
                CreateWindowExW(
                    Default::default(),
                    w!("STATIC"),
                    w!("berth-shell frozen"),
                    WS_POPUP,
                    0,
                    0,
                    10,
                    10,
                    None,
                    None,
                    None,
                    None,
                )
            }
            .unwrap();
            sent.send(hwnd.0 as isize).unwrap();
            let _ = released.recv_timeout(Duration::from_secs(10));
            // SAFETY: created on this thread.
            let _ = unsafe { DestroyWindow(hwnd) };
        });
        let window = WindowHandle(received.recv().unwrap());
        let start = Instant::now();
        let info = app_info(window).expect("info");
        let took = start.elapsed();
        release.send(()).unwrap();
        let exe = std::env::current_exe()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        // Blocked on the window it would take the full 10 s; the margin absorbs a busy machine.
        assert!(took < Duration::from_secs(5), "{took:?}");
        assert_eq!(info.pid, std::process::id());
        assert_ne!(info.name, "berth-shell frozen");
        assert_eq!(info.name, executable_name(&exe));
        assert!(info.icon_png.is_some_and(|png| png.starts_with(b"\x89PNG")));
        frozen.join().unwrap();
    }

    #[test]
    fn the_prompt_is_named_by_its_title_with_the_shield() {
        use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
        use windows::Win32::UI::WindowsAndMessaging::{DefWindowProcW, RegisterClassW, WNDCLASSW};

        extern "system" fn proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
            // SAFETY: forwards the arguments Windows gave unchanged.
            unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }
        crate::init_dpi_awareness();
        let class = w!("$$$Secure UAP Dummy Window Class For Interim Dialog");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(proc),
            lpszClassName: class,
            ..Default::default()
        };
        // SAFETY: `wc` names a static class string and the default procedure; registering
        // it again in a later test of this process fails harmlessly.
        unsafe { RegisterClassW(&wc) };
        // SAFETY: a never-shown popup of the class registered above, destroyed below.
        let hwnd = unsafe {
            CreateWindowExW(
                Default::default(),
                class,
                w!("Programme demande votre autorisation"),
                WS_POPUP,
                0,
                0,
                10,
                10,
                None,
                None,
                None,
                None,
            )
        }
        .unwrap();
        let info = app_info(WindowHandle(hwnd.0 as isize));
        // SAFETY: created on this thread.
        let _ = unsafe { DestroyWindow(hwnd) };
        let info = info.expect("info");
        assert_eq!(info.name, "Programme demande votre autorisation");
        assert_eq!(
            info.icon_png,
            crate::elevation_prompt::shield_icon_png(DOCK_ICON_PX)
        );
    }

    #[test]
    fn a_destroyed_window_has_no_info() {
        let window = crate::desktop_layer::tests::test_window(0, (0, 0, 10, 10));
        crate::desktop_layer::tests::destroy(window);
        assert_eq!(app_info(window), None);
    }
}
