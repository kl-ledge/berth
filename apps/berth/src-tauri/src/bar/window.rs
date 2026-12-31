//! Creation of a bar window and of the hidden window that owns every bar and the dock.
//!
//! Only builds windows; registering the app bar and placing it is [`super`]'s job.

use berth_core::layout::MonitorId;
use berth_shell::WindowHandle;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};

use crate::windows::native_handle;

/// Start of every bar window's label; the capability `bar-*` matches it.
pub const LABEL_PREFIX: &str = "bar-";

/// Label of the hidden owner of the bars and the dock. Outside `bar-*` and `dock`, so it
/// gets no permission.
const OWNER_LABEL: &str = "owner";

/// Opens bar window `label` for `monitor`, hidden, and returns its handle. The page gets
/// the monitor's id in its address (`monitor=`), to pick its own screen's brightness
/// from the snapshot.
///
/// The window is owned by a hidden window of the app and is given `WS_EX_NOACTIVATE`:
/// an owned window without `WS_EX_APPWINDOW` has no taskbar button and no Alt+Tab
/// entry, and a click on it leaves the foreground where it is. It does not take
/// `WS_EX_TOOLWINDOW`, which stops `WM_DPICHANGED` on Windows 11 (see `berth_shell::AppBar`).
/// Source: <https://learn.microsoft.com/windows/win32/shell/taskbar#managing-taskbar-buttons>
///
/// Closing it (Alt+F4) is refused and closes the panel instead: a destroyed bar would
/// release its reservation for good, since the registry would still count it.
///
/// # Errors
///
/// When Tauri cannot create the owner or the window, or read the window's handle.
pub fn create(app: &AppHandle, label: &str, monitor: &MonitorId) -> tauri::Result<WindowHandle> {
    let owner = owner(app)?;
    let url = format!(
        "index.html?view=bar&monitor={}{}",
        query_value(&monitor.0),
        crate::surface::theme_query(crate::surface::bench_theme())
    );
    let window = WebviewWindowBuilder::new(app, label, WebviewUrl::App(url.into()))
        .general_autofill_enabled(false)
        .initialization_script_for_all_frames(crate::external::serve::NO_WEBRTC)
        .title("Berth")
        .owner(&owner)?
        .transparent(true)
        .decorations(false)
        .shadow(false)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        .visible(false)
        .build()?;
    let handle = native_handle(&window)?;
    berth_shell::set_no_activate(handle, true);
    let folded = app.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::CloseRequested { api, .. } = event {
            api.prevent_close();
            // Posted: the event may arrive while the bar registry is borrowed.
            super::later(&folded, |app| {
                crate::panel::close(app, crate::bar::Choice::Dismiss);
            });
        }
    });
    Ok(handle)
}

/// The hidden owner of the bars and the dock, created on first use and never shown. It
/// refuses to close: Windows destroys owned windows with their owner, every bar included.
/// Source: <https://learn.microsoft.com/windows/win32/winmsg/window-features#owned-windows>
pub(crate) fn owner(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    if let Some(owner) = app.get_webview_window(OWNER_LABEL) {
        return Ok(owner);
    }
    let owner = WebviewWindowBuilder::new(
        app,
        OWNER_LABEL,
        WebviewUrl::App("index.html?view=none".into()),
    )
    .general_autofill_enabled(false)
    .initialization_script_for_all_frames(crate::external::serve::NO_WEBRTC)
    .title("Berth")
    .decorations(false)
    .skip_taskbar(true)
    .focused(false)
    .visible(false)
    .build()?;
    owner.on_window_event(|event| {
        if let WindowEvent::CloseRequested { api, .. } = event {
            api.prevent_close();
        }
    });
    Ok(owner)
}

/// `value` percent-encoded for a query string: every byte but the unreserved characters
/// of RFC 3986. A monitor id, a device interface path such as
/// `\\?\DISPLAY#GSM5B08#5&1a&0&UID4353#{…}`, holds `#` and `&`, which would cut the
/// value short.
/// Source: <https://www.rfc-editor.org/rfc/rfc3986#section-2.3>
fn query_value(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_monitor_id_is_encoded_for_the_query() {
        assert_eq!(
            query_value(r"\\.\DISPLAY1 #2&a"),
            "%5C%5C.%5CDISPLAY1%20%232%26a"
        );
        assert_eq!(query_value("Az09-_.~"), "Az09-_.~");
        assert_eq!(query_value("é"), "%C3%A9");
    }
}
