//! The tile menu: one reusable `menu` window, opened at the cursor on a tile and hidden
//! as soon as it loses the focus.
//!
//! Rust records the opening ([`opening`]) and tells the view which tile it is for; the
//! view draws that tile, then asks to be shown for it ([`show`]), so the previous tile
//! never flashes. Closing after a choice gives the foreground back to the window that had
//! it before; closing because another window took the focus leaves it there.
//! The window functions run on the main thread; commands post them. The menu decides
//! nothing about the layout: its rows send the ordinary intents.

mod opening;

use std::sync::{Mutex, MutexGuard, PoisonError};

use berth_core::layout::InstanceId;
use berth_shell::Monitor;
use tauri::{
    AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent,
};

use crate::log;
use crate::windows;
use opening::{Opening, Show};

const MENU_LABEL: &str = "menu";

/// Event that reopens the existing menu window on another tile; its payload is the tile id.
const MENU_EVENT: &str = "berth://menu";

/// Logical size of the menu window: the 232 × 212 card plus the margin its shadow
/// falls in (8 px on each side, 28 px below).
const MENU_SIZE: (f64, f64) = (248.0, 240.0);

/// Logical offset of the card in its window; the card's corner goes to the cursor.
const CARD_OFFSET: (f64, f64) = (8.0, 0.0);

/// Where the menu window goes, as (x, y, width, height) in physical pixels: the card's
/// top-left corner at `cursor`, the window kept inside the work area of the monitor
/// under the cursor (the primary one, else the first, when the cursor is on none),
/// at that monitor's scale. `None` without any monitor.
fn menu_rect(cursor: (i32, i32), monitors: &[Monitor]) -> Option<(i32, i32, i32, i32)> {
    let contains = |m: &&Monitor| {
        let (x, y, w, h) = m.bounds;
        (x..x + w).contains(&cursor.0) && (y..y + h).contains(&cursor.1)
    };
    let monitor = monitors
        .iter()
        .find(contains)
        .or_else(|| monitors.iter().find(|m| m.primary))
        .or_else(|| monitors.first())?;
    let px = |logical: f64| (logical * monitor.dpi_scale).round() as i32;
    let (w, h) = (px(MENU_SIZE.0), px(MENU_SIZE.1));
    let (wx, wy, ww, wh) = monitor.work;
    // `max` last: a menu larger than the work area keeps its top-left corner inside it.
    let x = (cursor.0 - px(CARD_OFFSET.0)).min(wx + ww - w).max(wx);
    let y = (cursor.1 - px(CARD_OFFSET.1)).min(wy + wh - h).max(wy);
    Some((x, y, w, h))
}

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

/// Opens the menu of tile `id` at the cursor: records the opening, then has the view
/// draw the tile, which asks to be shown ([`show`]). A menu already shown stays where it
/// is, focused, until then: hiding it would hand the foreground to another window.
/// Creates the window the first time. Main thread only.
pub fn open(app: &AppHandle, id: InstanceId) {
    let Some(rect) = menu_rect(berth_shell::cursor_position(), &berth_shell::monitors()) else {
        return;
    };
    let foreground = berth_shell::foreground_window().map(|w| (w, berth_shell::is_own_window(w)));
    app.state::<MenuState>()
        .opening()
        .open(id, rect, foreground);
    if app.get_webview_window(MENU_LABEL).is_some() {
        resend(app, id);
    } else if let Err(e) = create(app, id) {
        log::line(&format!("menu: {e}"));
    }
}

fn resend(app: &AppHandle, id: InstanceId) {
    if let Err(e) = app.emit_to(MENU_LABEL, MENU_EVENT, id) {
        log::line(&format!("menu: {e}"));
    }
}

/// Opens the menu window, hidden, on tile `id`. When a window of another process takes
/// the focus, the menu hides and that window keeps the foreground (see
/// [`Opening::lost_focus`] for Berth's own windows).
fn create(app: &AppHandle, id: InstanceId) -> tauri::Result<WebviewWindow> {
    let url = WebviewUrl::App(format!("index.html?view=menu&id={}", id.0).into());
    let window = WebviewWindowBuilder::new(app, MENU_LABEL, url)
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
                let _ = menu.hide();
            }
        }
    });
    Ok(window)
}

/// Answers the view, which has drawn tile `drawn`: for the latest opening, places the
/// window, shows it and gives it the focus (for the keyboard, and so that losing it closes
/// the menu); for an older tile, sends the latest id again. Main thread only.
pub fn show(app: &AppHandle, drawn: InstanceId) {
    let Some(window) = app.get_webview_window(MENU_LABEL) else {
        return;
    };
    let decision = app.state::<MenuState>().opening().show(drawn);
    match decision {
        Show::At(rect) => {
            match windows::native_handle(&window) {
                Ok(handle) => windows::place(handle, rect),
                Err(e) => log::line(&format!("menu: {e}")),
            }
            let _ = window.show();
            let _ = window.set_focus();
        }
        Show::Resend(id) => resend(app, id),
        Show::Nothing => {}
    }
}

/// Closes the menu after a choice: while the menu still holds the foreground (only the
/// foreground process may pass it on), gives it back to the window that had it before
/// the menu opened, then hides the menu. Without such a window, Windows picks one.
/// Main thread only.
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
    if let Some(window) = window {
        let _ = window.hide();
    }
}

/// Hides the menu when another program took the foreground while it was open (see
/// [`Opening::foreground_changed`]); a Berth window in front changes nothing.
/// Main thread only.
pub fn foreground_changed(app: &AppHandle, own: bool) {
    let hide = app.state::<MenuState>().opening().foreground_changed(own);
    if hide {
        if let Some(window) = app.get_webview_window(MENU_LABEL) {
            let _ = window.hide();
        }
    }
}

/// Posts `f` to the main thread.
pub fn later(app: &AppHandle, f: impl FnOnce(&AppHandle) + Send + 'static) {
    let handle = app.clone();
    if let Err(e) = app.run_on_main_thread(move || f(&handle)) {
        log::line(&format!("menu: {e}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bench's primary screen: 3840 × 2160 at 125 %, taskbar 48 px high.
    fn primary() -> Monitor {
        Monitor {
            id: "primary".into(),
            device: r"\\.\DISPLAY1".into(),
            bounds: (0, 0, 3840, 2160),
            work: (0, 0, 3840, 2112),
            dpi_scale: 1.25,
            primary: true,
        }
    }

    /// The bench's portrait screen, left of the primary: 2160 × 3840 at 150 %.
    fn portrait() -> Monitor {
        Monitor {
            id: "portrait".into(),
            device: r"\\.\DISPLAY2".into(),
            bounds: (-2160, 0, 2160, 3840),
            work: (-2160, 0, 2160, 3792),
            dpi_scale: 1.5,
            primary: false,
        }
    }

    fn bench() -> Vec<Monitor> {
        vec![portrait(), primary()]
    }

    #[test]
    fn card_corner_goes_to_the_cursor_at_the_monitor_scale() {
        // 248 × 240 at 125 % = 310 × 300; the card starts 8 × 1.25 = 10 px into the window.
        assert_eq!(menu_rect((1000, 800), &bench()), Some((990, 800, 310, 300)));
    }

    #[test]
    fn kept_inside_the_right_edge() {
        assert_eq!(
            menu_rect((3830, 800), &bench()),
            Some((3530, 800, 310, 300))
        );
    }

    #[test]
    fn kept_above_the_bottom_of_the_work_area() {
        assert_eq!(
            menu_rect((1000, 2150), &bench()),
            Some((990, 1812, 310, 300))
        );
    }

    #[test]
    fn negative_x_monitor_uses_its_own_scale_and_edges() {
        // 248 × 240 at 150 % = 372 × 360; right edge at x = 0, work area bottom at 3792.
        assert_eq!(
            menu_rect((-100, 3700), &bench()),
            Some((-372, 3432, 372, 360))
        );
    }

    #[test]
    fn kept_inside_the_left_edge_of_the_negative_x_monitor() {
        // The card would start at -2160, its window 12 px further left.
        assert_eq!(
            menu_rect((-2160, 500), &bench()),
            Some((-2160, 500, 372, 360))
        );
    }

    #[test]
    fn cursor_on_no_monitor_falls_back_to_the_primary() {
        assert_eq!(menu_rect((-5000, -5000), &bench()), Some((0, 0, 310, 300)));
    }

    #[test]
    fn no_monitor_no_rect() {
        assert_eq!(menu_rect((0, 0), &[]), None);
    }
}
