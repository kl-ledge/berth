//! Creation of the dock window.
//!
//! Only builds the window; placing it is [`super`]'s job.

use berth_shell::WindowHandle;
use tauri::{AppHandle, WebviewUrl, WebviewWindowBuilder, WindowEvent};

use crate::windows::native_handle;

/// Start of the dock windows' labels, followed by a number; the capability `dock` names
/// them (`dock-*`).
pub const LABEL_PREFIX: &str = "dock-";

/// Opens the dock window labelled `label`, hidden, and returns its handle.
///
/// Built like a bar window (see `bar::window::create`): owned by the bars' hidden owner
/// and given `WS_EX_NOACTIVATE`, so it has no taskbar button and no Alt+Tab entry, and a
/// click on it leaves the foreground where it is.
/// Source: <https://learn.microsoft.com/windows/win32/shell/taskbar#managing-taskbar-buttons>
///
/// Closing it (Alt+F4) does nothing: the dock would be gone until Berth starts again,
/// while the core still places it. A change of the system theme dresses the
/// glass plates again (`glass::retheme`).
///
/// # Errors
///
/// When Tauri cannot create the owner or the window, or read the window's handle.
pub fn create(app: &AppHandle, label: &str) -> tauri::Result<WindowHandle> {
    let owner = crate::bar::owner(app)?;
    let url = url(crate::surface::bench_theme());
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
    let themed = app.clone();
    window.on_window_event(move |event| match event {
        WindowEvent::CloseRequested { api, .. } => api.prevent_close(),
        // Posted: the event may arrive while the dock is borrowed.
        WindowEvent::ThemeChanged(_) => crate::bar::later(&themed, super::retheme),
        _ => {}
    });
    Ok(handle)
}

/// The dock view's URL, with the bench's forced theme (`theme`) like the bars'.
fn url(theme: Option<&str>) -> String {
    format!("index.html?view=dock{}", crate::surface::theme_query(theme))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_forced_theme_reaches_the_dock_view() {
        assert_eq!(url(Some("light")), "index.html?view=dock&theme=light");
        assert_eq!(url(None), "index.html?view=dock");
    }
}
