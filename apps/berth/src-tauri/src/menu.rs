//! The context menus: one reusable `menu` window, opened at the cursor on a tile, a dock
//! app or the dock's background ([`MenuTarget`]), and taken off as soon as it loses the focus.
//!
//! Rust records the opening ([`opening`]) and tells the view which target it is for; the
//! view draws that target, then asks to be shown for it with its card's size ([`show`]),
//! so the previous menu never flashes and the window fits the card ([`place`]). It grows
//! from the cursor and leaves through [`crate::popup::leave`], which plays its exit.
//! Closing after a choice gives the foreground back to the window that had it before;
//! closing because another window took the focus leaves it there. A change of screens closes
//! it too: the dock it was opened from may be gone.
//! The window functions run on the main thread; commands post them. The menu decides
//! nothing about the layout or the dock: its rows send the ordinary intents.

mod opening;
mod place;
mod target;

use std::sync::{Mutex, MutexGuard, PoisonError};

use tauri::{
    AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent,
};

use crate::log;
use crate::windows;
use opening::{Opening, Show};
pub(crate) use place::{margin, Rect};
pub(crate) use target::encode;
pub use target::{CardSize, MenuTarget};

/// The menu window's label; the capabilities `default` and `dock-menu` name it.
pub const LABEL: &str = "menu";
const MENU_LABEL: &str = LABEL;

/// Event that reopens the existing menu window on another target; its payload is the
/// [`MenuTarget`].
const MENU_EVENT: &str = "berth://menu";

/// The menu's [`Opening`], shared by the commands and the window's focus handler.
///
/// Only the main thread uses it; the mutex makes it managed state.
#[derive(Default)]
pub struct MenuState(Mutex<Opening>);

impl MenuState {
    fn opening(&self) -> MutexGuard<'_, Opening> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Opens the menu of `target` at the cursor: records the opening, then has the view
/// draw the target, which asks to be shown ([`show`]). A menu already shown stays where it
/// is, focused, until then: hiding it would hand the foreground to another window.
/// Creates the window the first time. Main thread only.
pub fn open(app: &AppHandle, target: MenuTarget) {
    if let MenuTarget::Tile { .. } = target {
        // The menu takes over from the tile's size pill.
        crate::pill::dismiss(app);
    }
    let cursor = berth_shell::cursor_position();
    let foreground = berth_shell::foreground_window().map(|w| (w, berth_shell::is_own_window(w)));
    app.state::<MenuState>()
        .opening()
        .open(target.clone(), cursor, foreground);
    if app.get_webview_window(MENU_LABEL).is_some() {
        resend(app, &target);
    } else if let Err(e) = create(app, &target) {
        log::line(&format!("menu: {e}"));
    }
}

fn resend(app: &AppHandle, target: &MenuTarget) {
    if let Err(e) = app.emit_to(MENU_LABEL, MENU_EVENT, target) {
        log::line(&format!("menu: {e}"));
    }
}

/// Opens the menu window, hidden, on `target`. When a window of another process takes
/// the focus, the menu leaves and that window keeps the foreground (see
/// [`Opening::lost_focus`] for Berth's own windows).
fn create(app: &AppHandle, target: &MenuTarget) -> tauri::Result<WebviewWindow> {
    let url = WebviewUrl::App(url(target, crate::surface::bench_theme()).into());
    let window = WebviewWindowBuilder::new(app, MENU_LABEL, url)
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
    crate::popup::follow(app, MENU_LABEL, crate::popup::current_surface(app));
    let menu = window.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::Focused(false) = event {
            let to_own = berth_shell::foreground_window().is_some_and(berth_shell::is_own_window);
            let hide = menu
                .app_handle()
                .state::<MenuState>()
                .opening()
                .lost_focus(to_own);
            if hide {
                crate::popup::leave(menu.app_handle(), MENU_LABEL);
                crate::dock::menu_open(menu.app_handle(), false);
            }
        }
    });
    Ok(window)
}

/// The menu view's URL on `target`, with the bench's forced theme (`theme`) like the
/// bars' and the dock's.
fn url(target: &MenuTarget, theme: Option<&str>) -> String {
    format!(
        "index.html?view=menu&{}{}",
        target.query(),
        crate::surface::theme_query(theme)
    )
}

/// Answers the view, which has drawn `drawn` on a card of size `card`: for the latest
/// opening, fits the window to the card where [`place::menu_rect`] puts it, shows it and
/// gives it the focus (for the keyboard, and so that losing it closes the menu); for an
/// older target, sends the latest one again. The view hears where the cursor is in the
/// window, to grow the card from it. Main thread only.
pub fn show(app: &AppHandle, drawn: MenuTarget, card: CardSize) {
    let Some(window) = app.get_webview_window(MENU_LABEL) else {
        return;
    };
    let decision = app.state::<MenuState>().opening().show(&drawn);
    match decision {
        Show::At(cursor) => {
            let above = drawn.above_cursor();
            let dock_top = above
                .then(|| app.state::<crate::app::Shared>().lock().dock_top_at(cursor))
                .flatten();
            let rect = place::menu_rect(
                cursor,
                card.clamped(),
                above,
                crate::popup::glass_on(MENU_LABEL),
                dock_top,
                &berth_shell::monitors(),
            );
            match (windows::native_handle(&window), rect) {
                (Ok(handle), Some(rect)) => windows::place(handle, rect),
                (Err(e), _) => log::line(&format!("menu: {e}")),
                (Ok(_), None) => return,
            }
            let _ = window.show();
            // Unplaced (no handle, no rect): the card grows from the window's corner.
            let at = rect.unwrap_or((cursor.0, cursor.1, 0, 0));
            crate::popup::shown(app, MENU_LABEL, None, cursor, at);
            let _ = window.set_focus();
            // The pointer stays on the icon, so the name pill would show under this menu.
            crate::dock::menu_open(app, !matches!(drawn, MenuTarget::Tile { .. }));
        }
        Show::Resend(target) => resend(app, &target),
        Show::Nothing => {}
    }
}

/// Whether a tile's menu is being opened or is open (see [`Opening::on_tile`]).
pub fn on_tile(app: &AppHandle) -> bool {
    app.state::<MenuState>().opening().on_tile()
}

/// Closes the menu after a choice: while the menu still holds the foreground (only the
/// foreground process may pass it on), gives it back to the window that had it before
/// the menu opened, then has the menu leave. Without such a window, Windows picks one.
/// Without a menu open, changes nothing on screen. Main thread only.
pub fn close(app: &AppHandle) {
    let window = app.get_webview_window(MENU_LABEL);
    let in_front = window
        .as_ref()
        .and_then(|w| windows::native_handle(w).ok())
        .is_some_and(|menu| berth_shell::foreground_window() == Some(menu));
    let previous = app.state::<MenuState>().opening().close(in_front);
    if let Some(previous) = previous {
        berth_shell::give_foreground(previous);
    }
    crate::popup::leave(app, MENU_LABEL);
    crate::dock::menu_open(app, false);
}

/// Takes the menu off when another program took the foreground while it was open (see
/// [`Opening::foreground_changed`]); a Berth window in front changes nothing.
/// Main thread only.
pub fn foreground_changed(app: &AppHandle, own: bool) {
    let hide = app.state::<MenuState>().opening().foreground_changed(own);
    if hide {
        crate::popup::leave(app, MENU_LABEL);
        crate::dock::menu_open(app, false);
    }
}

/// Posts `f` to the main thread.
pub fn later(app: &AppHandle, f: impl FnOnce(&AppHandle) + Send + 'static) {
    windows::later(app, "menu", f);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_forced_theme_reaches_the_menu_view() {
        assert_eq!(
            url(&MenuTarget::DockBackground, Some("light")),
            "index.html?view=menu&kind=dockBackground&theme=light"
        );
        assert_eq!(
            url(&MenuTarget::DockBackground, None),
            "index.html?view=menu&kind=dockBackground"
        );
    }
}
