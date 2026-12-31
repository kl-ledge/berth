//! Berth's windows: one tile window per placed widget, and the settings and « Quoi de
//! neuf » windows, created hidden and shown once their view is ready (the tile menu's window lives
//! in `menu`).
//!
//! [`sync`] makes the tile windows match `Core::placed()`; it decides no
//! placement itself. Window creation and `make_desktop_tile` block on the main
//! thread, so the functions here run there: other threads post them
//! (`app::sync_and_publish_later`, [`open_settings_later`]).

use std::collections::HashSet;
use std::time::Duration;

use berth_core::layout::{InstanceId, Placed, Rect};
use berth_core::motion::MotionLevel;
use berth_core::settings::Surface;
use berth_shell::{Corners, WindowHandle};

use crate::surface;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

pub(crate) mod birth;
pub(crate) mod glide;
mod leaving;
mod pending;
mod reveal;
mod settings;
mod tiles;
mod tween;
mod whats_new;

use birth::Born;
pub use pending::TileMotion;
pub use settings::{
    close_settings, open_settings, open_settings_later, prepare_settings_later, SettingsJump,
    SettingsPage, SettingsTarget,
};
pub(crate) use settings::{placeable, settings_handle, SETTINGS_LABEL};
pub use tiles::Tiles;
pub(crate) use whats_new::{hide_whats_new, open_whats_new, WHATS_NEW_LABEL};

const TILE_PREFIX: &str = "tile-";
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
        .initialization_script_for_all_frames(crate::external::serve::NO_WEBRTC)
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

/// The view of the window `label` has drawn and listens: the window shows if it was asked
/// for. Main thread only.
pub fn view_ready(app: &AppHandle, label: &str) {
    match label {
        SETTINGS_LABEL => settings::settings_ready(app),
        WHATS_NEW_LABEL => whats_new::whats_new_ready(app),
        _ => {}
    }
}

/// The view of the window `label` has painted since it heard [`WINDOW_SHOWN_EVENT`] with
/// this `turn`: the user may see the window. Main thread only.
pub fn view_painted(app: &AppHandle, label: &str, turn: u32) {
    match label {
        SETTINGS_LABEL => settings::settings_painted(app, turn),
        WHATS_NEW_LABEL => whats_new::whats_new_painted(app, turn),
        _ => {}
    }
}

/// Tells a view that its window is on screen, cloaked, and may paint. Its payload is
/// the number of this painting, which the view gives back with the command `window_painted`.
const WINDOW_SHOWN_EVENT: &str = "berth://window-shown";

/// Shows `window` cloaked, without activating it, and has its view paint for `turn`. Windows still
/// composes a cloaked window, and the dock and Alt+Tab skip it. One that Windows refuses to
/// cloak is seen a moment before its content, which is better than not at all.
fn show_cloaked(window: &WebviewWindow, turn: u32) {
    match native_handle(window) {
        Ok(handle) => {
            cloak(window, true);
            berth_shell::show(handle);
        }
        Err(e) => crate::log::line(&format!("window {}: {e}", window.label())),
    }
    if let Err(e) = window.emit_to(window.label(), WINDOW_SHOWN_EVENT, turn) {
        crate::log::line(&format!("window {}: {e}", window.label()));
    }
}

/// Shows `window` to the user, focused, cloaked until now or not.
fn show_focused(window: &WebviewWindow) {
    // First: the rest gives it the focus, which nothing unseen may have.
    cloak(window, false);
    let _ = window.unminimize();
    // Tauri did not hear of `show_cloaked`: told now, it can hide the window later.
    let _ = window.show();
    let _ = window.set_focus();
}

/// Hides `window`, cloaked or not, even one Tauri does not know is shown.
fn conceal(window: &WebviewWindow) {
    let _ = window.hide();
    if let Ok(handle) = native_handle(window) {
        berth_shell::hide(handle);
    }
}

/// Cloaks `window` or takes the cloak off; a failure is logged.
fn cloak(window: &WebviewWindow, on: bool) {
    let done = native_handle(window)
        .map_err(|e| e.to_string())
        .and_then(|handle| berth_shell::set_cloaked(handle, on).map_err(|e| e.to_string()));
    if let Err(e) = done {
        crate::log::line(&format!("window {}: cloak {on}: {e}", window.label()));
    }
}

/// Posts `f` to the main thread `delay` from now, from a thread that only waits; a failure
/// is logged after `prefix`.
fn after(
    app: &AppHandle,
    prefix: &'static str,
    delay: Duration,
    f: impl FnOnce(&AppHandle) + Send + 'static,
) {
    let handle = app.clone();
    let spawned = std::thread::Builder::new()
        .name("window-timer".into())
        .spawn(move || {
            std::thread::sleep(delay);
            later(&handle, prefix, f);
        });
    if let Err(e) = spawned {
        crate::log::line(&format!("{prefix}: {e}"));
    }
}

/// Posts `f` to the main thread; a failure to post is logged after `prefix`, the
/// caller's own log prefix.
pub fn later(app: &AppHandle, prefix: &'static str, f: impl FnOnce(&AppHandle) + Send + 'static) {
    let handle = app.clone();
    if let Err(e) = app.run_on_main_thread(move || f(&handle)) {
        crate::log::line(&format!("{prefix}: {e}"));
    }
}
