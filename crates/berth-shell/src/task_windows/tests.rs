use super::*;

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
fn unreadable_process_is_skipped() {
    let window = WindowHandle(42);
    let notepad = r"C:\Windows\notepad.exe";
    let host = r"C:\Windows\System32\ApplicationFrameHost.exe";
    assert_eq!(identify(window, 7, None, None), None);
    assert_eq!(identify(window, 7, Some(host.into()), None), None);
    assert_eq!(
        identify(
            window,
            7,
            Some(host.into()),
            Some("Microsoft.Foo!App".into())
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
        identify(window, 7, Some(client.into()), Some(chrome.into())),
        Some(TaskWindow {
            window,
            pid: 7,
            app: AppIdentity::Aumid(chrome.into()),
        })
    );
    assert_eq!(
        identify(window, 7, Some(client.into()), None),
        Some(TaskWindow {
            window,
            pid: 7,
            app: AppIdentity::Exe(client.into()),
        })
    );
    assert_eq!(
        identify(window, 7, Some(notepad.into()), Some("Notepad".into())),
        Some(TaskWindow {
            window,
            pid: 7,
            app: AppIdentity::Exe(notepad.into()),
        })
    );
    assert_eq!(
        identify(window, 7, Some(notepad.into()), None),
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
