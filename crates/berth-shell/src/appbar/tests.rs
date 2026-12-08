//! Tests of [`super`]: the pure helpers, the subclass on a plain window, and bench tests
//! that register real app bars.

use super::*;
use crate::desktop_layer::tests::{destroy, test_window};
use windows::Win32::Foundation::{LPARAM, RECT, WPARAM};
use windows::Win32::UI::Shell::ABN_POSCHANGED;
use windows::Win32::UI::WindowsAndMessaging::{GetWindowRect, SET_WINDOW_POS_FLAGS, SWP_NOMOVE};

fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
    RECT {
        left,
        top,
        right,
        bottom,
    }
}

#[test]
fn to_rect_turns_size_into_edges() {
    assert_eq!(to_rect((-2160, 0, 2160, 48)), rect(-2160, 0, 0, 48));
}

#[test]
fn top_edge_keeps_the_top() {
    // Another bar already holds y 0..40: QUERYPOS moves the top down and keeps the
    // old bottom, leaving 0 px.
    assert_eq!(
        keep_thickness(rect(0, 40, 3840, 40), 40, Edge::Top),
        rect(0, 40, 3840, 80)
    );
    assert_eq!(
        keep_thickness(rect(-2160, 0, 0, 48), 48, Edge::Top),
        rect(-2160, 0, 0, 48)
    );
}

#[test]
fn bottom_edge_keeps_the_bottom() {
    // QUERYPOS leaves the bottom where it is and may move the top up.
    assert_eq!(
        keep_thickness(rect(0, 2000, 3840, 2160), 85, Edge::Bottom),
        rect(0, 2075, 3840, 2160)
    );
}

#[test]
fn notices_are_decoded_from_the_callback_arguments() {
    assert_eq!(decode_notice(1, 0), Some(AppBarNotice::PosChanged));
    assert_eq!(
        decode_notice(2, 1),
        Some(AppBarNotice::FullscreenApp { open: true })
    );
    assert_eq!(
        decode_notice(2, 0),
        Some(AppBarNotice::FullscreenApp { open: false })
    );
    // ABN_STATECHANGE and ABN_WINDOWARRANGE.
    assert_eq!(decode_notice(0, 0), None);
    assert_eq!(decode_notice(3, 1), None);
}

#[test]
#[ignore = "bench: needs the owner's desktop"]
fn register_from_another_thread_fails() {
    let window = crate::desktop_layer::tests::test_window(0, (0, 0, 10, 10));
    let result = std::thread::spawn(move || AppBar::register(window, Edge::Top, |_| {}).err())
        .join()
        .expect("thread");
    crate::desktop_layer::tests::destroy(window);
    assert!(result.is_some());
}

/// Never registers an app bar, but creates a window; `Drop` then sends an
/// `ABM_REMOVE` for a window the shell does not know.
#[test]
#[ignore = "bench: needs the owner's desktop"]
fn the_bar_can_be_dropped_from_inside_its_notice() {
    use std::cell::RefCell;
    use windows::Win32::UI::WindowsAndMessaging::SendMessageW;

    thread_local! {
        static SLOT: RefCell<Option<AppBar>> = const { RefCell::new(None) };
        static DROPPED: Cell<bool> = const { Cell::new(false) };
    }
    let window = crate::desktop_layer::tests::test_window(0, (0, 0, 10, 10));
    let bar = AppBar::subclass(window, Edge::Top, |_| {
        let bar = SLOT.with_borrow_mut(Option::take);
        DROPPED.set(bar.is_some());
        drop(bar);
    })
    .expect("subclass");
    let message = bar.state.callback_message;
    SLOT.set(Some(bar));
    // SAFETY: a window of this thread; the subclass runs inside this call.
    unsafe {
        SendMessageW(
            window.hwnd(),
            message,
            Some(WPARAM(ABN_POSCHANGED as usize)),
            Some(LPARAM(0)),
        )
    };
    crate::desktop_layer::tests::destroy(window);
    assert!(DROPPED.get());
    assert!(SLOT.with_borrow(Option::is_none));
}

fn primary() -> crate::Monitor {
    crate::monitors()
        .into_iter()
        .find(|m| m.primary)
        .expect("primary")
}

#[test]
#[ignore = "bench: needs the owner's desktop"]
fn reserving_moves_the_work_area_and_dropping_releases_it() {
    let before = primary();
    let (x, y, width, _) = before.bounds;
    let window = crate::desktop_layer::tests::test_window(0, (x, y, width, 40));
    let bar = AppBar::register(window, Edge::Top, |_| {}).expect("register");
    let granted = bar.set_rect((x, y, width, 40));
    let reserved = primary().work;
    drop(bar);
    let released = primary().work;
    crate::desktop_layer::tests::destroy(window);
    assert_eq!(granted, (x, y, width, 40));
    assert_eq!(reserved.1, y + 40);
    assert_eq!(released, before.work);
}

/// The window's rectangle: (x, y, width, height).
fn window_rect(window: WindowHandle) -> (i32, i32, i32, i32) {
    let mut r = RECT::default();
    // SAFETY: `r` is a valid out-pointer; the window is alive.
    unsafe { GetWindowRect(window.hwnd(), &mut r) }.expect("rect");
    crate::monitors::rect_tuple(&r)
}

/// The flags of a plain move or resize.
fn moving() -> SET_WINDOW_POS_FLAGS {
    SWP_NOACTIVATE | SWP_NOZORDER
}

#[test]
fn a_move_keeps_the_granted_origin_and_a_resize_goes_through() {
    let window = test_window(0, (0, 0, 200, 40));
    let bar = AppBar::subclass(window, Edge::Top, |_| {}).expect("subclass");
    bar.state.origin.set(Some((0, 0)));
    // What Windows did after a quick relaunch or a hot resize: it moved the bar down.
    set_window_pos(window, None, (0, 40, 200, 40), moving());
    let moved = window_rect(window);
    // A panel opening: the height grows, the origin stays.
    set_window_pos(window, None, (0, 0, 200, 640), moving() | SWP_NOMOVE);
    let grown = window_rect(window);
    // A move and a resize at once: the size goes through, the origin is kept.
    set_window_pos(window, None, (30, 60, 200, 60), moving());
    let both = window_rect(window);
    drop(bar);
    destroy(window);
    assert_eq!(moved, (0, 0, 200, 40));
    assert_eq!(grown, (0, 0, 200, 640));
    assert_eq!(both, (0, 0, 200, 60));
}

#[test]
fn place_moves_the_window_and_pins_its_new_origin() {
    let window = test_window(0, (0, 0, 200, 40));
    let bar = AppBar::subclass(window, Edge::Bottom, |_| {}).expect("subclass");
    // The dock: placed at rest, then raised onto its taller hover rectangle.
    bar.place((100, 2075, 300, 85));
    let rest = window_rect(window);
    bar.place((100, 1995, 300, 165));
    let hover = window_rect(window);
    // What Explorer did to a bottom bar shown after being placed: it moved it up.
    set_window_pos(window, None, (100, 1910, 300, 165), moving());
    let moved = window_rect(window);
    drop(bar);
    destroy(window);
    assert_eq!(rest, (100, 2075, 300, 85));
    assert_eq!(hover, (100, 1995, 300, 165));
    assert_eq!(moved, (100, 1995, 300, 165));
}

#[test]
fn before_any_grant_a_move_goes_through() {
    let window = test_window(0, (0, 0, 200, 40));
    let bar = AppBar::subclass(window, Edge::Top, |_| {}).expect("subclass");
    set_window_pos(window, None, (0, 40, 200, 40), moving());
    let moved = window_rect(window);
    drop(bar);
    destroy(window);
    assert_eq!(moved, (0, 40, 200, 40));
}

#[test]
#[ignore = "bench: needs the owner's desktop"]
fn a_registered_bar_keeps_its_granted_origin_through_moves_and_resizes() {
    let (x, y, width, _) = primary().bounds;
    let window = test_window(0, (x, y, width, 40));
    let bar = AppBar::register(window, Edge::Top, |_| {}).expect("register");
    let granted = bar.set_rect((x, y, width, 40));
    set_window_pos(window, None, (x, y + 40, width, 40), moving());
    let moved = window_rect(window);
    set_window_pos(window, None, (x, y, width, 640), moving() | SWP_NOMOVE);
    let grown = window_rect(window);
    drop(bar);
    destroy(window);
    assert_eq!(granted, (x, y, width, 40));
    assert_eq!(moved, (x, y, width, 40));
    assert_eq!(grown, (x, y, width, 640));
}
