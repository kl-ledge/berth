//! Actions on another application's windows: minimize, maximize, snap, close, bring forward,
//! and the list of an application's windows.
//!
//! Every request is polite: a message or a keystroke the application can refuse, never a
//! process kill. It decides nothing about which window is targeted or when.

use std::collections::HashMap;
use std::mem::size_of;

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS,
    KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, VIRTUAL_KEY, VK_F1, VK_F11, VK_LEFT, VK_LWIN, VK_RIGHT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindow, GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId,
    IsIconic, IsWindowVisible, IsZoomed, PostMessageW, ShowWindowAsync, GW_OWNER, SW_MAXIMIZE,
    SW_MINIMIZE, SW_RESTORE, WM_CLOSE,
};

use crate::focus::{foreground_window, give_foreground, window_process};
use crate::fullscreen::class_name;
use crate::log::log_line;
use crate::process::{image_path, window_image_path};
use crate::WindowHandle;
use group::Group;
#[cfg(test)]
use shell::shell_pid;
use shell::{is_explorer, is_shell_class, listed_class, quit_windows};

mod after_close;
mod group;
pub(crate) mod shell;

/// What the user asks of a window in the active-application menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowAction {
    /// Minimize the window.
    Minimize,
    /// Restore the window if it is maximized, else maximize it.
    ToggleMaximize,
    /// Send F11 to the window.
    Fullscreen,
    /// Send Win+Left: snap the window to the left half of its screen.
    SnapLeft,
    /// Send Win+Right: snap the window to the right half of its screen.
    SnapRight,
    /// Ask this window to close.
    Close,
    /// Ask every window of the owning process to close.
    QuitApp,
    /// Send F1 to the window.
    Help,
}

/// A window of an application, as listed in its menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppWindow {
    /// The window.
    pub window: WindowHandle,
    /// Its title, never empty.
    pub title: String,
}

/// Performs `action` on `window`.
///
/// `Fullscreen`, `SnapLeft`, `SnapRight` and `Help` are keystrokes, which go to the
/// foreground window: they are sent only once Windows has given `window` the foreground
/// (see [`give_foreground`]) and `window` is indeed the foreground window, so that they
/// never reach another application. Otherwise nothing is sent and the run log says so.
///
/// `Close` then waits (at most 2 s) for the window to go and brings the next window of
/// its application, else the window below, in front, as Windows does when the user closes
/// it; it blocks meanwhile. The shell's own windows (desktop, taskbars) are never acted
/// on. `QuitApp` on File Explorer closes only its folder windows.
pub fn act(window: WindowHandle, action: WindowAction) {
    let hwnd = window.hwnd();
    if is_shell_class(&class_name(hwnd)) {
        log_line(&format!(
            "window: {action:?} refused on a window of the shell"
        ));
        return;
    }
    match action {
        // The asynchronous variant posts the request to the window's thread instead of
        // waiting for it, so a frozen window cannot freeze Berth.
        // Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-showwindowasync>
        WindowAction::Minimize => show_async(hwnd, SW_MINIMIZE),
        WindowAction::ToggleMaximize => {
            // SAFETY: a window handle by value; a stale handle answers false.
            let zoomed = unsafe { IsZoomed(hwnd) }.as_bool();
            show_async(hwnd, if zoomed { SW_RESTORE } else { SW_MAXIMIZE });
        }
        WindowAction::Close => {
            let siblings = after_close::siblings_of(window);
            post_close(hwnd);
            after_close::hand_on(window, &siblings);
        }
        WindowAction::QuitApp => {
            let mut pid = 0u32;
            // SAFETY: `pid` is a valid out-pointer; a stale handle leaves it at 0.
            unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
            if pid != 0 {
                for target in quit_windows(pid) {
                    post_close(target.hwnd());
                }
            }
        }
        WindowAction::Fullscreen
        | WindowAction::SnapLeft
        | WindowAction::SnapRight
        | WindowAction::Help => {
            let granted = give_foreground(window);
            if granted && keys_may_go(window.0, foreground_window().map(|w| w.0)) {
                send_keys(keystrokes(action));
            } else {
                log_line(&format!(
                    "window: {action:?} not sent, {window:?} is not in front (granted {granted})"
                ));
            }
        }
    }
}

/// The visible, unowned, titled top-level windows of process `pid`, topmost first.
///
/// Owned windows (dialogs) and untitled ones (helper windows) are not what a window menu
/// lists; this is the set the taskbar would show a button for. The shell's own windows
/// (« Program Manager », the taskbars) are left out.
pub fn app_windows(pid: u32) -> Vec<AppWindow> {
    collect(Group::Process(pid))
}

/// The windows [`app_windows`] would list for every process running the same executable
/// as `window`'s, topmost first: the « Fenêtre » menu of that application. Only `window`'s
/// process when its executable cannot be read.
pub fn sibling_windows(window: WindowHandle) -> Vec<AppWindow> {
    let group = match window_image_path(window.0) {
        Some(path) => Group::Executable(path),
        None => match window_process(window) {
            Some(pid) => Group::Process(pid),
            None => return Vec::new(),
        },
    };
    collect(group)
}

fn collect(group: Group) -> Vec<AppWindow> {
    let explorer = match &group {
        Group::Process(pid) => image_path(*pid).is_some_and(|path| is_explorer(&path)),
        Group::Executable(path) => is_explorer(path),
    };
    let mut found = Collected {
        group,
        explorer,
        seen: HashMap::new(),
        windows: Vec::new(),
    };
    // SAFETY: the callback receives the pointer to `found`, which outlives the call; it
    // runs on this thread, inside EnumWindows. A failed enumeration just ends early.
    let _ = unsafe {
        EnumWindows(
            Some(collect_window),
            LPARAM(&mut found as *mut Collected as isize),
        )
    };
    found.windows
}

/// Whether `window` is maximized; `false` for a stale handle.
pub fn is_maximized(window: WindowHandle) -> bool {
    // SAFETY: a window handle by value; a stale handle answers false.
    unsafe { IsZoomed(window.hwnd()) }.as_bool()
}

/// Brings `window` to the front, restoring it first when minimized; returns whether
/// Windows gave it the foreground.
///
/// Windows grants the foreground under the conditions documented on [`give_foreground`];
/// otherwise the window's taskbar button flashes instead.
pub fn activate(window: WindowHandle) -> bool {
    if is_minimized(window) {
        show_async(window.hwnd(), SW_RESTORE);
    }
    give_foreground(window)
}

/// Whether `window` is minimized; `false` for a window that no longer exists.
pub fn is_minimized(window: WindowHandle) -> bool {
    // SAFETY: a window handle by value; a stale handle answers false.
    unsafe { IsIconic(window.hwnd()) }.as_bool()
}

struct Collected {
    group: Group,
    /// Whether `group` is File Explorer, whose folder windows alone are listed.
    explorer: bool,
    /// Whether each process seen belongs to `group`.
    seen: HashMap<u32, bool>,
    windows: Vec<AppWindow>,
}

/// # Safety
/// Called by `EnumWindows` with the `LPARAM` made in [`app_windows`].
unsafe extern "system" fn collect_window(hwnd: HWND, lparam: LPARAM) -> windows::core::BOOL {
    // SAFETY: `lparam` is the `Collected` pointer passed by `app_windows`, alive and not
    // aliased during the enumeration.
    let found = unsafe { &mut *(lparam.0 as *mut Collected) };
    let mut pid = 0u32;
    // SAFETY: `pid` is a valid out-pointer.
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    if found.group.holds(pid, &mut found.seen, image_path)
        && listed_class(&class_name(hwnd), found.explorer)
    {
        if let Some(title) = listed_title(hwnd) {
            found.windows.push(AppWindow {
                window: WindowHandle(hwnd.0 as isize),
                title,
            });
        }
    }
    true.into()
}

/// The title of `hwnd` when it is visible, unowned and titled.
pub(super) fn listed_title(hwnd: HWND) -> Option<String> {
    // SAFETY: window handles by value; GW_OWNER yields an error for no owner.
    let (visible, owned) = unsafe {
        (
            IsWindowVisible(hwnd).as_bool(),
            GetWindow(hwnd, GW_OWNER).is_ok_and(|owner| !owner.is_invalid()),
        )
    };
    if !visible || owned {
        return None;
    }
    // SAFETY: plain query.
    let len = unsafe { GetWindowTextLengthW(hwnd) };
    if len <= 0 {
        return None;
    }
    let mut title = vec![0u16; len as usize + 1];
    // SAFETY: `title` is writable for its length.
    let read = unsafe { GetWindowTextW(hwnd, &mut title) };
    let title = String::from_utf16_lossy(&title[..read.max(0) as usize]);
    (!title.is_empty()).then_some(title)
}

fn show_async(hwnd: HWND, command: windows::Win32::UI::WindowsAndMessaging::SHOW_WINDOW_CMD) {
    // SAFETY: posts a request to the window's thread; touches no memory of ours.
    let _ = unsafe { ShowWindowAsync(hwnd, command) };
}

fn post_close(hwnd: HWND) {
    // SAFETY: WM_CLOSE carries no pointers; the application decides whether to close.
    let _ = unsafe { PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) };
}

/// Whether keystrokes meant for `target` may be sent while `foreground` is in front:
/// only when it is `target` itself. `SetForegroundWindow` may report success and leave
/// another window in front, which would get the keys (lot 2 bench, finding B2).
fn keys_may_go(target: isize, foreground: Option<isize>) -> bool {
    foreground == Some(target)
}

/// One key event: a virtual key and whether it is released.
pub(crate) type Key = (VIRTUAL_KEY, bool);

/// The key events behind a keystroke action; empty for the actions that are not keystrokes.
fn keystrokes(action: WindowAction) -> &'static [Key] {
    match action {
        WindowAction::Fullscreen => &[(VK_F11, false), (VK_F11, true)],
        WindowAction::Help => &[(VK_F1, false), (VK_F1, true)],
        WindowAction::SnapLeft => &[
            (VK_LWIN, false),
            (VK_LEFT, false),
            (VK_LEFT, true),
            (VK_LWIN, true),
        ],
        WindowAction::SnapRight => &[
            (VK_LWIN, false),
            (VK_RIGHT, false),
            (VK_RIGHT, true),
            (VK_LWIN, true),
        ],
        _ => &[],
    }
}

pub(crate) fn send_keys(keys: &[Key]) {
    let inputs: Vec<INPUT> = keys
        .iter()
        .map(|&(key, up)| {
            // Arrow keys are "extended" keys; without the flag the numpad's arrows would
            // be sent, which Win+Left ignores when NumLock is on.
            let mut flags = KEYBD_EVENT_FLAGS(0);
            if key == VK_LEFT || key == VK_RIGHT {
                flags |= KEYEVENTF_EXTENDEDKEY;
            }
            if up {
                flags |= KEYEVENTF_KEYUP;
            }
            INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: key,
                        dwFlags: flags,
                        ..Default::default()
                    },
                },
            }
        })
        .collect();
    // SAFETY: `inputs` is a slice of fully initialised INPUT structures and the size
    // passed is that of one.
    unsafe { SendInput(&inputs, size_of::<INPUT>() as i32) };
}

#[cfg(test)]
mod tests;
