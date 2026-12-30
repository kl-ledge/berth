use windows::core::w;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, GetWindowRect, ShowWindow, SW_SHOWNOACTIVATE, WS_BORDER,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_OVERLAPPEDWINDOW,
};

use super::*;

/// A shown, resizable, captioned window of this process at `rect`, which never takes
/// the foreground from the owner's windows; destroy it with [`destroy`].
fn framed_window(rect: (i32, i32, i32, i32)) -> WindowHandle {
    crate::init_dpi_awareness();
    let (x, y, width, height) = rect;
    // SAFETY: static strings, no parent; destroyed by the test on this thread.
    let hwnd = unsafe {
        CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            w!("STATIC"),
            w!("berth-shell placement test"),
            WS_OVERLAPPEDWINDOW,
            x,
            y,
            width,
            height,
            None,
            None,
            None,
            None,
        )
    }
    .expect("test window");
    // SAFETY: the window was just created on this thread.
    let _ = unsafe { ShowWindow(hwnd, SW_SHOWNOACTIVATE) };
    WindowHandle(hwnd.0 as isize)
}

fn destroy(window: WindowHandle) {
    // SAFETY: created by `framed_window` on this thread.
    let _ = unsafe { DestroyWindow(window.hwnd()) };
}

fn inside(inner: (i32, i32, i32, i32), outer: (i32, i32, i32, i32)) -> bool {
    inner.0 >= outer.0
        && inner.1 >= outer.1
        && inner.0 + inner.2 <= outer.0 + outer.2
        && inner.1 + inner.3 <= outer.1 + outer.3
}

#[test]
fn geometry_of_a_window_of_ours_has_a_frame_inside_its_rect() {
    let window = framed_window((200, 200, 400, 300));
    let geometry = window_geometry(window);
    destroy(window);
    let geometry = geometry.expect("geometry of a live window");
    assert_eq!(geometry.window, (200, 200, 400, 300));
    assert!(inside(geometry.frame, geometry.window), "{geometry:?}");
    // The resize borders are invisible: DWM's frame is narrower than the window rect.
    assert!(geometry.frame.2 < geometry.window.2, "{geometry:?}");
    assert!(geometry.resizable);
    assert!(!geometry.maximized);
}

#[test]
fn a_popup_without_thick_frame_is_not_resizable() {
    let window = crate::desktop_layer::tests::test_window(0, (0, 0, 50, 40));
    let geometry = window_geometry(window);
    crate::desktop_layer::tests::destroy(window);
    let geometry = geometry.expect("geometry of a live window");
    assert!(!geometry.resizable);
    assert_eq!(geometry.frame, geometry.window);
}

#[test]
fn a_destroyed_window_has_no_geometry() {
    let window = framed_window((200, 200, 100, 100));
    destroy(window);
    assert_eq!(window_geometry(window), None);
}

#[test]
fn our_own_window_is_placeable_only_when_named() {
    let window = framed_window((200, 200, 400, 300));
    let unnamed = placeable(window, None);
    let another = placeable(window, Some(WindowHandle(window.0 + 1)));
    let named = placeable(window, Some(window));
    destroy(window);
    assert!(!unnamed);
    assert!(!another);
    assert!(named);
}

#[test]
fn a_destroyed_window_is_not_placeable() {
    let window = framed_window((200, 200, 100, 100));
    destroy(window);
    assert!(!placeable(window, None));
    assert!(!placeable(window, Some(window)));
}

#[test]
fn only_a_full_caption_counts_as_a_title_bar() {
    assert!(has_caption(WS_OVERLAPPEDWINDOW.0));
    assert!(!has_caption(WS_BORDER.0));
    assert!(!has_caption(0));
}

#[test]
fn moving_a_window_of_ours_sets_its_outer_rect() {
    let window = framed_window((200, 200, 400, 300));
    move_window(window, (240, 260, 420, 330), false);
    let mut rect = Default::default();
    // SAFETY: `rect` is a RECT owned by this frame; the window is alive.
    let read = unsafe { GetWindowRect(window.hwnd(), &mut rect) };
    destroy(window);
    read.expect("window rect");
    assert_eq!(rect_tuple(&rect), (240, 260, 420, 330));
}

#[test]
fn a_shown_window_has_its_visible_frame_in_front() {
    let window = framed_window((200, 200, 400, 300));
    let frame = front_frame(window);
    let geometry = window_geometry(window);
    destroy(window);
    assert_eq!(frame, geometry.map(|g| g.frame));
}

#[test]
fn a_hidden_minimized_or_destroyed_window_has_no_frame_in_front() {
    use windows::Win32::UI::WindowsAndMessaging::{SW_HIDE, SW_SHOWMINNOACTIVE};
    let window = framed_window((200, 200, 400, 300));
    // SAFETY: the window was created on this thread and is alive.
    let _ = unsafe { ShowWindow(window.hwnd(), SW_SHOWMINNOACTIVE) };
    let minimized = front_frame(window);
    // SAFETY: as above.
    let _ = unsafe { ShowWindow(window.hwnd(), SW_HIDE) };
    let hidden = front_frame(window);
    destroy(window);
    assert_eq!((minimized, hidden, front_frame(window)), (None, None, None));
}

#[test]
fn the_desktop_has_no_frame_in_front() {
    use windows::Win32::UI::WindowsAndMessaging::GetShellWindow;
    // SAFETY: takes no arguments.
    let shell = unsafe { GetShellWindow() };
    if !shell.is_invalid() {
        assert_eq!(front_frame(WindowHandle(shell.0 as isize)), None);
    }
}

#[test]
fn a_minimized_window_rests_where_it_reopens() {
    use windows::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_SHOWMINNOACTIVE};
    let window = crate::desktop_layer::tests::test_window(0, (120, 140, 284, 150));
    crate::show(window);
    let open = resting_place(window).expect("open");
    // SAFETY: a live window of this thread.
    let _ = unsafe { ShowWindow(window.hwnd(), SW_SHOWMINNOACTIVE) };
    let minimized = (crate::is_minimized(window), resting_place(window));
    crate::desktop_layer::tests::destroy(window);
    assert_eq!(open.rect, (120, 140, 284, 150));
    let reopens = RestingPlace {
        minimized: true,
        ..open
    };
    assert_eq!(minimized, (true, Some(reopens)));
}

#[test]
fn workspace_coordinates_count_from_the_work_area() {
    // A bar reserves the top 40 px of a screen on the right of the primary.
    let (bounds, work) = ((1920, 0, 1920, 1080), (1920, 40, 1920, 1040));
    assert_eq!(
        from_workspace((2000, 60, 800, 600), bounds, work),
        (2000, 100, 800, 600)
    );
}
