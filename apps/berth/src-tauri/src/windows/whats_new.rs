//! The « Quoi de neuf » window: created hidden when it is first needed, then shown and
//! hidden; an opening on another address loads it. It shows once its view is ready
//! ([`super::reveal`]). When it opens and what closing it records is decided in
//! `crate::whats_new`.

use std::cell::RefCell;
use std::convert::Infallible;

use berth_core::whats_new::WhatsNewView;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};

use crate::surface;

use super::after;
use super::reveal::{self, Act, Reveal};
use super::settings::primary_work_size;

/// Label of the « Quoi de neuf » window.
pub(crate) const WHATS_NEW_LABEL: &str = "whats-new";

/// The window's address and when it shows. Its view goes to no page: its address says it all.
#[derive(Default)]
struct Opening {
    /// The address loaded last, relative to the app's root.
    path: String,
    reveal: Reveal<Infallible>,
}

impl Opening {
    /// `path` starts loading.
    fn load(&mut self, path: String) {
        self.path = path;
        self.reveal.loading();
    }
}

thread_local! {
    /// Main thread only.
    static OPENING: RefCell<Opening> = RefCell::default();
}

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

/// Asks for the window on `view`: it shows, focused, once that address is drawn
/// ([`Reveal`]), at once when it is already there. Another address is loaded with the window
/// hidden, so that it never blanks on screen. Creates the window if needed; returns `false`
/// when it could not be (logged). Main thread only.
pub(crate) fn open_whats_new(app: &AppHandle, view: &WhatsNewView) -> bool {
    let path = whats_new_path(view);
    match app.get_webview_window(WHATS_NEW_LABEL) {
        Some(window) => {
            if OPENING.with_borrow(|o| o.path != path) {
                super::conceal(&window);
                load(&window, path);
            }
        }
        None => {
            // Before the creation, which may already let the view speak.
            OPENING.with_borrow_mut(|o| o.load(path.clone()));
            if let Err(e) = create_whats_new(app, &path) {
                crate::log::line(&format!("whats new window: {e}"));
                return false;
            }
        }
    }
    let act = OPENING.with_borrow_mut(|o| o.reveal.ask(None, reveal::now_ms()));
    perform(app, act);
    if OPENING.with_borrow(|o| o.reveal.deadline().is_some()) {
        after(app, "whats new window", reveal::READY_TIMEOUT, |app| {
            let act = OPENING.with_borrow_mut(|o| o.reveal.tick(reveal::now_ms()));
            perform(app, act);
        });
    }
    true
}

/// The view has drawn its notes. Main thread only.
pub(super) fn whats_new_ready(app: &AppHandle) {
    let act = OPENING.with_borrow_mut(|o| o.reveal.ready());
    perform(app, act);
}

/// The view has painted for `turn`. Main thread only.
pub(super) fn whats_new_painted(app: &AppHandle, turn: u32) {
    let act = OPENING.with_borrow_mut(|o| o.reveal.painted(turn));
    perform(app, act);
}

/// Does what [`Reveal`] decided.
fn perform(app: &AppHandle, act: Act<Infallible>) {
    let Some(window) = app.get_webview_window(WHATS_NEW_LABEL) else {
        return;
    };
    match act {
        Act::Paint { turn, .. } => super::show_cloaked(&window, turn),
        Act::Show { late, .. } => {
            if let Some(late) = late {
                crate::log::line(&format!("whats new window: {}", late.line()));
            }
            super::show_focused(&window);
        }
        Act::SendAndShow(never) | Act::Send(never) => match never {},
        Act::Nothing => {}
    }
}

/// Loads `path` in the window, whose view is no longer ready.
fn load(window: &WebviewWindow, path: String) {
    if let Err(e) = navigate(window, &path) {
        crate::log::line(&format!("whats new window: {e}"));
    }
    OPENING.with_borrow_mut(|o| o.load(path));
}

/// Loads `path`, relative to the app's root, in `window`.
fn navigate(window: &WebviewWindow, path: &str) -> Result<(), String> {
    let base = window.url().map_err(|e| e.to_string())?;
    let url = base.join(path).map_err(|e| e.to_string())?;
    window.navigate(url).map_err(|e| e.to_string())
}

/// Creates the window on `path`, hidden and centered, at [`whats_new_size`] of the primary
/// monitor's work area, dressed for the « Transparence » slider as the popups are
/// (`popup::follow`, at every sync after). Closing it (Alt+F4 included) only hides it
/// and counts as closing it by its buttons (`crate::whats_new::close`).
fn create_whats_new(app: &AppHandle, path: &str) -> tauri::Result<()> {
    let (work_width, work_height) = primary_work_size();
    let (width, height) = whats_new_size(work_width, work_height);
    let window = WebviewWindowBuilder::new(app, WHATS_NEW_LABEL, WebviewUrl::App(path.into()))
        .general_autofill_enabled(false)
        .initialization_script_for_all_frames(crate::external::serve::NO_WEBRTC)
        .title("Quoi de neuf dans Berth")
        .inner_size(width, height)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .resizable(false)
        .maximizable(false)
        .center()
        .focused(false)
        .visible(false)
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
        super::conceal(&window);
        load(&window, whats_new_blank_path());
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
    fn the_address_before_never_counts_as_ready() {
        let mut o = Opening::default();
        o.load("notes".into());
        o.reveal.ready();
        o.load(whats_new_blank_path());
        o.load("notes".into());
        assert_eq!(o.reveal.ask(None, 0), Act::Nothing);
        let paint = Act::Paint {
            jump: None,
            first: true,
            turn: 1,
        };
        assert_eq!(o.reveal.ready(), paint);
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
