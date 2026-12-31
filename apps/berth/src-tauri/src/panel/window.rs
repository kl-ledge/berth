//! Creation of the panel window: one for every bar, hidden until its view has drawn the
//! opening and asked to be shown.
//!
//! Only builds the window and answers its events; [`super`] decides what it shows.

use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};

use super::opening::PanelOpening;
use super::LABEL;
use crate::bar::Choice;
use crate::menu::encode;

/// Opens the panel window, hidden, on `opening`, and dresses it for the Surface setting
/// like the menu window: neither owned nor activated by a click on another window, it
/// takes the focus when it is shown, for the keyboard of the menus.
///
/// Losing the focus closes it ([`super::focus_lost`]): dismissed, the foreground left to
/// the window that took it, unless that is a bar or a tray menu opened from its list
/// holds it ([`crate::bar::hold`]). Alt+F4 only closes the panel: the window is reused
/// by every opening.
///
/// # Errors
///
/// When Tauri cannot create the window.
pub fn create(app: &AppHandle, opening: &PanelOpening) -> tauri::Result<WebviewWindow> {
    let url = WebviewUrl::App(url(opening, crate::surface::bench_theme()).into());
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
    let panel = window.clone();
    window.on_window_event(move |event| match event {
        // Posted, so that the foreground has settled when `focus_lost` reads it: only a
        // shown panel closes, and not for a bar (see `focus_loss_closes`).
        WindowEvent::Focused(false) => super::later(panel.app_handle(), super::focus_lost),
        WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            super::close(panel.app_handle(), Choice::Dismiss);
        }
        _ => {}
    });
    Ok(window)
}

/// The panel view's URL, carrying the first `opening` (its JSON, percent-encoded), which
/// the view would miss as an event while it loads, and the bench's forced theme (`theme`)
/// like the bars' and the menu's.
fn url(opening: &PanelOpening, theme: Option<&str>) -> String {
    let json = serde_json::to_string(opening).unwrap_or_default();
    format!(
        "index.html?view=panel&opening={}{}",
        encode(&json),
        crate::surface::theme_query(theme)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    use berth_core::bar::PanelTarget;
    use berth_core::layout::MonitorId;

    #[test]
    fn the_first_opening_and_a_forced_theme_reach_the_panel_view() {
        let opening = PanelOpening {
            target: PanelTarget::AppMenu { index: 1 },
            monitor: MonitorId(r"\\.\DISPLAY1".into()),
            anchor_x: 48.0,
            count: 1,
            focus_first: true,
        };
        assert_eq!(
            url(&opening, Some("dark")),
            "index.html?view=panel&opening=%7B%22target%22%3A%7B%22kind%22%3A%22appMenu%22%2C%22index%22%3A1%7D%2C%22monitor%22%3A%22%5C%5C%5C%5C.%5C%5CDISPLAY1%22%2C%22anchorX%22%3A48.0%2C%22count%22%3A1%2C%22focusFirst%22%3Atrue%7D&theme=dark"
        );
    }
}
