//! The application in front, for the bar: its name and icon in the core, the target of its
//! menu's actions and the list of its windows.
//!
//! Only windows of other programs count: when one of Berth's windows takes the foreground
//! (a bar panel, the tile menu), the application before it stays the active one. The
//! desktop means no application. The Start menu is a name without an application to act on;
//! when it closes onto one of Berth's windows, the application before it is active again.
//! The shell's helper windows (the switch of virtual desktop, Alt+Tab) leave the application
//! before them the active one. The [`AppInfo`] is read by the caller's thread (the event
//! listener's) without any lock, then stored under the [`ActiveState`] lock, inside which
//! the core lock is taken for `set_active_app`.
//!
//! Window ids handed to the view come from the last [`windows`] list, never a raw handle:
//! the view cannot name a window it was not offered.

use std::sync::{Mutex, MutexGuard, PoisonError};

use berth_shell::{AppInfo, WindowHandle};
use serde::Serialize;
use tauri::{AppHandle, Manager};

use crate::app::{sync_and_publish_later, Shared};
use crate::bar::Choice;
use crate::placement;

mod action;
mod active;
pub use action::AppAction;
use action::Route;
use active::Active;

/// A window of the active application, as its menu lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppWindowItem {
    /// Id to pass to `app_activate`, valid until the next list.
    pub id: u32,
    /// The window's title.
    pub title: String,
    /// Whether it is the window in front.
    pub current: bool,
}

/// Why `app_activate` did nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ActivateRefusal {
    /// The id is not in the last list, or the active application changed since.
    StaleWindow,
}

/// The [`Active`] record, as managed state.
#[derive(Default)]
pub struct ActiveState(Mutex<Active>);

impl ActiveState {
    fn record(&self) -> MutexGuard<'_, Active> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A window of another program came to the foreground; `desktop` when it is the desktop.
/// Reads the owning application on the calling thread, which should not be the main one.
///
/// A helper window of the shell, or a window already gone, changes nothing: the window that
/// follows it is named by its own event, or by [`recheck`].
pub fn foreign(app: &AppHandle, window: WindowHandle, desktop: bool) {
    if let Some(front) = front_of(window, desktop) {
        store(app, front, false);
    }
}

/// One of Berth's windows came to the foreground. The application before it stays the active
/// one; after the Start menu, that is the one the Start menu opened over. Same thread as
/// [`foreign`].
pub fn own(app: &AppHandle) {
    let left = app.state::<ActiveState>().record().left_start_menu();
    let Some(before) = left else {
        return;
    };
    // A window closed since leaves the desktop, not a stale « Démarrer ».
    let front = before.and_then(|window| front_of(window, false));
    store(app, front.unwrap_or(Front::Desktop), false);
}

/// What stands in front.
enum Front {
    /// The desktop: no application.
    Desktop,
    /// The Start menu, or Windows' search.
    StartMenu,
    /// A window of an application, and what owns it when Windows reveals it.
    App(WindowHandle, Option<AppInfo>),
}

/// What `window` stands for; `None` for one that changes nothing. Reads the owning
/// application: call without any lock.
fn front_of(window: WindowHandle, desktop: bool) -> Option<Front> {
    if desktop {
        return Some(Front::Desktop);
    }
    if !counts(window) {
        return None;
    }
    if berth_shell::is_start_menu(window) {
        return Some(Front::StartMenu);
    }
    Some(Front::App(window, berth_shell::app_info(window)))
}

/// Whether `window`, not the desktop, can stand for an application.
fn counts(window: WindowHandle) -> bool {
    berth_shell::is_window(window) && !berth_shell::is_shell_helper(window)
}

/// Reads the window in front again when the list of windows changed, as the dock does: a
/// switch of virtual desktop may put a window in front that no foreground event named.
/// Same thread as [`foreign`].
pub fn recheck(app: &AppHandle) {
    let front = berth_shell::foreground_window();
    let front = front.map(|w| (w, berth_shell::is_own_window(w)));
    let missed = app.state::<ActiveState>().record().missed(front);
    if let Some((window, _)) = front.filter(|_| missed) {
        foreign(app, window, berth_shell::is_desktop(window));
    }
}

/// Reads the window in front at start, on a thread of its own, like [`foreign`]; a
/// foreground change seen meanwhile wins.
pub fn start(app: &AppHandle, window: WindowHandle) {
    let handle = app.clone();
    std::thread::spawn(move || {
        let desktop = berth_shell::is_desktop(window);
        if let Some(front) = front_of(window, desktop) {
            store(&handle, front, true);
        }
    });
}

/// Records the change and gives it to the core under the [`ActiveState`] lock, so that two
/// threads store in the order they recorded (lock order: `ActiveState`, then the core; no
/// code takes them the other way).
fn store(app: &AppHandle, front: Front, initial: bool) {
    let state = app.state::<ActiveState>();
    let mut active = state.record();
    let changed = match front {
        Front::Desktop => active.record(None, None, initial),
        Front::StartMenu => active.record_start_menu(initial),
        Front::App(window, info) => active.record(Some(window), info, initial),
    };
    if let Some(changed) = changed {
        app.state::<Shared>().lock().set_active_app(changed);
        drop(active);
        sync_and_publish_later(app);
    }
}

/// Closes the bar's panel, then performs `action` on the window in front.
///
/// In this order on the main thread: the window in front gets the foreground back, then
/// the action runs, off the main thread. Sent apart, the view's close and the action
/// raced: a close handled last restored a window « Réduire » had just minimized, and the
/// keystroke actions could find the panel still in front.
pub fn act_from_menu(app: &AppHandle, action: AppAction) {
    let target = app.state::<ActiveState>().record().window;
    crate::panel::later(app, move |app| {
        if let Some(action) = crate::panel::close(app, Choice::Act(action, target)) {
            let app = app.clone();
            tauri::async_runtime::spawn_blocking(move || act(&app, action));
        }
    });
}

/// Closes the bar's panel, giving the foreground to the window `id` names in the last
/// list, while the panel still holds it (see [`berth_shell::give_foreground`]); never to
/// the window in front at the opening, which would take it back. A stale id still closes
/// the panel.
///
/// # Errors
///
/// [`ActivateRefusal::StaleWindow`] when the id is not in the last list, or the active
/// application changed since.
pub fn activate_from_menu(app: &AppHandle, id: u32) -> Result<(), ActivateRefusal> {
    let listed = app.state::<ActiveState>().record().listed(id);
    let choice = activation_choice(listed);
    crate::panel::later(app, move |app| {
        crate::panel::close(app, choice);
    });
    listed.map(|_| ()).ok_or(ActivateRefusal::StaleWindow)
}

/// The closing choice for a window picked in « Fenêtre »: `None` when its id was stale.
fn activation_choice(listed: Option<WindowHandle>) -> Choice {
    listed.map_or(Choice::Dismiss, Choice::Activate)
}

/// Performs `action` on the window in front; nothing on the desktop. May block: call off
/// the main thread.
fn act(app: &AppHandle, action: AppAction) {
    let window = app.state::<ActiveState>().record().window;
    match (window, action.route()) {
        (Some(window), Route::Place(key)) => placement::place(app, window, key),
        (Some(window), Route::Act(request)) => berth_shell::act(window, request),
        (None, _) => {}
    }
}

/// Lists the active application's windows, those of all its processes, with fresh ids.
/// May block: call off the main thread.
pub fn windows(app: &AppHandle) -> Vec<AppWindowItem> {
    let state = app.state::<ActiveState>();
    let Some(window) = state.record().window else {
        return Vec::new();
    };
    let found = berth_shell::sibling_windows(window);
    let mut active = state.record();
    if active.window != Some(window) {
        return Vec::new();
    }
    let handles: Vec<WindowHandle> = found.iter().map(|w| w.window).collect();
    let ids = active.list(&handles);
    found
        .into_iter()
        .zip(ids)
        .map(|(w, id)| AppWindowItem {
            id,
            current: active.window == Some(w.window),
            title: w.title,
        })
        .collect()
}

/// Whether the window in front is maximized, for the « Agrandir » / « Restaurer » entry;
/// `false` on the desktop.
pub fn maximized(app: &AppHandle) -> bool {
    let window = app.state::<ActiveState>().record().window;
    window.is_some_and(berth_shell::is_maximized)
}

/// The active application's icon as a `data:` URL while `id` is its id.
pub fn icon(app: &AppHandle, id: &str) -> Option<String> {
    let state = app.try_state::<ActiveState>()?;
    let active = state.record();
    active
        .icon
        .as_ref()
        .filter(|(known, _)| known == id)
        .map(|(_, url)| url.clone())
}

#[cfg(test)]
mod tests;
