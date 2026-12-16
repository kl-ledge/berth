use super::*;
use windows::core::{w, PCWSTR};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, ShowWindow, SW_SHOWNOACTIVATE, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_POPUP,
};

/// A popup far off every screen, so that a shown one is never seen. `owner` makes it an
/// owned window; `shown` makes it visible without activation.
fn popup(title: PCWSTR, owner: Option<HWND>, shown: bool) -> HWND {
    crate::init_dpi_awareness();
    // SAFETY: static strings; the caller destroys the window on this thread.
    let hwnd = unsafe {
        CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            w!("STATIC"),
            title,
            WS_POPUP,
            -30000,
            -30000,
            10,
            10,
            owner,
            None,
            None,
            None,
        )
    }
    .expect("test window");
    if shown {
        // SAFETY: the window was just created on this thread; it is not activated.
        let _ = unsafe { ShowWindow(hwnd, SW_SHOWNOACTIVATE) };
    }
    hwnd
}

#[test]
fn app_windows_lists_only_titled_unowned_visible_windows() {
    let listed = popup(w!("berth-shell listed"), None, true);
    let owned = popup(w!("berth-shell owned"), Some(listed), true);
    let hidden = popup(w!("berth-shell hidden"), None, false);
    let untitled = popup(w!(""), None, true);

    let found = app_windows(std::process::id());

    // SAFETY: all four were created above on this thread; owned first.
    unsafe {
        for hwnd in [owned, untitled, hidden, listed] {
            let _ = DestroyWindow(hwnd);
        }
    }
    let handle = |hwnd: HWND| WindowHandle(hwnd.0 as isize);
    let has = |hwnd: HWND| found.iter().any(|w| w.window == handle(hwnd));
    assert!(has(listed));
    assert!(!has(owned));
    assert!(!has(hidden));
    assert!(!has(untitled));
    let entry = found.iter().find(|w| w.window == handle(listed)).unwrap();
    assert_eq!(entry.title, "berth-shell listed");
    assert!(found.iter().all(|w| !w.title.is_empty()));
}

#[test]
fn another_process_has_no_window_of_ours() {
    // Process id 0 is the idle process, which owns no window.
    assert!(app_windows(0).is_empty());
}

#[test]
fn keystroke_actions_press_then_release_in_reverse_order() {
    assert_eq!(
        keystrokes(WindowAction::Fullscreen),
        [(VK_F11, false), (VK_F11, true)]
    );
    assert_eq!(
        keystrokes(WindowAction::Help),
        [(VK_F1, false), (VK_F1, true)]
    );
}

#[test]
fn message_and_show_actions_send_no_key() {
    for action in [
        WindowAction::Minimize,
        WindowAction::ToggleMaximize,
        WindowAction::Close,
        WindowAction::QuitApp,
    ] {
        assert!(keystrokes(action).is_empty(), "{action:?}");
    }
}

#[test]
fn keystrokes_go_only_to_the_window_in_front() {
    // SetForegroundWindow may report success and leave another window in front (bench
    // B2): the keys would reach that window.
    assert!(keys_may_go(42, Some(42)));
    assert!(!keys_may_go(42, Some(7)));
    assert!(!keys_may_go(42, None));
}

#[test]
fn the_shell_classes_are_never_targets() {
    for class in [
        "Progman",
        "WorkerW",
        "Shell_TrayWnd",
        "Shell_SecondaryTrayWnd",
    ] {
        assert!(is_shell_class(class), "{class}");
        assert!(!listed_class(class, false), "{class}");
        assert!(!listed_class(class, true), "{class}");
    }
    assert!(!is_shell_class("CabinetWClass"));
    assert!(!is_shell_class("Notepad"));
}

#[test]
fn quitting_the_shell_process_closes_its_folder_windows_only() {
    // On a File Explorer window, WM_CLOSE to every window of explorer.exe reached
    // « Program Manager » and opened « Arrêter Windows » (bench 2 review, C1).
    assert!(listed_class("CabinetWClass", true));
    assert!(!listed_class("Notepad", true));
    assert!(listed_class("Notepad", false));
}

#[test]
fn file_explorer_lists_its_folder_windows_only() {
    assert!(is_explorer(r"C:\Windows\explorer.exe"));
    assert!(is_explorer(r"C:\WINDOWS\EXPLORER.EXE"));
    assert!(!is_explorer(r"C:\Tools\myexplorer.exe"));
    assert!(!is_explorer(""));
    assert!(listed_class("CabinetWClass", true));
    for class in [
        "Progman",
        "Shell_TrayWnd",
        "ApplicationFrameWindow",
        "Notepad",
        "",
    ] {
        assert!(!listed_class(class, true), "{class}");
    }
    assert!(listed_class("ApplicationFrameWindow", false));
}

#[test]
fn the_shell_helper_windows_front_no_application() {
    // The first four were seen in the run log of 0.11.0, the first at each switch of
    // virtual desktop (Ctrl Win arrow). The bar read « Windows Explorer » over the
    // application the user was in.
    for class in [
        "VirtualDesktopHotkeySwitcher",
        "XamlExplorerHostIslandWindow",
        "LockScreenBackstopFrame",
        "Shell_LightDismissOverlay",
        "Shell_TrayWnd",
        "Shell_SecondaryTrayWnd",
        "",
    ] {
        assert!(!fronts_an_app(class, true), "{class}");
    }
}

#[test]
fn file_explorer_fronts_with_its_folders_and_dialogs() {
    // A copy in progress and a Properties sheet stay in front, and are Explorer's.
    for class in ["CabinetWClass", "OperationStatusWindow", "#32770"] {
        assert!(fronts_an_app(class, true), "{class}");
    }
    assert!(fronts_an_app("XamlExplorerHostIslandWindow", false));
    assert!(fronts_an_app("Notepad", false));
}

#[test]
fn quitting_the_shell_process_never_lists_a_shell_window() {
    let Some(shell) = shell_pid() else {
        return;
    };
    for window in quit_windows(shell) {
        assert_eq!(class_name(window.hwnd()), "CabinetWClass");
    }
}

#[test]
fn the_shell_process_lists_no_shell_window() {
    let Some(shell) = shell_pid() else {
        return;
    };
    assert!(app_windows(shell)
        .iter()
        .all(|w| !is_shell_class(&class_name(w.window.hwnd()))));
}

#[test]
fn sibling_windows_include_the_windows_of_the_same_executable() {
    let listed = popup(w!("berth-shell sibling"), None, true);
    let found = sibling_windows(WindowHandle(listed.0 as isize));
    // SAFETY: created above on this thread.
    let _ = unsafe { DestroyWindow(listed) };
    assert!(found
        .iter()
        .any(|w| w.window == WindowHandle(listed.0 as isize)));
    assert!(found
        .iter()
        .all(|w| !is_shell_class(&class_name(w.window.hwnd()))));
}

#[test]
fn is_minimized_follows_the_window_and_a_stale_one_is_not() {
    let hwnd = popup(w!("berth-shell minimized"), None, true);
    let window = WindowHandle(hwnd.0 as isize);
    let shown = is_minimized(window);
    // SAFETY: a window of this thread; SW_SHOWMINNOACTIVE minimizes without activating.
    let _ = unsafe {
        ShowWindow(
            hwnd,
            windows::Win32::UI::WindowsAndMessaging::SW_SHOWMINNOACTIVE,
        )
    };
    let minimized = is_minimized(window);
    // SAFETY: created on this thread by `popup`.
    let _ = unsafe { DestroyWindow(hwnd) };
    assert!(!shown);
    assert!(minimized);
    assert!(!is_minimized(window));
}
