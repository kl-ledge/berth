//! Glass: Windows' acrylic behind a tile or bar window, the fallback when Windows refuses
//! the accent blur of the glass surface (ADR 0004).
//!
//! The acrylic is the DWM system backdrop `DWMSBT_TRANSIENTWINDOW`. DWM draws a system
//! backdrop only while the window looks active, and a flat colour otherwise; a tile or a
//! bar is rarely the active window, so a subclass keeps its frame drawn as active. The
//! window must be the glass surface alone: DWM blurs the whole window rectangle. This
//! module never decides which surface a window wears, and never uses `SetWindowRgn`.

use windows::core::BOOL;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMSBT_AUTO, DWMSBT_TRANSIENTWINDOW, DWMWA_SYSTEMBACKDROP_TYPE,
    DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DEFAULT,
    DWMWCP_DONOTROUND, DWMWCP_ROUND, DWMWINDOWATTRIBUTE, DWM_SYSTEMBACKDROP_TYPE,
    DWM_WINDOW_CORNER_PREFERENCE,
};
use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{SendMessageW, WM_NCACTIVATE};

use crate::WindowHandle;

/// Identifies Berth's subclass among others on the same window.
const SUBCLASS_ID: usize = 0xB127;

/// How DWM draws the corners of a glass window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Corners {
    /// Windows 11's rounded corner, 8 px at 100 %: a tile.
    Round,
    /// Square: a strip along a screen edge, such as the top bar.
    Square,
}

/// The DWM attributes of a window with glass of the given corners, or without glass.
/// Without, they are the defaults a window starts with, so that an opaque window is
/// drawn as it always was.
fn attributes(glass: Option<Corners>) -> (DWM_SYSTEMBACKDROP_TYPE, DWM_WINDOW_CORNER_PREFERENCE) {
    match glass {
        Some(Corners::Round) => (DWMSBT_TRANSIENTWINDOW, DWMWCP_ROUND),
        Some(Corners::Square) => (DWMSBT_TRANSIENTWINDOW, DWMWCP_DONOTROUND),
        None => (DWMSBT_AUTO, DWMWCP_DEFAULT),
    }
}

/// The corner preference DWM is given for a window dressed with `corners`, or for a bare
/// window (`None`): the default it starts with.
pub(crate) fn corner_preference(dress: Option<Corners>) -> DWM_WINDOW_CORNER_PREFERENCE {
    attributes(dress).1
}

/// Puts acrylic behind `window` with the given corners, kept active, or takes all of it
/// away (`None`). Main thread of the window only: the subclass belongs to the window's
/// thread.
///
/// # Errors
/// Returns the first `DwmSetWindowAttribute` failure; the subclass is set or removed
/// in any case.
/// Sources: <https://learn.microsoft.com/windows/win32/api/dwmapi/ne-dwmapi-dwm_systembackdrop_type>,
/// <https://learn.microsoft.com/windows/win32/winmsg/wm-ncactivate>
pub fn set_glass(window: WindowHandle, glass: Option<Corners>) -> windows::core::Result<()> {
    let hwnd = window.hwnd();
    let on = glass.is_some();
    let (backdrop, corner) = attributes(glass);
    // SAFETY: the subclass procedure is a plain function with no reference data; the
    // message carries integers only. A stale handle makes the calls fail.
    unsafe {
        if on {
            let _ = SetWindowSubclass(hwnd, Some(keep_active), SUBCLASS_ID, 0);
        } else {
            let _ = RemoveWindowSubclass(hwnd, Some(keep_active), SUBCLASS_ID);
        }
        SendMessageW(hwnd, WM_NCACTIVATE, Some(WPARAM(usize::from(on))), None);
    }
    set_attribute(hwnd, DWMWA_SYSTEMBACKDROP_TYPE, &backdrop)?;
    set_attribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, &corner)
}

/// Draws the frame and backdrop of `window` dark or light, whatever Windows' theme.
/// Used by the bench to force a theme (`BERTH_THEME_TRIAL`).
///
/// # Errors
/// Returns the `DwmSetWindowAttribute` failure.
pub fn set_dark_frame(window: WindowHandle, dark: bool) -> windows::core::Result<()> {
    set_attribute(
        window.hwnd(),
        DWMWA_USE_IMMERSIVE_DARK_MODE,
        &BOOL::from(dark),
    )
}

fn set_attribute<T>(
    hwnd: HWND,
    attribute: DWMWINDOWATTRIBUTE,
    value: &T,
) -> windows::core::Result<()> {
    // SAFETY: DWM reads `size_of::<T>()` bytes from a reference that lives for the call.
    unsafe {
        DwmSetWindowAttribute(
            hwnd,
            attribute,
            std::ptr::from_ref(value).cast(),
            std::mem::size_of::<T>() as u32,
        )
    }
}

/// Passes every message on, but `WM_NCACTIVATE` always as "active": a click on a tile,
/// or another window taking the foreground, would otherwise drop the acrylic to its
/// flat inactive colour.
unsafe extern "system" fn keep_active(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _data: usize,
) -> LRESULT {
    let wparam = if msg == WM_NCACTIVATE {
        WPARAM(1)
    } else {
        wparam
    };
    // SAFETY: forwards the message to the next procedure of the same window.
    unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glass_is_acrylic_with_round_corners() {
        assert_eq!(
            attributes(Some(Corners::Round)),
            (DWMSBT_TRANSIENTWINDOW, DWMWCP_ROUND)
        );
    }

    #[test]
    fn square_glass_is_acrylic_that_dwm_does_not_round() {
        assert_eq!(
            attributes(Some(Corners::Square)),
            (DWMSBT_TRANSIENTWINDOW, DWMWCP_DONOTROUND)
        );
    }

    #[test]
    fn without_glass_the_window_has_its_default_attributes() {
        assert_eq!(attributes(None), (DWMSBT_AUTO, DWMWCP_DEFAULT));
    }
}
