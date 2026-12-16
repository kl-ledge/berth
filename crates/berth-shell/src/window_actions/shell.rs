//! The shell's own windows, which no action of the application menu may reach, and the
//! windows « Quitter l'application » closes.
//!
//! File Explorer's folder windows usually live in the shell's process, explorer.exe, beside
//! the desktop (`Progman`) and the taskbars. Asking that process's every window to close
//! reached `Progman`, which answers with « Arrêter Windows » (bench 2 review, C1).

use windows::Win32::UI::WindowsAndMessaging::GetShellWindow;

use crate::focus::window_process;
use crate::fullscreen::class_name;
use crate::process::image_path;
use crate::WindowHandle;

/// The classes of the shell's own windows: the desktop (`Progman`, `WorkerW`) and the
/// taskbars.
const SHELL_CLASSES: [&str; 4] = [
    "Progman",
    "WorkerW",
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
];

/// The class of a File Explorer folder window.
const FOLDER_CLASS: &str = "CabinetWClass";

/// Whether `class` is a window class of the shell itself: the desktop and the taskbars.
pub(crate) fn is_shell_class(class: &str) -> bool {
    SHELL_CLASSES.contains(&class)
}

/// Whether a window of class `class` belongs to its application's windows, the ones
/// « Fenêtre » lists and « Quitter l'application » closes. In File Explorer (`explorer`),
/// only folder windows do: an allow-list, since explorer.exe also hosts the desktop, the
/// taskbars and helper windows that no menu entry may reach.
pub(super) fn listed_class(class: &str, explorer: bool) -> bool {
    if explorer {
        class == FOLDER_CLASS
    } else {
        !is_shell_class(class)
    }
}

/// The windows of explorer.exe that are File Explorer's when in front: its folders, a copy
/// in progress and its dialogs (a Properties sheet).
const EXPLORER_FRONT_CLASSES: [&str; 3] = [FOLDER_CLASS, "OperationStatusWindow", "#32770"];

/// Whether a window of class `class` stands for its application when it is in front. Of
/// explorer.exe's (`explorer`), only File Explorer's own do: an allow-list, since the
/// helper windows of the shell that take the foreground for a moment (the switch of
/// virtual desktop, Alt+Tab, the taskbar) are many and change with Windows.
pub(super) fn fronts_an_app(class: &str, explorer: bool) -> bool {
    !explorer || EXPLORER_FRONT_CLASSES.contains(&class)
}

/// Whether `window` is one of the shell's helper windows, such as the one that takes the
/// foreground during a switch of virtual desktop: in front, it is no application's. The
/// desktop counts too; see [`crate::is_desktop`] to tell it apart.
pub fn is_shell_helper(window: WindowHandle) -> bool {
    let explorer = window_process(window)
        .and_then(image_path)
        .is_some_and(|path| is_explorer(&path));
    !fronts_an_app(&class_name(window.hwnd()), explorer)
}

/// Whether `path` is File Explorer's executable, explorer.exe.
pub(super) fn is_explorer(path: &str) -> bool {
    path.rsplit(['\\', '/'])
        .next()
        .is_some_and(|name| name.eq_ignore_ascii_case("explorer.exe"))
}

/// The process of the shell's desktop window; `None` without a shell.
pub(super) fn shell_pid() -> Option<u32> {
    // SAFETY: takes no arguments.
    let shell = unsafe { GetShellWindow() };
    (!shell.is_invalid())
        .then(|| window_process(WindowHandle(shell.0 as isize)))
        .flatten()
}

/// The windows of process `pid` that « Quitter l'application » closes.
pub(super) fn quit_windows(pid: u32) -> Vec<WindowHandle> {
    let shell_process = shell_pid() == Some(pid);
    super::app_windows(pid)
        .into_iter()
        .map(|w| w.window)
        .filter(|w| listed_class(&class_name(w.hwnd()), shell_process))
        .collect()
}
