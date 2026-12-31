//! Creation of the status bubble's window.
//!
//! Only builds the window; what it shows, where and when is [`super`]'s job.

use berth_shell::WindowHandle;
use tauri::{AppHandle, WebviewUrl, WebviewWindowBuilder, WindowEvent};

use crate::windows::native_handle;

/// The window's label; the capability `status-tip` names it.
pub const LABEL: &str = "status-tip";

/// Opens the status bubble's window, hidden, and returns its handle.
///
/// Built like the preview's (see `preview::window::create`): owned by the bars' hidden
/// owner and given `WS_EX_NOACTIVATE`, so it has no taskbar button and no Alt+Tab entry,
/// and it never takes the focus.
/// Source: <https://learn.microsoft.com/windows/win32/shell/taskbar#managing-taskbar-buttons>
///
/// Clicks go through the whole window: the bubble is read, never clicked. Closing it
/// (Alt+F4) does nothing: the window is reused for every opening.
///
/// # Errors
///
/// When Tauri cannot create the owner or the window, or read the window's handle.
pub fn create(app: &AppHandle) -> tauri::Result<WindowHandle> {
    let owner = crate::bar::owner(app)?;
    let url = url(crate::surface::bench_theme());
    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App(url.into()))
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
    berth_shell::set_click_through(handle, true);
    // The first dress, before the first show: a surface change dresses it at every sync.
    crate::popup::follow(app, LABEL, crate::popup::current_surface(app));
    window.on_window_event(|event| {
        if let WindowEvent::CloseRequested { api, .. } = event {
            api.prevent_close();
        }
    });
    Ok(handle)
}

/// The status bubble view's URL, with the bench's forced theme (`theme`) like the dock's.
fn url(theme: Option<&str>) -> String {
    format!(
        "index.html?view=status-tip{}",
        crate::surface::theme_query(theme)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_forced_theme_reaches_the_status_tip_view() {
        assert_eq!(url(Some("light")), "index.html?view=status-tip&theme=light");
        assert_eq!(url(None), "index.html?view=status-tip");
    }
}
