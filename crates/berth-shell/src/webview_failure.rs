//! Tells when the page of a WebView2 view died, and keeps Edge from saying so in its place.

use std::io;

use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2Controller, COREWEBVIEW2_PROCESS_FAILED_KIND,
    COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED,
    COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED,
};
use webview2_com::ProcessFailedEventHandler;

/// What ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gone {
    /// The process of the page: the view can load it again.
    Page,
    /// The browser with all its views: they are of no use any more.
    Browser,
}

/// Leaves the view of `controller` empty when its page ends, instead of Edge's error page.
/// Source: <https://learn.microsoft.com/microsoft-edge/webview2/reference/win32/icorewebview2settings#put_isbuiltinerrorpageenabled>
///
/// # Errors
///
/// What WebView2 answers.
pub fn hide_error_page(controller: &ICoreWebView2Controller) -> io::Result<()> {
    // SAFETY: calls on a live COM object, on its own thread as every call on a view.
    unsafe {
        let settings = controller.CoreWebView2()?.Settings()?;
        settings.SetIsBuiltInErrorPageEnabled(false)?;
    }
    Ok(())
}

/// Calls `gone` when the process of the page of `controller`, or the whole browser, ended by
/// itself; a frame of another process that ends does not count. Call it on the thread that made
/// the view, where `gone` runs too, inside WebView2's own call: it must not close the view.
/// Source: <https://learn.microsoft.com/microsoft-edge/webview2/reference/win32/icorewebview2#add_processfailed>
///
/// # Errors
///
/// What WebView2 answers.
pub fn on_page_gone(
    controller: &ICoreWebView2Controller,
    gone: impl Fn(Gone) + 'static,
) -> io::Result<()> {
    let handler = ProcessFailedEventHandler::create(Box::new(move |_, failure| {
        let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
        if let Some(failure) = failure {
            // SAFETY: a live event of WebView2, and a place of ours for its answer.
            unsafe { failure.ProcessFailedKind(&mut kind)? };
            if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED {
                gone(Gone::Page);
            } else if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED {
                gone(Gone::Browser);
            }
        }
        Ok(())
    }));
    let mut token = 0;
    // SAFETY: calls on a live COM object, on its own thread as the caller promises; WebView2
    // keeps the handler for as long as the view.
    unsafe {
        controller
            .CoreWebView2()?
            .add_ProcessFailed(&handler, &mut token)?;
    }
    Ok(())
}
