//! Lets a window pass clicks through to whatever is under it.
//!
//! Click-through is the pair `WS_EX_LAYERED | WS_EX_TRANSPARENT`. Either flag alone
//! still takes the hit. This module never decides when.
//! Source: <https://learn.microsoft.com/windows/win32/winmsg/extended-window-styles>

use windows::Win32::Foundation::COLORREF;
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowLongPtrW, SetLayeredWindowAttributes, SetWindowLongPtrW, GWL_EXSTYLE, LWA_ALPHA,
    WS_EX_LAYERED, WS_EX_TRANSPARENT,
};

use crate::WindowHandle;

/// Makes `window` pass clicks through (`through`) or take them again.
///
/// Taking clicks clears only `WS_EX_TRANSPARENT`; `WS_EX_LAYERED` stays once added, so
/// the window is not taken in and out of layering at each crossing of the shell.
/// tao's transparent window is not layered to begin with: it draws through
/// `DwmEnableBlurBehindWindow` on an empty region (tao 0.38,
/// `platform_impl/windows/window.rs`, `on_create`). Whether it keeps its per-pixel
/// alpha once layered with one constant alpha is not measured yet (ADR 0007).
///
/// tao writes the whole extended style from its own flags when one of them changes
/// (`window_state.rs`, `apply_diff`), which drops these two flags; hence the live read.
///
/// Reads the window's live extended style each time and writes only when it differs,
/// so it is cheap to call on every check and puts right a style that something else
/// (the window library) rewrote.
pub fn set_click_through(window: WindowHandle, through: bool) {
    let hwnd = window.hwnd();
    // SAFETY: style reads and writes on a window handle touch no memory of ours; a stale
    // handle fails, or affects whatever window now has this value.
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let wanted = click_through_style(style, through);
        if wanted == style {
            return;
        }
        let was_layered = style as u32 & WS_EX_LAYERED.0 == WS_EX_LAYERED.0;
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, wanted);
        // A window given `WS_EX_LAYERED` stays invisible until this call. A window that
        // was already layered keeps the attributes it has: setting them again replaces
        // its per-pixel alpha with one alpha for the whole window.
        // Source: <https://learn.microsoft.com/windows/win32/winmsg/window-features#layered-windows>
        if through && !was_layered {
            let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA);
        }
        // No SetWindowPos: hit testing reads the extended style directly, and a frame
        // change makes the window library resize the window, which is the jump this avoids.
    }
}

/// Extended style with click-through added or with `WS_EX_TRANSPARENT` removed.
fn click_through_style(style: isize, through: bool) -> isize {
    let layered = WS_EX_LAYERED.0 as isize;
    let transparent = WS_EX_TRANSPARENT.0 as isize;
    if through {
        style | layered | transparent
    } else {
        style & !transparent
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desktop_layer::tests::{destroy, test_window};
    use windows::Win32::UI::WindowsAndMessaging::WS_EX_NOACTIVATE;

    #[test]
    fn click_through_adds_both_flags_and_clearing_keeps_layered() {
        let base = WS_EX_NOACTIVATE.0 as isize;
        let on = click_through_style(base, true) as u32;
        let pair = WS_EX_LAYERED.0 | WS_EX_TRANSPARENT.0;
        assert_eq!(on & pair, pair);
        assert_eq!(on & WS_EX_NOACTIVATE.0, WS_EX_NOACTIVATE.0);
        let off = click_through_style(on as isize, false) as u32;
        assert_eq!(off & WS_EX_TRANSPARENT.0, 0);
        assert_eq!(off & WS_EX_LAYERED.0, WS_EX_LAYERED.0);
        assert_eq!(off & WS_EX_NOACTIVATE.0, WS_EX_NOACTIVATE.0);
        // Asking again for the state the style already has changes nothing, so the
        // live style can be checked on every cursor move without a write.
        assert_eq!(click_through_style(on as isize, true) as u32, on);
        assert_eq!(click_through_style(off as isize, false) as u32, off);
    }

    #[test]
    fn set_click_through_adds_the_pair_then_drops_only_transparent() {
        let window = test_window(WS_EX_NOACTIVATE.0, (0, 0, 40, 20));
        set_click_through(window, true);
        // SAFETY: reads a style of a live window.
        let on = unsafe { GetWindowLongPtrW(window.hwnd(), GWL_EXSTYLE) } as u32;
        set_click_through(window, false);
        // SAFETY: as above.
        let off = unsafe { GetWindowLongPtrW(window.hwnd(), GWL_EXSTYLE) } as u32;
        destroy(window);
        let pair = WS_EX_LAYERED.0 | WS_EX_TRANSPARENT.0;
        assert_eq!(on & pair, pair);
        assert_eq!(off & WS_EX_TRANSPARENT.0, 0);
        assert_eq!(off & WS_EX_LAYERED.0, WS_EX_LAYERED.0);
        assert_eq!(off & WS_EX_NOACTIVATE.0, WS_EX_NOACTIVATE.0);
    }
}
