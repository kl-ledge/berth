//! What a dock does to an application: a click (launch, bring forward or minimize, as
//! [`choose`] decides), its window list, closing it.
//!
//! An action comes from one dock, named by its monitor, and is about the windows that dock
//! aims at ([`aimed`]); without a monitor, about all of them. Each reads the taskbar windows
//! afresh rather than the last refresh's ([`window_count`] aside), and may block on the
//! shell or on another application: call them off the main thread.

use berth_core::core::Refusal;
use berth_core::dock::{Aimed, AppKey, DockScope};
use berth_core::files::FileAction;
use berth_core::layout::MonitorId;
use berth_shell::{TaskWindow, WindowAction, WindowHandle};
use tauri::{AppHandle, Manager};

use super::{app_key, is_prompt_key, read_screens, Group, RunningState, Screens};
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

/// The click on the pending UAC prompt with `windows` (topmost first): bring the topmost
/// forward, which opens the prompt on the secure desktop; never a launch nor a minimize.
/// `None` without a window.
pub(super) fn decide_prompt(windows: &[WindowHandle]) -> Option<Click> {
    windows.first().map(|&top| Click::Activate(top))
}

/// The click on an app with `windows`: [`decide_prompt`] for the pending UAC prompt,
/// else [`decide`], but windows that are not `local`, on the dock's own screen, are brought
/// forward where they are, never minimized. `None` when there is nothing to do.
pub(super) fn choose(
    prompt: bool,
    windows: &[WindowHandle],
    front: Option<Front>,
    new_instance: bool,
    local: bool,
) -> Option<Click> {
    if prompt {
        return decide_prompt(windows);
    }
    Some(match decide(windows, front, new_instance) {
        Click::Minimize(window) if !local => Click::Activate(window),
        click => click,
    })
}

/// The windows « Fermer » closes among those `aimed` at: the dock's own screen's only.
pub(super) fn closable<T>(aimed: Aimed<T>) -> Vec<T> {
    if aimed.local {
        aimed.windows
    } else {
        Vec::new()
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
    let mut windows = super::task_windows();
    windows.retain(|w| app_key(&w.app) == *key);
    windows
}

/// Which windows of `key` a dock of scope `dock` acts on. All of the pending UAC prompt's:
/// it is answered from every dock, whatever its screen (ADR 0019).
pub(super) fn scope_for(key: &AppKey, dock: DockScope) -> DockScope {
    if is_prompt_key(key) {
        DockScope::All
    } else {
        dock
    }
}

/// Which windows of `key` the dock on `monitor` acts on ([`scope_for`]). Takes the core's
/// lock.
fn scope(app: &AppHandle, key: &AppKey, monitor: Option<&MonitorId>) -> DockScope {
    let dock = app.state::<Shared>().lock().dock_scope(monitor);
    scope_for(key, dock)
}

/// The windows of the application `key` the dock on `monitor` acts on, topmost first, from
/// the screen each is on now.
fn aimed(app: &AppHandle, key: &AppKey, monitor: Option<&MonitorId>) -> Aimed<TaskWindow> {
    aimed_by(&scope(app, key, monitor), key)
}

/// The windows of the application `key` a dock of `scope` acts on, topmost first, from the
/// screen each is on now.
fn aimed_by(scope: &DockScope, key: &AppKey) -> Aimed<TaskWindow> {
    let windows = windows_of(key);
    let screens = match scope {
        DockScope::All => Screens::default(),
        DockScope::Screen(_) => read_screens(windows.iter().map(|w| w.window)),
    };
    scope.aim(windows, |w| screens.monitor(w.window))
}

/// Launches, brings forward or minimizes the application `key` from the dock on `monitor`,
/// as [`choose`] decides. The Files slot launches through [`files::open`], with its Explorer
/// fallback. A launch the shell refuses is logged.
///
/// # Errors
///
/// [`Refusal::UnknownApp`] when `key` is neither pinned nor running.
pub fn click(
    app: &AppHandle,
    key: &AppKey,
    new_instance: bool,
    monitor: Option<&MonitorId>,
) -> Result<(), Refusal> {
    let (target, is_files) = {
        let shared = app.state::<Shared>();
        let core = shared.lock();
        let target = core.dock_target(key).ok_or(Refusal::UnknownApp)?;
        (target, core.is_files_key(key))
    };
    let aimed = aimed(app, key, monitor);
    let windows: Vec<WindowHandle> = aimed.windows.iter().map(|w| w.window).collect();
    let front = berth_shell::foreground_window().map(|window| Front {
        window,
        minimized: berth_shell::is_minimized(window),
    });
    let prompt = is_prompt_key(key);
    let Some(choice) = choose(prompt, &windows, front, new_instance, aimed.local) else {
        return Ok(());
    };
    match choice {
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

/// A window of an application, before it gets an id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedWindow {
    /// The window.
    pub window: WindowHandle,
    /// Its title.
    pub title: String,
    /// Whether it is the window in front.
    pub current: bool,
}

/// The titled windows among `windows`, those of the application `key`, in their order. The
/// pending UAC prompt's window, whose process Windows does not reveal, is titled by
/// [`berth_shell::app_info`].
fn titled_windows(key: &AppKey, windows: &[TaskWindow]) -> Vec<ListedWindow> {
    if is_prompt_key(key) {
        let front = berth_shell::foreground_window();
        return windows
            .iter()
            .filter_map(|w| {
                Some(ListedWindow {
                    window: w.window,
                    title: berth_shell::app_info(w.window)?.name,
                    current: front == Some(w.window),
                })
            })
            .collect();
    }
    let mut pids: Vec<u32> = windows.iter().map(|w| w.pid).collect();
    pids.sort_unstable();
    pids.dedup();
    let titled: Vec<berth_shell::AppWindow> = pids
        .into_iter()
        .flat_map(berth_shell::app_windows)
        .collect();
    let front = berth_shell::foreground_window();
    windows
        .iter()
        .filter_map(|w| {
            let found = titled.iter().find(|t| t.window == w.window)?;
            Some(ListedWindow {
                window: w.window,
                title: found.title.clone(),
                current: front == Some(w.window),
            })
        })
        .collect()
}

/// Lists the windows of the application `key` the dock on `monitor` acts on, topmost first,
/// with fresh ids.
pub fn windows(app: &AppHandle, key: &AppKey, monitor: Option<&MonitorId>) -> Vec<AppWindowItem> {
    let listed = titled_windows(key, &aimed(app, key, monitor).windows);
    let handles: Vec<WindowHandle> = listed.iter().map(|w| w.window).collect();
    let ids = app.state::<RunningState>().running().list(&handles);
    listed
        .into_iter()
        .zip(ids)
        .map(|(w, id)| AppWindowItem {
            id,
            title: w.title,
            current: w.current,
        })
        .collect()
}

/// The windows of the application `key` the dock on `monitor` acts on, for the preview
/// panel, in the order they were first seen, so that each keeps its place from one opening
/// to the next. They get their ids from [`number_preview`] once the panel takes the list: a
/// list read for an opening already replaced must not make the panel's ids stale.
pub fn preview_windows(
    app: &AppHandle,
    key: &AppKey,
    monitor: Option<&MonitorId>,
) -> Vec<ListedWindow> {
    let mut listed = titled_windows(key, &aimed(app, key, monitor).windows);
    let handles: Vec<WindowHandle> = listed.iter().map(|w| w.window).collect();
    let order = app
        .state::<RunningState>()
        .running()
        .first_seen_order(&handles);
    listed.sort_by_key(|w| order.iter().position(|o| *o == w.window));
    listed
}

/// Replaces the preview panel's window list with `windows`; returns their new ids, in order.
pub fn number_preview(app: &AppHandle, windows: &[WindowHandle]) -> Vec<u32> {
    app.state::<RunningState>().running().list_preview(windows)
}

/// The window `id` names in the preview panel's list.
///
/// # Errors
///
/// [`ActivateRefusal::StaleWindow`] when the id is not in the last list.
pub fn previewed_window(app: &AppHandle, id: u32) -> Result<WindowHandle, ActivateRefusal> {
    app.state::<RunningState>()
        .running()
        .previewed(id)
        .ok_or(ActivateRefusal::StaleWindow)
}

/// How many windows of the application `key` the dock on `monitor` acts on, from the last
/// refresh; 0 when it is not running. The preview panel opens from one.
pub fn window_count(app: &AppHandle, key: &AppKey, monitor: Option<&MonitorId>) -> u32 {
    let scope = scope(app, key, monitor);
    let count = app.state::<RunningState>().running().count(key, &scope);
    previewable(key, count)
}

/// How many of the `count` windows of the application `key` a preview panel may show: none
/// of the pending UAC prompt's, which has no picture and is answered, not closed.
pub(super) fn previewable(key: &AppKey, count: usize) -> u32 {
    if is_prompt_key(key) {
        return 0;
    }
    u32::try_from(count).unwrap_or(u32::MAX)
}

/// The name and icon id of the running application `key`, once it was read.
pub fn identity(app: &AppHandle, key: &AppKey) -> Option<(String, Option<String>)> {
    let state = app.state::<RunningState>();
    let running = state.running();
    let known = running.known.get(key)?;
    Some((known.name.clone(), known.icon_id.clone()))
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

/// Asks the windows of the application `key` on the screen of the dock on `monitor` to close
/// (`WM_CLOSE`, posted: the application may ask to save first); none when it has none there.
/// Every window when that dock shows them all, but none when `monitor` is no longer connected
/// ([`berth_core::core::Core::dock_close_scope`]). Refused for the pending UAC prompt, which
/// is answered, not closed.
pub fn close(app: &AppHandle, key: &AppKey, monitor: Option<&MonitorId>) {
    if is_prompt_key(key) {
        log::line("dock: close refused for the elevation prompt");
        return;
    }
    let scope = app.state::<Shared>().lock().dock_close_scope(monitor);
    let Some(scope) = scope else {
        log::line("dock: close ignored, its dock's screen is gone");
        return;
    };
    for w in closable(aimed_by(&scope, key)) {
        berth_shell::act(w.window, WindowAction::Close);
    }
}
