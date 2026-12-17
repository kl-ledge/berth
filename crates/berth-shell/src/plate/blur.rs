//! A plate's see-through background: DWM composes it with per-pixel alpha, so its black
//! background is see-through and only the glass shows.
//! Source: <https://learn.microsoft.com/windows/win32/api/dwmapi/nf-dwmapi-dwmenableblurbehindwindow>

use std::io;

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Dwm::{
    DwmEnableBlurBehindWindow, DWM_BB_BLURREGION, DWM_BB_ENABLE, DWM_BLURBEHIND,
};
use windows::Win32::Graphics::Gdi::{CreateRectRgn, DeleteObject};

/// Turns DWM's per-pixel alpha composition of `hwnd` on: blur-behind over an empty
/// region, so the background is see-through and DWM blurs nothing itself.
pub(super) fn blur_behind(hwnd: HWND) -> io::Result<()> {
    // SAFETY: the region lives until DWM has copied it, then is deleted; the structure
    // is a reference that lives for the call.
    unsafe {
        let empty = CreateRectRgn(0, 0, -1, -1);
        let blur = DWM_BLURBEHIND {
            dwFlags: DWM_BB_ENABLE | DWM_BB_BLURREGION,
            fEnable: true.into(),
            hRgnBlur: empty,
            fTransitionOnMaximized: false.into(),
        };
        let result = DwmEnableBlurBehindWindow(hwnd, &blur);
        let _ = DeleteObject(empty.into());
        result.map_err(io::Error::from)
    }
}
