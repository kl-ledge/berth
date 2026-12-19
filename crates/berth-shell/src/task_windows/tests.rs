use super::*;
use crate::elevation_prompt::consent_path;

const PLAIN: WindowTraits = WindowTraits {
    visible: true,
    cloaked: false,
    owned: false,
    tool: false,
    app_window: false,
    no_activate: false,
    titled: true,
};

#[test]
fn plain_top_level_window_shows() {
    assert!(shows_in_taskbar(PLAIN));
    assert!(!shows_in_taskbar(WindowTraits {
        visible: false,
        ..PLAIN
    }));
}

#[test]
fn tool_window_is_hidden_unless_app_window() {
    let tool = WindowTraits {
        tool: true,
        ..PLAIN
    };
    assert!(!shows_in_taskbar(tool));
    assert!(shows_in_taskbar(WindowTraits {
        app_window: true,
        ..tool
    }));
    assert!(!shows_in_taskbar(WindowTraits {
        no_activate: true,
        ..PLAIN
    }));
}

#[test]
fn owned_dialog_is_hidden() {
    let owned = WindowTraits {
        owned: true,
        ..PLAIN
    };
    assert!(!shows_in_taskbar(owned));
    assert!(shows_in_taskbar(WindowTraits {
        app_window: true,
        ..owned
    }));
}

#[test]
fn cloaked_or_untitled_window_is_hidden() {
    let app = WindowTraits {
        app_window: true,
        ..PLAIN
    };
    assert!(!shows_in_taskbar(WindowTraits {
        cloaked: true,
        ..app
    }));
    assert!(!shows_in_taskbar(WindowTraits {
        titled: false,
        ..app
    }));
}

#[test]
fn an_unreadable_prompt_is_listed_as_consent() {
    let window = WindowHandle(42);
    assert_eq!(
        identify(window, 7, None, None, true),
        Some(TaskWindow {
            window,
            pid: 7,
            app: AppIdentity::Exe(consent_path()),
        })
    );
    assert_eq!(identify(window, 7, None, None, false), None);
}

#[test]
fn unreadable_process_is_skipped() {
    let window = WindowHandle(42);
    let notepad = r"C:\Windows\notepad.exe";
    let host = r"C:\Windows\System32\ApplicationFrameHost.exe";
    assert_eq!(identify(window, 7, None, None, false), None);
    assert_eq!(identify(window, 7, Some(host.into()), None, false), None);
    assert_eq!(
        identify(
            window,
            7,
            Some(host.into()),
            Some("Microsoft.Foo!App".into()),
            false
        ),
        Some(TaskWindow {
            window,
            pid: 7,
            app: AppIdentity::Aumid("Microsoft.Foo!App".into()),
        })
    );
    let client = r"C:\Program Files\WSL\msrdc.exe";
    let chrome = "Microsoft.RemoteApp.UYk5r6roYQnI8Ro+IHniptjcYJkhIH3P2UN5OGwzEvY=";
    assert_eq!(
        identify(window, 7, Some(client.into()), Some(chrome.into()), false),
        Some(TaskWindow {
            window,
            pid: 7,
            app: AppIdentity::Aumid(chrome.into()),
        })
    );
    assert_eq!(
        identify(window, 7, Some(client.into()), None, false),
        Some(TaskWindow {
            window,
            pid: 7,
            app: AppIdentity::Exe(client.into()),
        })
    );
    assert_eq!(
        identify(
            window,
            7,
            Some(notepad.into()),
            Some("Notepad".into()),
            false
        ),
        Some(TaskWindow {
            window,
            pid: 7,
            app: AppIdentity::Exe(notepad.into()),
        })
    );
    assert_eq!(
        identify(window, 7, Some(notepad.into()), None, false),
        Some(TaskWindow {
            window,
            pid: 7,
            app: AppIdentity::Exe(notepad.into()),
        })
    );
}

#[test]
fn this_process_windows_are_not_listed() {
    use windows::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_SHOWNOACTIVATE};

    let window = crate::desktop_layer::tests::test_window(0, (0, 0, 10, 10));
    // SAFETY: the test's own window, shown without taking the foreground.
    let _ = unsafe { ShowWindow(window.hwnd(), SW_SHOWNOACTIVATE) };
    let would_show = shows_in_taskbar(traits(window.hwnd()));
    let listed = task_windows();
    let handles = listed_handles();
    crate::desktop_layer::tests::destroy(window);
    assert!(would_show, "the test window must be one the taskbar shows");
    assert!(listed.iter().all(|w| w.pid != std::process::id()));
    assert!(!handles.contains(&window.0));
}

#[test]
fn own_windows_are_listed_only_when_named() {
    const OWN: u32 = 40;
    assert!(may_list(7, OWN, false));
    assert!(!may_list(OWN, OWN, false));
    assert!(may_list(OWN, OWN, true));
    assert!(!may_list(0, OWN, true));
}

#[test]
fn a_named_window_of_this_process_is_listed_and_no_other() {
    use windows::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_SHOWNOACTIVATE};

    let named = crate::desktop_layer::tests::test_window(0, (0, 0, 10, 10));
    let other = crate::desktop_layer::tests::test_window(0, (20, 0, 10, 10));
    for window in [named, other] {
        // SAFETY: the test's own windows, shown without taking the foreground.
        let _ = unsafe { ShowWindow(window.hwnd(), SW_SHOWNOACTIVATE) };
    }
    let listed = task_windows_with(&[named]);
    crate::desktop_layer::tests::destroy(named);
    crate::desktop_layer::tests::destroy(other);
    let own: Vec<WindowHandle> = listed
        .iter()
        .filter(|w| w.pid == std::process::id())
        .map(|w| w.window)
        .collect();
    assert_eq!(own, vec![named]);
}
