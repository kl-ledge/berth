//! Creation of the size pill's window.
//!
//! Only builds the window; what it shows, where and when is [`super`]'s job.

use berth_core::layout::InstanceId;
use tauri::{AppHandle, WebviewUrl, WebviewWindowBuilder, WindowEvent};

use crate::windows::native_handle;

/// The window's label; the capability `pill` names it.
pub const LABEL: &str = "pill";

/// Opens the pill window, hidden, on tile `id` for opening `count`.
///
/// Built like the preview's (`preview/window.rs`): owned by the bars' hidden owner and
/// given `WS_EX_NOACTIVATE`, so it has no taskbar button and no Alt+Tab entry, and a click
/// on a size leaves the foreground where it is. It is never given the focus.
/// Source: <https://learn.microsoft.com/windows/win32/winmsg/extended-window-styles>
///
/// Closing it (Alt+F4) does nothing: the window is reused for every opening.
///
/// # Errors
///
/// When Tauri cannot create the owner or the window, or read the window's handle.
pub fn create(app: &AppHandle, id: InstanceId, count: u32) -> tauri::Result<()> {
    let owner = crate::bar::owner(app)?;
    let url = url(id, count, crate::surface::bench_theme());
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
    // The first dress, before the first show: a surface change dresses it at every sync.
    crate::popup::follow(app, LABEL, crate::popup::current_surface(app));
    window.on_window_event(|event| {
        if let WindowEvent::CloseRequested { api, .. } = event {
            api.prevent_close();
        }
    });
    Ok(())
}

/// The pill view's URL on tile `id` for opening `count`, with the bench's forced theme
/// (`theme`) like the preview's.
fn url(id: InstanceId, count: u32, theme: Option<&str>) -> String {
    format!(
        "index.html?view=pill&id={}&count={count}{}",
        id.0,
        crate::surface::theme_query(theme)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_url_names_the_view_its_tile_and_its_opening() {
        assert_eq!(
            url(InstanceId(3), 2, Some("light")),
            "index.html?view=pill&id=3&count=2&theme=light"
        );
        assert_eq!(
            url(InstanceId(3), 1, None),
            "index.html?view=pill&id=3&count=1"
        );
    }
}
