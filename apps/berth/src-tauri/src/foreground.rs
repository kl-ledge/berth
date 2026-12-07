//! The application in front, for the bar: its name and icon in the core, the target of its
//! menu's actions and the list of its windows.
//!
//! Only windows of other programs count: when one of Berth's windows takes the foreground
//! (a bar panel, the tile menu), the application before it stays the active one. The
//! desktop means no application. The [`AppInfo`] is read by the caller's thread (the event
//! listener's) without any lock, then stored under the [`ActiveState`] lock, inside which
//! the core lock is taken for `set_active_app`.
//!
//! Window ids handed to the view come from the last [`windows`] list, never a raw handle:
//! the view cannot name a window it was not offered.

use std::sync::{Mutex, MutexGuard, PoisonError};

use berth_core::snapshot::ActiveApp;
use berth_shell::{AppInfo, WindowAction, WindowHandle};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::app::{sync_and_publish_later, Shared};
use crate::bar::{self, Choice};
use crate::png::{png_data_url, png_id};

/// An action of the active application's menu, as the view sends it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AppAction {
    /// Minimize the window.
    Minimize,
    /// Maximize it, or restore it when maximized.
    ToggleMaximize,
    /// Send F11.
    Fullscreen,
    /// Snap it to the left half.
    SnapLeft,
    /// Snap it to the right half.
    SnapRight,
    /// Close the window.
    Close,
    /// Close every window of the application.
    QuitApp,
    /// Send F1.
    Help,
}

impl From<AppAction> for WindowAction {
    fn from(action: AppAction) -> WindowAction {
        match action {
            AppAction::Minimize => WindowAction::Minimize,
            AppAction::ToggleMaximize => WindowAction::ToggleMaximize,
            AppAction::Fullscreen => WindowAction::Fullscreen,
            AppAction::SnapLeft => WindowAction::SnapLeft,
            AppAction::SnapRight => WindowAction::SnapRight,
            AppAction::Close => WindowAction::Close,
            AppAction::QuitApp => WindowAction::QuitApp,
            AppAction::Help => WindowAction::Help,
        }
    }
}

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

/// What is known of the application in front.
#[derive(Debug, Default)]
struct Active {
    /// The foreign window in front; `None` on the desktop.
    window: Option<WindowHandle>,
    /// Its process, when Windows revealed it.
    pid: Option<u32>,
    /// What the core was last given.
    app: Option<ActiveApp>,
    /// The icon's id and `data:` URL.
    icon: Option<(String, String)>,
    /// The last window list: ids and their windows.
    listed: Vec<(u32, WindowHandle)>,
    /// The id the next listed window gets; ids are never reused.
    next_id: u32,
    /// Whether a foreground change was recorded; the reading at start then counts no more.
    seen: bool,
}

impl Active {
    /// Records `window` in front (`None`: the desktop) and what owns it. Returns the app to
    /// give the core when it changed. `initial` marks the reading at start, which a later
    /// foreground change may overtake.
    fn record(
        &mut self,
        window: Option<WindowHandle>,
        info: Option<AppInfo>,
        initial: bool,
    ) -> Option<Option<ActiveApp>> {
        if initial && self.seen {
            return None;
        }
        self.seen = true;
        let pid = info.as_ref().map(|i| i.pid);
        if pid != self.pid {
            self.listed.clear();
        }
        // A window whose application is unknown is not shown, so no action may target it.
        self.window = window.filter(|_| info.is_some());
        self.pid = pid;
        let app = info.map(|info| ActiveApp {
            icon_id: info.icon_png.as_deref().map(|png| self.keep_icon(png)),
            name: info.name,
        });
        if app.as_ref().is_none_or(|a| a.icon_id.is_none()) {
            self.icon = None;
        }
        (app != self.app).then(|| {
            self.app.clone_from(&app);
            app
        })
    }

    /// Makes `png` the icon, encoding it only when its bytes changed; returns its id.
    fn keep_icon(&mut self, png: &[u8]) -> String {
        let id = png_id(png);
        if self.icon.as_ref().is_none_or(|(known, _)| *known != id) {
            self.icon = Some((id.clone(), png_data_url(png)));
        }
        id
    }

    /// Replaces the window list with `windows`, giving each a new id.
    fn list(&mut self, windows: &[WindowHandle]) -> Vec<u32> {
        self.listed = windows
            .iter()
            .map(|&window| {
                self.next_id = self.next_id.wrapping_add(1);
                (self.next_id, window)
            })
            .collect();
        self.listed.iter().map(|&(id, _)| id).collect()
    }

    /// The window `id` names in the last list.
    fn listed(&self, id: u32) -> Option<WindowHandle> {
        self.listed.iter().find(|&&(i, _)| i == id).map(|&(_, w)| w)
    }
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
pub fn foreign(app: &AppHandle, window: WindowHandle, desktop: bool) {
    let info = if desktop {
        None
    } else {
        berth_shell::app_info(window)
    };
    store(app, (!desktop).then_some(window), info, false);
}

/// Reads the window in front at start, on a thread of its own, like [`foreign`]; a
/// foreground change seen meanwhile wins.
pub fn start(app: &AppHandle, window: WindowHandle) {
    let handle = app.clone();
    std::thread::spawn(move || {
        let desktop = berth_shell::is_desktop(window);
        let info = (!desktop).then(|| berth_shell::app_info(window)).flatten();
        store(&handle, (!desktop).then_some(window), info, true);
    });
}

/// Records the change and gives it to the core under the [`ActiveState`] lock, so that two
/// threads store in the order they recorded (lock order: `ActiveState`, then the core; no
/// code takes them the other way).
fn store(app: &AppHandle, window: Option<WindowHandle>, info: Option<AppInfo>, initial: bool) {
    let state = app.state::<ActiveState>();
    let mut active = state.record();
    if let Some(changed) = active.record(window, info, initial) {
        app.state::<Shared>().lock().set_active_app(changed);
        drop(active);
        sync_and_publish_later(app);
    }
}

/// Closes the menu of bar `label`, then performs `action` on the window in front.
///
/// In this order on the main thread: the window in front gets the foreground back, then
/// the action runs, off the main thread. Sent apart, the view's close and the action
/// raced: a close handled last restored a window « Réduire » had just minimized, and the
/// keystroke actions could find the bar still in front.
pub fn act_from_menu(app: &AppHandle, label: &str, action: AppAction) {
    let label = label.to_owned();
    let target = app.state::<ActiveState>().record().window;
    bar::later(app, move |app| {
        if let Some(action) = bar::close_panel(&label, Choice::Act(action, target)) {
            let app = app.clone();
            tauri::async_runtime::spawn_blocking(move || act(&app, action));
        }
    });
}

/// Closes the menu of bar `label`, giving the foreground to the window `id` names in the
/// last list, while the bar still holds it (see [`berth_shell::give_foreground`]); never to
/// the window in front at the opening, which would take it back. A stale id still closes
/// the panel.
///
/// # Errors
///
/// [`ActivateRefusal::StaleWindow`] when the id is not in the last list, or the active
/// application changed since.
pub fn activate_from_menu(app: &AppHandle, label: &str, id: u32) -> Result<(), ActivateRefusal> {
    let listed = app.state::<ActiveState>().record().listed(id);
    let choice = activation_choice(listed);
    let label = label.to_owned();
    bar::later(app, move |_| {
        bar::close_panel(&label, choice);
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
    if let Some(window) = window {
        berth_shell::act(window, action.into());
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
