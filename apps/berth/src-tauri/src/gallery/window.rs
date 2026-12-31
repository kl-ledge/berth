//! Creates the gallery window: hidden, without a frame, above the other windows, like the
//! menu's (`menu.rs`), and dressed by the popups' glass.

use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};

use super::LABEL;

/// Opens the gallery window, hidden, on opening `count`. When another program takes the
/// focus, the gallery leaves and that program keeps the foreground.
pub(super) fn create(app: &AppHandle, count: u32) -> tauri::Result<WebviewWindow> {
    let url = WebviewUrl::App(url(count, crate::surface::bench_theme()).into());
    let window = WebviewWindowBuilder::new(app, LABEL, url)
        .general_autofill_enabled(false)
        .initialization_script_for_all_frames(crate::external::serve::NO_WEBRTC)
        .title("Berth")
        .transparent(true)
        .decorations(false)
        .shadow(false)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        .visible(false)
        .build()?;
    // The first dress, before the first show: a surface change dresses it at every sync.
    crate::popup::follow(app, LABEL, crate::popup::current_surface(app));
    let gallery = window.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::Focused(false) = event {
            let own = berth_shell::foreground_window().is_some_and(berth_shell::is_own_window);
            super::lost_focus(gallery.app_handle(), own);
        }
    });
    Ok(window)
}

/// The gallery view's URL on opening `count`, with the bench's forced theme (`theme`).
fn url(count: u32, theme: Option<&str>) -> String {
    format!(
        "index.html?view=gallery&count={count}{}",
        crate::surface::theme_query(theme)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_url_names_the_view_and_its_opening() {
        assert_eq!(
            url(2, Some("light")),
            "index.html?view=gallery&count=2&theme=light"
        );
        assert_eq!(url(1, None), "index.html?view=gallery&count=1");
    }
}
