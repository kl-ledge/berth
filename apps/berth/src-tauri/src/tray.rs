//! The notification area, from berth-shell's [`TrayHost`] to the core, and the clicks back
//! to the applications.
//!
//! [`Icons`] keeps the icons and their images, handed out by [`image`] like the media
//! cover. It does not decide which icons are pinned: the core does.
//!
//! Threading: the host's callback runs inside the `WM_COPYDATA` an application sent, which
//! waits until it returns. The callback therefore only queues the event; a worker thread
//! applies it, then takes the core lock for `set_tray` alone and posts the publication. The
//! icon table lock and the core lock are never nested, and neither is held while a click is
//! sent.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use berth_core::bar::TrayKey;
use berth_shell::{TrayClick, TrayEvent, TrayHost, WindowHandle};
use serde::Deserialize;
use tauri::{AppHandle, Manager};

use crate::app::{sync_and_publish_later, Shared};
use crate::bar::hold::{self, MenuHold};
use crate::log;
use crate::taskbar;

mod icons;

use icons::Icons;

/// A click as the view sends it: `"left"`, `"right"` or `"double"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TrayButton {
    /// Left button.
    Left,
    /// Right button.
    Right,
    /// Left double click.
    Double,
}

impl From<TrayButton> for TrayClick {
    fn from(button: TrayButton) -> TrayClick {
        match button {
            TrayButton::Left => TrayClick::Left,
            TrayButton::Right => TrayClick::Right,
            TrayButton::Double => TrayClick::Double,
        }
    }
}

/// The running host and the icon table, shared by the worker and the commands.
#[derive(Default)]
struct TrayBridge {
    host: Mutex<Option<TrayHost>>,
    icons: Mutex<Icons>,
}

impl TrayBridge {
    fn host(&self) -> MutexGuard<'_, Option<TrayHost>> {
        self.host.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn icons(&self) -> MutexGuard<'_, Icons> {
        self.icons.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Starts the worker, then the host, and keeps the host until [`release`]. When the host
/// cannot start, the bar shows no icon and the cause is logged.
///
/// The host's own broadcast at its start is not enough: Berth hides the native taskbar at
/// the same moment, Explorer shows it again and again for a few seconds, and each show
/// puts its window back above the spy. On 17 December 2026 the icons of Claude, Ledge
/// Desktop, Codex, Teams, Kaspersky and Cisco were missing from a Berth started hours
/// after them: none had reached the spy, and as none of them changes its icon by itself,
/// they would have stayed out of the bar until an Explorer restart. A `TaskbarCreated`
/// broadcast sent later brought all six in. The icons are therefore asked for again once
/// the taskbar is quiet, as after a restart ([`recollect_later`]).
pub fn start(app: &AppHandle) {
    app.manage(TrayBridge::default());
    app.manage(MenuHold::default());
    let (queue, events) = mpsc::channel();
    let handle = app.clone();
    let worker = thread::Builder::new()
        .name("berth-tray-events".into())
        .spawn(move || apply_events(&handle, &events));
    if let Err(e) = worker {
        log::line(&format!("tray: worker not started: {e}"));
        return;
    }
    // A send fails only once the worker is gone; the event is then of no use.
    match TrayHost::spawn(move |event| {
        let _ = queue.send(event);
    }) {
        Ok(host) => {
            *app.state::<TrayBridge>().host() = Some(host);
            recollect_later(app);
        }
        Err(e) => log::line(&format!("tray: host not started: {e}")),
    }
}

/// Body of the worker: applies each event, with those queued behind it, then gives the
/// core the icons when they changed. Ends when the host is gone.
fn apply_events(app: &AppHandle, events: &Receiver<TrayEvent>) {
    let mut last = Vec::new();
    while let Ok(event) = events.recv() {
        let bridge = app.state::<TrayBridge>();
        let present = {
            let mut icons = bridge.icons();
            icons.apply(event);
            events.try_iter().for_each(|event| icons.apply(event));
            icons.present()
        };
        if present != last {
            last.clone_from(&present);
            app.state::<Shared>().lock().set_tray(present);
            sync_and_publish_later(app);
        }
    }
}

/// Sends `button` to the icon `key` names, at the cursor; a key with no icon is ignored.
/// A right click may open the application's menu over the tray list: see [`hold`].
pub fn click(app: &AppHandle, key: &TrayKey, button: TrayButton) {
    let bridge = app.state::<TrayBridge>();
    let Some(id) = bridge.icons().icon(key) else {
        return;
    };
    if button == TrayButton::Right {
        hold::begin(app, WindowHandle(id.window));
    }
    if let Some(host) = bridge.host().as_ref() {
        host.click(id, button.into(), berth_shell::cursor_position());
    };
}

/// The image with id `id` as a `data:` URL; `None` once no icon uses it.
pub fn image(app: &AppHandle, id: &str) -> Option<String> {
    app.try_state::<TrayBridge>()?.icons().image(id)
}

/// How long Explorer must have left its new taskbar alone before the icons are asked for
/// again.
const RECOLLECT_QUIET: Duration = Duration::from_secs(2);

/// Longest wait for that quiet before asking anyway.
const RECOLLECT_LONGEST: Duration = Duration::from_secs(15);

/// How often [`recollect_later`] looks at the taskbar.
const RECOLLECT_POLL: Duration = Duration::from_millis(250);

/// Whether to collect the icons again, `waited` after an Explorer restart or the host's
/// start, when the native taskbar last showed `quiet_for` ago (`None`: no hidden taskbar
/// to watch).
///
/// The quiet time counts from the restart at the earliest: a show seen before it (at
/// Berth's start) says nothing of the new taskbar, which may not have shown yet.
fn recollect_due(quiet_for: Option<Duration>, waited: Duration) -> bool {
    let quiet = quiet_for.map_or(waited, |quiet| quiet.min(waited));
    quiet >= RECOLLECT_QUIET || waited >= RECOLLECT_LONGEST
}

/// Has every icon collected again after an Explorer restart, or after the host's start
/// ([`start`]), once [`recollect_due`].
///
/// Asked too early, the applications' answers go to Explorer's new taskbar rather than to
/// the spy: the integration bench lost 13 icons of 17 with a fixed 1 s wait, while
/// Explorer was still showing its taskbar.
///
/// A second restart during the wait replaces the first one's wait, or the start's.
pub fn recollect_later(app: &AppHandle) {
    static RESTARTS: AtomicU64 = AtomicU64::new(0);
    let mine = next_restart(&RESTARTS);
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let start = Instant::now();
        loop {
            tokio::time::sleep(RECOLLECT_POLL).await;
            if !is_newest(&RESTARTS, mine) {
                return;
            }
            if recollect_due(taskbar::since_last_show(), start.elapsed()) {
                recollect(&app);
                return;
            }
        }
    });
}

/// Counts one more Explorer restart in `restarts`; returns its number.
fn next_restart(restarts: &AtomicU64) -> u64 {
    restarts.fetch_add(1, Ordering::SeqCst) + 1
}

/// Whether restart `mine` is still the newest one counted in `restarts`.
fn is_newest(restarts: &AtomicU64, mine: u64) -> bool {
    restarts.load(Ordering::SeqCst) == mine
}

/// Tells the tray host of an Explorer restart at once, so that the icons the applications
/// send to Explorer's own broadcast count as alive.
pub fn mark_restart(app: &AppHandle) {
    if let Some(bridge) = app.try_state::<TrayBridge>() {
        if let Some(host) = bridge.host().as_ref() {
            host.mark_restart();
        }
    }
}

fn recollect(app: &AppHandle) {
    if let Some(bridge) = app.try_state::<TrayBridge>() {
        if let Some(host) = bridge.host().as_ref() {
            host.recollect();
        }
    }
}

/// Destroys the host, which broadcasts `TaskbarCreated` so that the applications give
/// their icons to Explorer alone; returns whether there was one. Call from the exit, never
/// from the worker (the drop joins the tray thread).
pub fn release(app: &AppHandle) -> bool {
    let host = app.try_state::<TrayBridge>().and_then(|b| b.host().take());
    // Dropped outside the lock: the drop waits for the tray thread.
    match host {
        Some(host) => {
            drop(host);
            true
        }
        None => false,
    }
}

#[cfg(test)]
mod tests;
