//! What the dock does to an application: a click (launch, bring forward or minimize, as
//! [`decide`] chooses), its window list, closing it.
//!
//! Each action reads the taskbar windows afresh rather than the last refresh's, and may
//! block on the shell or on another application: call them off the main thread.

use berth_core::core::Refusal;
use berth_core::dock::AppKey;
use berth_core::files::FileAction;
use berth_shell::{TaskWindow, WindowAction, WindowHandle};
use tauri::{AppHandle, Manager};

use super::{app_key, Group, RunningState};
use crate::app::Shared;
use crate::files;
use crate::foreground::{ActivateRefusal, AppWindowItem};
use crate::log;

/// What a click on a dock app does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Click {
    /// Start the application (again).
    Launch,
    /// Bring this window forward.
    Activate(WindowHandle),
    /// Minimize this window, the one in front.
    Minimize(WindowHandle),
}

/// The window in front when the dock is clicked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Front {
    /// The foreground window.
    pub window: WindowHandle,
    /// It is minimized: Windows may leave the foreground on a window it just minimized
    /// when no other window takes it, so being in front does not mean being seen.
    pub minimized: bool,
}

/// The click on an app with `windows` (topmost first) while `front` is in front: without a
/// window, or asked for a new instance, launch; in front and shown, minimize it; in front
/// but minimized, restore it; else bring the topmost window forward.
pub(super) fn decide(windows: &[WindowHandle], front: Option<Front>, new_instance: bool) -> Click {
    if new_instance {
        return Click::Launch;
    }
    match (windows.first(), front) {
        (None, _) => Click::Launch,
        (Some(_), Some(front)) if windows.contains(&front.window) => {
            if front.minimized {
                Click::Activate(front.window)
            } else {
                Click::Minimize(front.window)
            }
        }
        (Some(&top), _) => Click::Activate(top),
    }
}

/// The key of the application whose window is `front`, if it has one in `groups`.
pub(super) fn active_key(groups: &[Group], front: Option<WindowHandle>) -> Option<AppKey> {
    let front = front?;
    groups
        .iter()
        .find(|g| g.windows.contains(&front))
        .map(|g| g.key.clone())
}

/// The taskbar windows of the application `key`, topmost first.
fn windows_of(key: &AppKey) -> Vec<TaskWindow> {
    let mut windows = berth_shell::task_windows();
    windows.retain(|w| app_key(&w.app) == *key);
    windows
}

/// Launches, brings forward or minimizes the application `key`, as [`decide`] chooses.
/// The Files slot launches through [`files::open`], with its Explorer fallback. A launch
/// the shell refuses is logged.
///
/// # Errors
///
/// [`Refusal::UnknownApp`] when `key` is neither pinned nor running.
pub fn click(app: &AppHandle, key: &AppKey, new_instance: bool) -> Result<(), Refusal> {
    let (target, is_files) = {
        let shared = app.state::<Shared>();
        let core = shared.lock();
        let target = core.dock_target(key).ok_or(Refusal::UnknownApp)?;
        (target, core.is_files_key(key))
    };
    let windows: Vec<WindowHandle> = windows_of(key).iter().map(|w| w.window).collect();
    let front = berth_shell::foreground_window().map(|window| Front {
        window,
        minimized: berth_shell::is_minimized(window),
    });
    match decide(&windows, front, new_instance) {
        Click::Launch if is_files => {
            if let Err(e) = files::open(app, FileAction::Launch) {
                log::line(&format!("dock: launch the file manager: {e}"));
            }
        }
        Click::Launch => {
            if let Err(e) = berth_shell::launch(&berth_shell::Launch::File(target.clone())) {
                log::line(&format!("dock: launch {target}: {e}"));
            }
        }
        Click::Activate(window) => {
            berth_shell::activate(window);
        }
        Click::Minimize(window) => berth_shell::act(window, WindowAction::Minimize),
    }
    Ok(())
}

/// Lists the windows of the application `key`, topmost first, with fresh ids.
pub fn windows(app: &AppHandle, key: &AppKey) -> Vec<AppWindowItem> {
    let windows = windows_of(key);
    let mut pids: Vec<u32> = windows.iter().map(|w| w.pid).collect();
    pids.sort_unstable();
    pids.dedup();
    let titled: Vec<berth_shell::AppWindow> = pids
        .into_iter()
        .flat_map(berth_shell::app_windows)
        .collect();
    let listed: Vec<(WindowHandle, String)> = windows
        .iter()
        .filter_map(|w| {
            let found = titled.iter().find(|t| t.window == w.window)?;
            Some((w.window, found.title.clone()))
        })
        .collect();
    let front = berth_shell::foreground_window();
    let handles: Vec<WindowHandle> = listed.iter().map(|&(w, _)| w).collect();
    let ids = app.state::<RunningState>().running().list(&handles);
    listed
        .into_iter()
        .zip(ids)
        .map(|((window, title), id)| AppWindowItem {
            id,
            title,
            current: front == Some(window),
        })
        .collect()
}

/// The window `id` names in the last [`windows`] list, to bring forward.
///
/// # Errors
///
/// [`ActivateRefusal::StaleWindow`] when the id is not in the last list.
pub fn listed_window(app: &AppHandle, id: u32) -> Result<WindowHandle, ActivateRefusal> {
    app.state::<RunningState>()
        .running()
        .listed(id)
        .ok_or(ActivateRefusal::StaleWindow)
}

/// Asks every window of the application `key` to close (`WM_CLOSE`, posted: the
/// application may ask to save first).
pub fn close(key: &AppKey) {
    for w in windows_of(key) {
        berth_shell::act(w.window, WindowAction::Close);
    }
}
