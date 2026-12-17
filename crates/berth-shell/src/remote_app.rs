//! Windows of applications that run elsewhere and that the Remote Desktop client shows as
//! local windows: WSLg's Linux applications, Azure Virtual Desktop's RemoteApps.
//!
//! Every such window belongs to `msrdc.exe`, whose own name ("Remote Desktop") and icon say
//! nothing about the application inside. The client gives each window the AUMID of its
//! application (`Microsoft.RemoteApp.<hash>`, the same for every window of one
//! application), and for an application WSLg found a Start menu entry for, the name and icon
//! of that entry; it gives the window the application's icon, with WSLg's Linux badge.
//! Measured on WSL 2 (2026-12-17): KeePassXC's window carries « KeePassXC (Ubuntu) » and
//! `%TEMP%\WSLDVCPlugin\Ubuntu\KeePassXC.ico`; Google Chrome's only its AUMID, its title
//! « [WARN:COPY MODE] about:blank - Google Chrome (Ubuntu) » and a 96 px icon answered to
//! `WM_GETICON(ICON_SMALL)` (none for `ICON_BIG`, none on the class).
//!
//! Unlike the rest of the crate, [`app_icon`] asks the window for its icon: the window's
//! thread is the client's, not the remote application's, and the request gives up after
//! [`ICON_TIMEOUT_MS`] or at once when that thread does not answer.

use std::path::Path;

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::Storage::EnhancedStorage::{
    PKEY_AppUserModel_RelaunchDisplayNameResource, PKEY_AppUserModel_RelaunchIconResource,
};
use windows::Win32::UI::WindowsAndMessaging::{
    SendMessageTimeoutW, HICON, ICON_BIG, ICON_SMALL, SMTO_ABORTIFHUNG, SMTO_ERRORONEXIT,
    WM_GETICON,
};

use crate::image::icon_png;
use crate::shell_icon::{target_icon_png, DOCK_ICON_PX};
use crate::window_property::window_text_property;

/// How long [`app_icon`] waits for the client to answer `WM_GETICON`, in milliseconds.
const ICON_TIMEOUT_MS: u32 = 200;

/// Whether the executable is the Remote Desktop client, which hosts remote applications.
pub(crate) fn is_remote_app_host(path: &str) -> bool {
    Path::new(path)
        .file_name()
        .is_some_and(|n| n.eq_ignore_ascii_case("msrdc.exe"))
}

/// The name of the application behind `hwnd`, a window of the client titled `title`: the
/// name of its Start menu entry, else the one its title ends with ([`name_from_title`]).
/// Needs COM on the calling thread.
pub(crate) fn app_name(hwnd: HWND, title: Option<&str>) -> Option<String> {
    let relaunch = window_text_property(hwnd, &PKEY_AppUserModel_RelaunchDisplayNameResource);
    // An indirect string (`@file,-id`) would need loading; WSLg gives the name itself.
    relaunch
        .filter(|name| !name.starts_with('@'))
        .map(|name| name.trim().to_owned())
        .or_else(|| title.and_then(name_from_title))
}

/// The application's name in the title of one of its windows, as WSLg and RemoteApp titles
/// go: an optional `[...]` tag of the client (« [WARN:COPY MODE] »), then the document, a
/// dash, and the application; a title without a dash is taken whole.
/// « [WARN:COPY MODE] about:blank - Google Chrome (Ubuntu) » gives « Google Chrome (Ubuntu) ».
pub(crate) fn name_from_title(title: &str) -> Option<String> {
    let mut rest = title.trim();
    if let Some((_, after)) = rest.strip_prefix('[').and_then(|r| r.split_once(']')) {
        rest = after.trim_start();
    }
    let last_dash = [" - ", " \u{2013} ", " \u{2014} "]
        .iter()
        .filter_map(|dash| rest.rfind(dash).map(|at| at + dash.len()))
        .max();
    let name = last_dash.map_or(rest, |at| &rest[at..]).trim();
    (!name.is_empty()).then(|| name.to_owned())
}

/// The icon of the application behind `hwnd`, as PNG: the one the client gave the window,
/// as the taskbar shows it, else its Start menu entry's icon. Needs COM on the calling
/// thread. The window's icon comes first: the shell draws WSLg's `.ico` files, a single
/// 100 px image for KeePassXC, small in the middle of the dock's square (measured
/// 2026-12-17).
pub(crate) fn app_icon(hwnd: HWND) -> Option<Vec<u8>> {
    window_icon(hwnd).or_else(|| {
        window_text_property(hwnd, &PKEY_AppUserModel_RelaunchIconResource).and_then(|resource| {
            icon_file(&resource).and_then(|f| target_icon_png(f, DOCK_ICON_PX))
        })
    })
}

/// The file of an icon resource (`path`, or `path,index`) whose icon is its first one;
/// `None` for another index, which the shell's image of the file would not show.
fn icon_file(resource: &str) -> Option<&str> {
    let (path, index) = match resource.rsplit_once(',') {
        Some((path, index)) if index.trim().parse::<i32>().is_ok() => (path, index.trim()),
        _ => (resource, "0"),
    };
    let path = path.trim().trim_matches('"');
    (index == "0" && !path.is_empty()).then_some(path)
}

/// The icon the client gave `hwnd`, big first. The icon belongs to the window and is not
/// destroyed here.
/// Source: <https://learn.microsoft.com/windows/win32/winmsg/wm-geticon>
fn window_icon(hwnd: HWND) -> Option<Vec<u8>> {
    [ICON_BIG, ICON_SMALL].into_iter().find_map(|kind| {
        let mut answer = 0usize;
        // SAFETY: `answer` is a valid out-pointer; WM_GETICON carries no pointer. The call
        // returns 0 when the window's thread is hung, gone, or slower than the timeout.
        // Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-sendmessagetimeoutw>
        let sent = unsafe {
            SendMessageTimeoutW(
                hwnd,
                WM_GETICON,
                WPARAM(kind as usize),
                LPARAM(0),
                SMTO_ABORTIFHUNG | SMTO_ERRORONEXIT,
                ICON_TIMEOUT_MS,
                Some(&mut answer),
            )
        };
        (sent.0 != 0 && answer != 0)
            .then(|| icon_png(HICON(answer as *mut _)))
            .flatten()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_remote_desktop_client_hosts_remote_apps() {
        assert!(is_remote_app_host(r"C:\Program Files\WSL\msrdc.exe"));
        assert!(is_remote_app_host(r"c:\program files\wsl\MSRDC.EXE"));
        assert!(!is_remote_app_host(r"C:\Windows\System32\mstsc.exe"));
        assert!(!is_remote_app_host(r"C:\Windows\notepad.exe"));
    }

    #[test]
    fn the_name_is_the_last_part_of_the_title_without_the_client_tag() {
        let name = |title| name_from_title(title);
        assert_eq!(
            name("[WARN:COPY MODE] about:blank - Google Chrome (Ubuntu)").as_deref(),
            Some("Google Chrome (Ubuntu)")
        );
        assert_eq!(
            name("[WARN:COPY MODE] KeePassXC (Ubuntu)").as_deref(),
            Some("KeePassXC (Ubuntu)")
        );
        assert_eq!(
            name("a - b - KeePassXC (Ubuntu)").as_deref(),
            Some("KeePassXC (Ubuntu)")
        );
        assert_eq!(
            name("Page \u{2014} Mozilla Firefox (Ubuntu)").as_deref(),
            Some("Mozilla Firefox (Ubuntu)")
        );
        assert_eq!(name("gedit (Ubuntu)").as_deref(), Some("gedit (Ubuntu)"));
        assert_eq!(name("   "), None);
        assert_eq!(name("[WARN:COPY MODE] "), None);
    }

    #[test]
    fn only_a_first_icon_is_read_from_its_file() {
        let ico = r"C:\Users\u\AppData\Local\Temp\WSLDVCPlugin\Ubuntu\KeePassXC.ico";
        assert_eq!(icon_file(ico), Some(ico));
        assert_eq!(icon_file(&format!("{ico},0")), Some(ico));
        assert_eq!(icon_file(&format!("\"{ico}\", 0")), Some(ico));
        assert_eq!(icon_file(&format!("{ico},3")), None);
        assert_eq!(icon_file(r"C:\a\b.dll,-101"), None);
        assert_eq!(icon_file(""), None);
    }
}
