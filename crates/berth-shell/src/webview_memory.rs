//! Asks WebView2 to keep a view in less memory.

use std::io;

use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2Controller, ICoreWebView2_19, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
};
use windows::core::Interface;

/// Has the view of `controller` use as little memory as it can, or as much as it wants again.
/// Its scripts go on running, maybe slower. Call it on the thread that made the view.
/// Source: <https://learn.microsoft.com/microsoft-edge/webview2/reference/win32/icorewebview2_19>
///
/// # Errors
///
/// What WebView2 answers, such as when its runtime is too old.
pub fn set_low_memory(controller: &ICoreWebView2Controller, low: bool) -> io::Result<()> {
    let level = if low {
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
    } else {
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
    };
    // SAFETY: calls on a live COM object, on its own thread as the caller promises.
    unsafe {
        let view: ICoreWebView2_19 = controller.CoreWebView2()?.cast()?;
        view.SetMemoryUsageTargetLevel(level)?;
    }
    Ok(())
}
