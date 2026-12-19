//! The « Quoi de neuf » window: created once, then hidden and shown; an opening asked
//! while it exists loads the new view's address. When it opens and what closing it
//! records is decided in `crate::whats_new`.

use berth_core::whats_new::WhatsNewView;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};

use crate::surface;

use super::settings::primary_work_size;

/// Label of the « Quoi de neuf » window.
pub(crate) const WHATS_NEW_LABEL: &str = "whats-new";

/// The window's logical width.
const WHATS_NEW_WIDTH: f64 = 640.0;

/// The window's highest logical height.
const WHATS_NEW_HEIGHT: f64 = 700.0;

/// Margin kept free above and below the window on a short work area.
const WHATS_NEW_MARGIN: f64 = 48.0;

/// The query of the window's address after `view=whats-new&`:
/// `installed=0.18.0&versions=0.18.0,0.17.0&video=0.18.0`, without `video` when no
/// shown version has one.
fn whats_new_query(view: &WhatsNewView) -> String {
    let video = view
        .video
        .as_ref()
        .map(|v| format!("&video={v}"))
        .unwrap_or_default();
    format!(
        "installed={}&versions={}{video}",
        view.installed,
        view.versions.join(",")
    )
}

/// The window's logical size: 640 wide, 700 high at most, shrunk to the work area's
/// height (`work_height`, logical) minus [`WHATS_NEW_MARGIN`].
fn whats_new_size(_work_width: f64, work_height: f64) -> (f64, f64) {
    (
        WHATS_NEW_WIDTH,
        WHATS_NEW_HEIGHT.min(work_height - WHATS_NEW_MARGIN),
    )
}

/// The window's address for `view`, relative to the app's root.
fn whats_new_path(view: &WhatsNewView) -> String {
    format!(
        "index.html?view=whats-new&{}{}",
        whats_new_query(view),
        surface::theme_query(None)
    )
}

/// The window's address once closed: the view without its parameters, which renders
/// nothing, so the page and its looping video unload while the window is hidden.
fn whats_new_blank_path() -> String {
    format!("index.html?view=whats-new{}", surface::theme_query(None))
}

/// Shows and focuses the window on `view`, creating it if needed; an existing window
/// loads `view`'s address first. Returns `false` when the window could not be created
/// (logged). Main thread only.
pub(crate) fn open_whats_new(app: &AppHandle, view: &WhatsNewView) -> bool {
    let path = whats_new_path(view);
    match app.get_webview_window(WHATS_NEW_LABEL) {
        Some(window) => {
            if let Err(e) = navigate(&window, &path) {
                crate::log::line(&format!("whats new window: {e}"));
            }
            let _ = window.unminimize();
            let _ = window.show();
            let _ = window.set_focus();
            true
        }
        None => match create_whats_new(app, path) {
            Ok(()) => true,
            Err(e) => {
                crate::log::line(&format!("whats new window: {e}"));
                false
            }
        },
    }
}

/// Loads `path`, relative to the app's root, in `window`.
fn navigate(window: &WebviewWindow, path: &str) -> Result<(), String> {
    let base = window.url().map_err(|e| e.to_string())?;
    let url = base.join(path).map_err(|e| e.to_string())?;
    window.navigate(url).map_err(|e| e.to_string())
}

/// Opens the window, focused and centered, at [`whats_new_size`] of the primary
/// monitor's work area, dressed for the « Transparence » slider as the popups are
/// (`popup::follow`, at every sync after). Closing it (Alt+F4 included) only hides it
/// and counts as closing it by its buttons (`crate::whats_new::close`).
fn create_whats_new(app: &AppHandle, path: String) -> tauri::Result<()> {
    let (work_width, work_height) = primary_work_size();
    let (width, height) = whats_new_size(work_width, work_height);
    let window = WebviewWindowBuilder::new(app, WHATS_NEW_LABEL, WebviewUrl::App(path.into()))
        .title("Quoi de neuf dans Berth")
        .inner_size(width, height)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .resizable(false)
        .maximizable(false)
        .center()
        .focused(true)
        .build()?;
    crate::popup::follow(app, WHATS_NEW_LABEL, crate::popup::current_surface(app));
    let handle = app.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::CloseRequested { api, .. } = event {
            api.prevent_close();
            crate::whats_new::close(&handle);
        }
    });
    Ok(())
}

/// Hides the window, if it exists, then loads [`whats_new_blank_path`] so that nothing
/// keeps playing in it; the next opening loads its view again. Main thread only.
pub(crate) fn hide_whats_new(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(WHATS_NEW_LABEL) {
        let _ = window.hide();
        if let Err(e) = navigate(&window, &whats_new_blank_path()) {
            crate::log::line(&format!("whats new window: {e}"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_query_lists_versions_and_the_video() {
        let v = WhatsNewView {
            installed: "0.19.1".into(),
            versions: vec!["0.19.0".into(), "0.18.0".into()],
            video: Some("0.19.0".into()),
        };
        assert_eq!(
            whats_new_query(&v),
            "installed=0.19.1&versions=0.19.0,0.18.0&video=0.19.0"
        );
    }

    #[test]
    fn the_query_has_no_video_without_one() {
        let v = WhatsNewView {
            installed: "0.18.0".into(),
            versions: vec!["0.18.0".into()],
            video: None,
        };
        assert_eq!(whats_new_query(&v), "installed=0.18.0&versions=0.18.0");
    }

    #[test]
    fn the_closed_window_loads_the_view_without_parameters() {
        let path = whats_new_blank_path();
        assert!(path.starts_with("index.html?view=whats-new"), "{path}");
        assert!(!path.contains("installed="), "{path}");
        assert!(!path.contains("versions="), "{path}");
        assert!(!path.contains("video="), "{path}");
    }

    #[test]
    fn the_window_is_640_by_700_on_a_large_screen() {
        assert_eq!(whats_new_size(1920.0, 1032.0), (640.0, 700.0));
    }

    #[test]
    fn the_window_shrinks_to_a_short_work_area() {
        assert_eq!(whats_new_size(1093.0, 590.0), (640.0, 542.0));
    }
}
