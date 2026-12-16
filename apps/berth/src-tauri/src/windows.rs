//! Berth's windows: one tile window per placed widget, and the settings window,
//! created once and then hidden and shown (the tile menu's window lives in `menu`).
//!
//! [`sync`] makes the tile windows match `Core::placed()`; it decides no
//! placement itself. Window creation and `make_desktop_tile` block on the main
//! thread, so the functions here run there: other threads post them
//! (`app::sync_and_publish_later`, [`open_settings_later`]).

use std::collections::HashSet;

use berth_core::layout::{InstanceId, Placed, Rect};
use berth_core::motion::MotionLevel;
use berth_core::settings::Surface;
use berth_shell::{Corners, WindowHandle};
use serde::{Deserialize, Serialize};

use crate::surface;
use tauri::{
    AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent,
};

pub(crate) mod birth;
pub(crate) mod glide;
mod leaving;
mod pending;
mod tiles;
mod tween;

use birth::Born;
pub use pending::TileMotion;
pub use tiles::Tiles;

const TILE_PREFIX: &str = "tile-";
/// Label of the settings window.
pub(crate) const SETTINGS_LABEL: &str = "settings";

/// Event that switches the open settings window to another page; its payload is the page.
const SETTINGS_PAGE_EVENT: &str = "berth://settings-page";

/// A page of the settings window.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SettingsPage {
    /// Surfaces.
    #[default]
    Appearance,
    /// Top bar size.
    TopBar,
    /// Dock size, spacing and magnification.
    Dock,
    /// Widget scale, lock, gallery.
    Widgets,
    /// The weather widget's place.
    Weather,
    /// The aircraft widget's position, radius and key.
    Aircraft,
    /// The League of Legends widget's queue.
    Lol,
    /// Behaviour around other windows: fullscreen.
    Windows,
    /// Start with Windows, quit.
    General,
    /// Version.
    About,
}

impl SettingsPage {
    fn as_str(self) -> &'static str {
        match self {
            SettingsPage::Appearance => "appearance",
            SettingsPage::TopBar => "topbar",
            SettingsPage::Dock => "dock",
            SettingsPage::Widgets => "widgets",
            SettingsPage::Weather => "weather",
            SettingsPage::Aircraft => "aircraft",
            SettingsPage::Lol => "lol",
            SettingsPage::Windows => "windows",
            SettingsPage::General => "general",
            SettingsPage::About => "about",
        }
    }
}

/// Label of a tile window.
fn tile_label(id: InstanceId) -> String {
    format!("{TILE_PREFIX}{}", id.0)
}

/// Creates, moves and closes tile windows so that they match `placed`, and puts on
/// or takes off the glass of `surface` where it changed. New windows go to the
/// desktop layer, or above everything when `desktop_in_front`; one whose birth was asked
/// is born ([`birth::born`]), a gone one leaves ([`leaving::leave`]). After a resize, under
/// full motion, the open tiles it moves glide ([`glide::sync_moves`]); a tile already
/// gliding to its place is left to it. Main thread only, without the core lock.
pub fn sync(app: &AppHandle, placed: &[Placed], surface: Surface, desktop_in_front: bool) {
    let level = crate::motion::level(app);
    let motion = app.state::<TileMotion>();
    let glides = motion.take_moves() && level == MotionLevel::Full;
    let tiles = app.state::<Tiles>();
    let wanted: HashSet<InstanceId> = placed.iter().map(|p| p.instance.id).collect();
    let gone: Vec<InstanceId> = tiles
        .map()
        .keys()
        .filter(|id| !wanted.contains(id))
        .copied()
        .collect();
    for id in gone {
        tiles.map().remove(&id);
        leaving::leave(app, id, level);
    }
    let theme = surface::forced_theme();
    let mut moving = Vec::new();
    for p in placed {
        let (id, to) = (p.instance.id, p.window);
        let open = tiles.map().get(&id).copied();
        match open {
            Some(tile) => {
                if tile.surface != surface {
                    dress_tile(tile.handle, surface, theme);
                }
                let at = glide::position(id).unwrap_or(tile.rect);
                if glide::target(id) != Some(to) {
                    moving.push((id, tile.handle, at, to));
                }
                tiles.put(id, tile.handle, surface, to);
            }
            None => {
                let born = birth::born(motion.take_birth(id), level, to);
                match create_tile(app, id, to, born, surface, desktop_in_front) {
                    Ok(handle) => tiles.put(id, handle, surface, to),
                    Err(e) => crate::log::line(&format!("tile {}: {e}", id.0)),
                }
            }
        }
    }
    glide::sync_moves(app, &moving, glides);
}

/// Dresses the glass tiles again in the forced theme, after the Theme setting changed.
/// Main thread only.
pub fn redress(app: &AppHandle) {
    let theme = surface::forced_theme();
    for tile in app.state::<Tiles>().map().values() {
        if surface::theme_change_redresses(tile.surface) {
            dress_tile(tile.handle, tile.surface, theme);
        }
    }
}

/// Moves `window` to `rect`, in physical pixels.
///
/// A move onto a monitor of another scale makes Windows send `WM_DPICHANGED`,
/// on which the window library resizes the window to keep its logical size;
/// the second call puts back the physical size, and changes nothing otherwise.
/// Source: <https://learn.microsoft.com/windows/win32/hidpi/wm-dpichanged>
pub(crate) fn place(window: WindowHandle, rect: (i32, i32, i32, i32)) {
    berth_shell::place(window, rect);
    berth_shell::place(window, rect);
}

/// Opens a tile window, hidden until it is a desktop tile at its place; a flying one
/// stays hidden on its start rectangle until its view is drawn ([`birth::wait`]).
fn create_tile(
    app: &AppHandle,
    id: InstanceId,
    rect: Rect,
    born: Born,
    surface: Surface,
    desktop_in_front: bool,
) -> tauri::Result<WindowHandle> {
    let frame = surface::forced_theme();
    let url = WebviewUrl::App(birth::tile_url(id, &born, surface::bench_theme()).into());
    let window = WebviewWindowBuilder::new(app, tile_label(id), url)
        .title("Berth")
        .transparent(true)
        .decorations(false)
        .shadow(false)
        .resizable(false)
        .skip_taskbar(true)
        .focused(false)
        .visible(false)
        .build()?;
    let handle = native_handle(&window)?;
    berth_shell::make_desktop_tile(handle);
    // An opaque tile is left as Tauri made it, so that it is drawn as it always was.
    if surface.is_glass() || frame.is_some() {
        dress_tile(handle, surface, frame);
    }
    if let Born::Flight(start) = born {
        place(handle, (start.x, start.y, start.w, start.h));
        birth::wait(app, id, handle, start, rect);
        return Ok(handle);
    }
    place(handle, (rect.x, rect.y, rect.w, rect.h));
    berth_shell::show(handle);
    berth_shell::set_layer(&[handle], desktop_in_front);
    Ok(handle)
}

/// Dresses a tile for `surface` ([`surface::dress_of`]), with DWM's rounded corner
/// (ADR 0004). A refusal is in the log; the tile keeps the surface it was asked for.
fn dress_tile(handle: WindowHandle, surface: Surface, theme: Option<&str>) {
    let _ = surface::dress(handle, surface::dress_of(surface), Corners::Round, theme);
}

/// The native handle of a Tauri window.
pub(crate) fn native_handle(window: &WebviewWindow) -> tauri::Result<WindowHandle> {
    Ok(WindowHandle(window.hwnd()?.0 as isize))
}

/// What [`open_settings`] does with the settings window.
#[derive(Debug, PartialEq, Eq)]
enum SettingsOpening {
    /// Create it on this page.
    Create(SettingsPage),
    /// Show and focus the existing window; switch it to this page, if any.
    Show(Option<SettingsPage>),
}

/// A new window opens on `page` (Appearance by default); an open one switches to
/// `page`, or keeps its own without one.
fn settings_opening(exists: bool, page: Option<SettingsPage>) -> SettingsOpening {
    if exists {
        SettingsOpening::Show(page)
    } else {
        SettingsOpening::Create(page.unwrap_or_default())
    }
}

/// Shows and focuses the settings window on `page`, creating it if needed (see
/// [`settings_opening`]). The window is frameless and transparent: the view draws
/// a card with rounded corners. Main thread only.
pub fn open_settings(app: &AppHandle, page: Option<SettingsPage>) {
    let window = app.get_webview_window(SETTINGS_LABEL);
    match settings_opening(window.is_some(), page) {
        SettingsOpening::Show(page) => {
            let Some(window) = window else { return };
            if let Some(page) = page {
                if let Err(e) = window.emit_to(SETTINGS_LABEL, SETTINGS_PAGE_EVENT, page) {
                    crate::log::line(&format!("settings window: {e}"));
                }
            }
            let _ = window.unminimize();
            let _ = window.show();
            let _ = window.set_focus();
        }
        SettingsOpening::Create(page) => {
            if let Err(e) = create_settings(app, page) {
                crate::log::line(&format!("settings window: {e}"));
            }
        }
    }
}

/// Opens the settings window, focused, on `page`, dressed for the « Transparence »
/// slider as the popups are (`popup::follow`, at every sync after). Closing it (Alt+F4
/// included) only hides it, so that it reopens where it was.
fn create_settings(app: &AppHandle, page: SettingsPage) -> tauri::Result<()> {
    let url = WebviewUrl::App(
        format!(
            "index.html?view=settings&page={}{}",
            page.as_str(),
            surface::theme_query(None)
        )
        .into(),
    );
    let window = WebviewWindowBuilder::new(app, SETTINGS_LABEL, url)
        .title("Réglages de Berth")
        .inner_size(780.0, 500.0)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .resizable(false)
        .maximizable(false)
        .center()
        .focused(true)
        .build()?;
    crate::popup::follow(app, SETTINGS_LABEL, crate::popup::current_surface(app));
    let hidden = window.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::CloseRequested { api, .. } = event {
            api.prevent_close();
            let _ = hidden.hide();
        }
    });
    Ok(())
}

/// Hides the settings window. Main thread only.
pub fn close_settings(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(SETTINGS_LABEL) {
        let _ = window.hide();
    }
}

/// Posts [`open_settings`] to the main thread.
pub fn open_settings_later(app: &AppHandle, page: Option<SettingsPage>) {
    later(app, "settings window", move |app| open_settings(app, page));
}

/// Posts `f` to the main thread; a failure to post is logged after `prefix`, the
/// caller's own log prefix.
pub fn later(app: &AppHandle, prefix: &'static str, f: impl FnOnce(&AppHandle) + Send + 'static) {
    let handle = app.clone();
    if let Err(e) = app.run_on_main_thread(move || f(&handle)) {
        crate::log::line(&format!("{prefix}: {e}"));
    }
}

#[cfg(test)]
mod tests;
