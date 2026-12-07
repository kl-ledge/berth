//! Creation of a bar window and of the hidden window that owns every bar and the dock.
//!
//! Only builds windows; registering the app bar and placing it is [`super`]'s job.

use berth_shell::WindowHandle;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};

use crate::windows::native_handle;

/// Start of every bar window's label; the capability `bar-*` matches it.
pub const LABEL_PREFIX: &str = "bar-";

/// Label of the hidden owner of the bars and the dock. Outside `bar-*` and `dock`, so it
/// gets no permission.
const OWNER_LABEL: &str = "owner";

/// Opens bar window `label`, hidden, and returns its handle.
///
/// The window is owned by a hidden window of the app and is given `WS_EX_NOACTIVATE`:
/// an owned window without `WS_EX_APPWINDOW` has no taskbar button and no Alt+Tab
/// entry, and a click on it leaves the foreground where it is. It does not take
/// `WS_EX_TOOLWINDOW`, which stops `WM_DPICHANGED` on Windows 11 (see `berth_shell::AppBar`).
/// Source: <https://learn.microsoft.com/windows/win32/shell/taskbar#managing-taskbar-buttons>
///
/// Closing it (Alt+F4 while a panel holds the keyboard) only folds the panel: a
/// destroyed bar would release its reservation for good, since the registry would
/// still count it.
///
/// # Errors
///
/// When Tauri cannot create the owner or the window, or read the window's handle.
pub fn create(app: &AppHandle, label: &str) -> tauri::Result<WindowHandle> {
    let owner = owner(app)?;
    let url = format!(
        "index.html?view=bar{}",
        crate::surface::theme_query(crate::surface::bench_theme())
    );
    let window = WebviewWindowBuilder::new(app, label, WebviewUrl::App(url.into()))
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
    let label = label.to_owned();
    window.on_window_event(move |event| {
        if let WindowEvent::CloseRequested { api, .. } = event {
            api.prevent_close();
            let label = label.clone();
            // Posted: the event may arrive while the bar registry is borrowed.
            super::later(&folded, move |_| super::set_panel(&label, false));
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
