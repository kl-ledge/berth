//! Makes a WebView2 view read its monitor's scale again.
//!
//! WebView2 follows its window's monitor scale itself (`ShouldDetectMonitorScaleChanges`,
//! on by default): a move between screens of different scales, hidden or shown, changes
//! its `RasterizationScale` and the page's `devicePixelRatio` (probe of 2026-12-23 on the
//! owner's 100 % and 125 % screens). After a wake that took a screen away and back, a dock
//! view kept drawing at 100 % on the 125 % screen until Berth restarted. While detection
//! is on, `SetRasterizationScale` is ignored (same probe); turning detection off then on
//! makes WebView2 read the monitor again at once, text scaling included, which no value
//! computed here would carry.
//! Source: <https://learn.microsoft.com/microsoft-edge/webview2/reference/win32/icorewebview2controller3>

use std::io;

use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2Controller, ICoreWebView2Controller3,
};
use windows::core::Interface;

/// Turns the monitor scale detection of `controller` off then on, so that the view takes
/// its monitor's scale again. Call it on the thread that owns the view.
///
/// # Errors
///
/// When the WebView2 runtime has no `ICoreWebView2Controller3` or refuses a change.
pub fn redetect_scale(controller: &ICoreWebView2Controller) -> io::Result<()> {
    let controller: ICoreWebView2Controller3 = controller.cast()?;
    // SAFETY: COM calls on a live controller that the caller holds, on its thread, with
    // plain booleans.
    unsafe {
        controller.SetShouldDetectMonitorScaleChanges(false)?;
        controller.SetShouldDetectMonitorScaleChanges(true)?;
    }
    Ok(())
}
