//! What an animation of Berth's own windows asks of Windows: whether the person wants
//! animations at all, and the pace of the screen's frames.
//!
//! It moves no window and decides nothing: the app reads these and runs its animation.

use std::ffi::c_void;

use windows::core::BOOL;
use windows::Win32::Graphics::Dwm::DwmFlush;
use windows::Win32::UI::WindowsAndMessaging::{
    SystemParametersInfoW, SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
};

use crate::log::log_line;

/// Whether Windows' « Animation effects » (Settings › Accessibility › Visual effects) is
/// on; `None` when Windows will not say.
///
/// That is `SPI_GETCLIENTAREAANIMATION`, the switch Windows documents for animations
/// inside applications. Chromium derives `prefers-reduced-motion` on Windows from the same
/// value, so a view and a native animation obey one setting.
/// Sources: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-systemparametersinfow>,
/// <https://source.chromium.org/chromium/chromium/src/+/main:ui/gfx/animation/animation_win.cc>
pub fn animations_enabled() -> Option<bool> {
    let mut on = BOOL::default();
    // SPI_GETCLIENTAREAANIMATION: pvParam points to a BOOL that receives the state.
    // SAFETY: `on` is a BOOL owned by this frame and outlives the call.
    let read = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some(&mut on as *mut BOOL as *mut c_void),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    match read {
        Ok(()) => Some(on.as_bool()),
        Err(error) => {
            log_line(&format!("motion: animation setting unreadable: {error}"));
            None
        }
    }
}

/// Blocks until DWM presents its next frame; returns false when it cannot wait (the
/// caller then paces itself).
///
/// An animation stepped on DWM's frames moves once per refresh, whatever the screen's
/// rate, instead of drifting against it like a fixed timer.
/// Source: <https://learn.microsoft.com/windows/win32/api/dwmapi/nf-dwmapi-dwmflush>
pub fn wait_for_frame() -> bool {
    // SAFETY: no argument; the call only blocks this thread.
    unsafe { DwmFlush() }.is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_animation_setting_can_be_read() {
        assert!(animations_enabled().is_some());
    }
}
