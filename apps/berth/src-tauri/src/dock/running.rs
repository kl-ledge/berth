//! The applications the dock shows as open, from berth-shell's window list to the core,
//! and the icons the dock view fetches.
//!
//! [`refresh`] groups the taskbar windows by [`AppKey`], reads the name and icon of a key it
//! has not seen yet, and gives the core the running apps, with the monitor of each window,
//! and the key and the monitor in front. [`moved`] asks for another reading when a window
//! changes screen. [`Running`], in [`record`], keeps what was read, each icon as a `data:`
//! URL handed out by [`icon`] like the tray's, and the icons of the pinned apps, read at
//! start and when an app is pinned. The window ids of the dock's window list come from the last [`Running::list`],
//! those of the preview panel from the last [`Running::list_preview`], never a raw handle.
//! It decides neither the dock's order nor what a click does: the core and
//! [`actions`] do.
//!
//! Threading: [`refresh`], [`refresh_and_settle`] and [`refresh_pinned`] only post jobs to
//! one worker thread and return, so the shell's event listener, which also drives the bars,
//! never waits on a slow icon. The worker ([`worker`]) merges the jobs queued behind the first, which also runs
//! the pinned and running reads one at a time. The [`RunningState`] lock and the core lock
//! are never nested, and neither is held while another application's name or icon is read.

mod actions;
mod pinned;
mod record;
mod screens;
mod worker;

use std::sync::mpsc::Sender;
use std::sync::{Mutex, MutexGuard, PoisonError};

use berth_core::dock::AppKey;
use berth_core::layout::MonitorId;
use berth_shell::{AppIdentity, TaskWindow, WindowHandle, DOCK_ICON_PX};
use tauri::{AppHandle, Manager};

use crate::app::{sync_and_publish_later, Shared};
use crate::preview;
pub use actions::{
    click, close, identity, listed_window, number_preview, preview_windows, previewed_window,
    window_count, windows, ListedWindow,
};
use record::Running;
use screens::Screens;
use worker::Job;
pub use worker::{refresh, refresh_and_settle, refresh_pinned, start};

/// The taskbar windows of one application, topmost first.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Group {
    key: AppKey,
    /// What launching the application opens.
    target: String,
    windows: Vec<WindowHandle>,
}

/// The dock's key for an application.
fn app_key(app: &AppIdentity) -> AppKey {
    match app {
        AppIdentity::Exe(path) => AppKey::exe(path),
        AppIdentity::Aumid(id) => AppKey::aumid(id),
    }
}

/// What launching an application opens: its executable, or the shell's entry for a Store
/// application. Source: <https://learn.microsoft.com/windows/uwp/launch-resume/launch-default-app>
fn launch_target(app: &AppIdentity) -> String {
    match app {
        AppIdentity::Exe(path) => path.clone(),
        AppIdentity::Aumid(id) => format!("shell:AppsFolder\\{id}"),
    }
}

/// The taskbar windows, with Berth's settings window among them: the dock gives it back
/// like another program's window once another one covers it.
fn task_windows() -> Vec<TaskWindow> {
    let own: Vec<WindowHandle> = crate::windows::settings_handle().into_iter().collect();
    berth_shell::task_windows_with(&own)
}

/// The screen each of `windows` is on now.
fn read_screens(windows: impl Iterator<Item = WindowHandle>) -> Screens {
    let mut screens = Screens::default();
    screens.read(
        windows
            .filter_map(|w| Some((w, berth_shell::window_screen(w)?)))
            .collect(),
        |screen| berth_shell::screen_id(screen).map(MonitorId),
    );
    screens
}

/// Groups `windows` by application, in the order each application first appears.
fn group(windows: &[TaskWindow]) -> Vec<Group> {
    let mut groups: Vec<Group> = Vec::new();
    for w in windows {
        let key = app_key(&w.app);
        match groups.iter_mut().find(|g| g.key == key) {
            Some(g) => g.windows.push(w.window),
            None => groups.push(Group {
                key,
                target: launch_target(&w.app),
                windows: vec![w.window],
            }),
        }
    }
    groups
}

/// Whether `key` is the pending UAC prompt's: `consent.exe`, which shows no window of its
/// own in the taskbar but that one.
fn is_prompt_key(key: &AppKey) -> bool {
    *key == AppKey::exe(&berth_shell::consent_path())
}

/// Records that `window` asks for attention, unless it is already in front, then reads
/// the running apps again. From the shell's event listener.
pub fn attention(app: &AppHandle, window: WindowHandle) {
    let front = berth_shell::foreground_window().map(|w| w.0);
    let changed = app
        .state::<RunningState>()
        .running()
        .attention
        .flash(window.0, front);
    if changed {
        refresh(app);
    }
}

/// Reads the running apps again when `window`, listed in the dock, is on another screen
/// than at the last reading. Called at every step of a move, from the shell's event
/// listener, or from the main thread for Berth's own window: it only compares, and asks
/// for one reading per change of screen.
pub fn moved(app: &AppHandle, window: WindowHandle) {
    let Some(state) = app.try_state::<RunningState>() else {
        return;
    };
    let Some(now) = berth_shell::window_screen(window) else {
        return;
    };
    let changed = state.running().screens.moved(window, now);
    if changed {
        refresh(app);
    }
}

/// The [`Running`] record and the worker's queue, as managed state.
pub struct RunningState {
    running: Mutex<Running>,
    jobs: Sender<Job>,
}

impl RunningState {
    fn running(&self) -> MutexGuard<'_, Running> {
        self.running.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Reads the taskbar windows, and the name and icon of each application not seen yet,
/// then gives the core the running apps, and the key and the monitor in front; publishes when
/// they changed. An open preview panel reads its windows again each time.
/// Worker only. An application whose name cannot be read is not remembered, so that the
/// next reading tries again.
pub(super) fn read_running(app: &AppHandle) {
    let state = app.state::<RunningState>();
    let groups = group(&task_windows());
    // Every running group, pinned or not, before any lock: the shell hook's table.
    super::min_rect::set_windows(app, window_keys(&groups));
    let front = berth_shell::foreground_window();
    let unknown: Vec<Group> = state.running().unknown(&groups).cloned().collect();
    let read: Vec<(AppKey, String, Option<Vec<u8>>)> = unknown
        .into_iter()
        .filter_map(|g| {
            let info = g.windows.first().and_then(|&w| berth_shell::app_info(w))?;
            // The prompt's icon is the shield app_info gives, not consent.exe's own.
            let png = if is_prompt_key(&g.key) {
                info.icon_png
            } else {
                berth_shell::target_icon_png(&g.target, DOCK_ICON_PX).or(info.icon_png)
            };
            Some((g.key, info.name, png))
        })
        .collect();
    let open: Vec<WindowHandle> = groups.iter().flat_map(|g| g.windows.clone()).collect();
    // After the slow readings above, as close as possible to the moment they are recorded.
    let screens = read_screens(open.iter().copied());
    let given = {
        let mut running = state.running();
        running.screens = screens;
        running.see(&open, berth_shell::is_window);
        for (key, name, png) in read {
            running.learn(key, name, png.as_deref());
        }
        running.forget_gone(&groups);
        // A Berth window in front leaves the application before it the active one; the
        // settings window, which the dock lists, is the active one itself.
        let settings = crate::windows::settings_handle();
        if let Some(window) =
            front.filter(|&w| !berth_shell::is_own_window(w) || Some(w) == settings)
        {
            running.front = Some(window);
        }
        let front = running.front;
        running.update_attention(front, berth_shell::is_window);
        running.news(&groups)
    };
    // `moved` ignores a window not recorded yet: one that changed screen since it was read
    // above would keep the old one.
    for &window in &open {
        moved(app, window);
    }
    // Even when the core learns nothing: a window may have replaced another, or only a
    // title have changed.
    preview::relist_later(app);
    let Some(given) = given else {
        return;
    };
    {
        let shared = app.state::<Shared>();
        let mut core = shared.lock();
        core.set_running(given.apps);
        core.set_active_key(given.active_key);
        core.set_active_monitor(given.active_monitor);
    }
    sync_and_publish_later(app);
}

/// Each window of `groups` with its group's key, group by group, topmost first: what the
/// minimize table matches a minimizing window against.
fn window_keys(groups: &[Group]) -> Vec<(WindowHandle, AppKey)> {
    groups
        .iter()
        .flat_map(|g| g.windows.iter().map(|&w| (w, g.key.clone())))
        .collect()
}

/// The dock icon with id `id` as a `data:` URL; `None` once no app uses it.
pub fn icon(app: &AppHandle, id: &str) -> Option<String> {
    app.try_state::<RunningState>()?.running().image(id)
}

#[cfg(test)]
mod tests;
