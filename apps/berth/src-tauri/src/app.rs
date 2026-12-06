//! Assembly of the application: settings, monitors, core and system events. The
//! guard, start with Windows and the clean exit are in [`crate::lifecycle`].
//!
//! Owns the one [`Core`] behind a mutex. Every intent goes through [`intent`]:
//! lock, call the core, save, unlock, then post [`sync_and_publish_later`].
//!
//! Lock rule: no code ever waits on the main thread while holding the core
//! lock. The main thread may therefore take the lock; it is the one that reads
//! the placement and snapshot it applies, so the last state applied is always
//! the latest one, whatever order other threads posted in.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use berth_core::core::{Core, Refusal};
use berth_core::layout::{primary_of, MonitorId, MonitorInfo, Rect};
use berth_core::settings;
use berth_core::snapshot::Snapshot;
use berth_shell::{EventListener, ShellEvent};
use tauri::{App, AppHandle, Manager};

use crate::front::{self, FrontState};
use crate::lifecycle;
use crate::log;
use crate::media;
use crate::menu::{self, MenuState};
use crate::publish::publish;
use crate::startup::{decide, settings_at_start, Start};
use crate::weather_http::{self, WeatherHttp};
use crate::windows::{self, Tiles};

/// State shared by commands, the event listener and drags.
pub struct Shared {
    core: Mutex<Core>,
    desktop_in_front: AtomicBool,
    settings_path: PathBuf,
}

impl Shared {
    /// Locks the core. See the lock rule in the module docs.
    pub(crate) fn lock(&self) -> MutexGuard<'_, Core> {
        self.core.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Returns the current snapshot.
    pub fn snapshot(&self) -> Snapshot {
        self.lock().snapshot()
    }

    pub(crate) fn desktop_in_front(&self) -> bool {
        self.desktop_in_front.load(Ordering::SeqCst)
    }

    /// Writes the settings; a failure (such as a sharing violation on the
    /// rename) is logged, and the next intent writes them again.
    fn save(&self, core: &Core) {
        if let Err(e) = settings::save(&self.settings_path, core.settings()) {
            log::line(&format!("settings: save failed: {e}"));
        }
    }
}

/// Converts a monitor as Windows reports it into the core's view of it.
pub fn monitor_info(m: &berth_shell::Monitor) -> MonitorInfo {
    let (x, y, w, h) = m.work;
    MonitorInfo {
        id: MonitorId(m.id.clone()),
        work: Rect { x, y, w, h },
        dpi_scale: m.dpi_scale,
        primary: m.primary,
    }
}

fn current_monitors() -> Vec<MonitorInfo> {
    berth_shell::monitors().iter().map(monitor_info).collect()
}

/// Loads settings and monitors, builds the core, starts the weather refresh and
/// the media watcher, and opens the tile windows.
///
/// When Berth must not run (no monitor, settings unreadable or from a newer
/// Berth, after telling the user) it asks the app to exit, sets nothing up
/// and writes nothing.
pub fn setup(app: &mut App) {
    berth_shell::init_dpi_awareness();
    lifecycle::restore_previous_run();
    let monitors = current_monitors();
    let Some(primary) = primary_of(&monitors).map(|m| m.id.clone()) else {
        log::line("start: no monitor found, exiting");
        app.handle().exit(0);
        return;
    };
    let settings_path = berth_shell::settings_dir().join("settings.json");
    let (start, line) = decide(settings::load(&settings_path), &settings_path, &primary);
    if let Some(line) = line {
        log::line(&line);
    }
    let (settings, save_now) = match start {
        Start::Run { settings, save } => (settings, save),
        Start::Exit { message } => {
            berth_shell::show_message("Berth", &message);
            app.handle().exit(0);
            return;
        }
    };
    lifecycle::arm_guard();
    lifecycle::align_autostart(settings.autostart);
    let shared = Shared {
        core: Mutex::new(Core::new(settings, monitors, env!("CARGO_PKG_VERSION"))),
        desktop_in_front: AtomicBool::new(false),
        settings_path,
    };
    let (placed, surface) = {
        let core = shared.lock();
        if save_now {
            shared.save(&core);
        }
        (core.placed(), core.settings().surface)
    };
    app.manage(shared);
    app.manage(Tiles::default());
    app.manage(MenuState::default());
    app.manage(FrontState::default());
    if let Some(window) = berth_shell::foreground_window() {
        if !berth_shell::is_own_window(window) {
            front::foreign_later(app.handle(), window);
        }
    }
    app.manage(WeatherHttp::new());
    weather_http::spawn_refresh(app.handle().clone());
    media::start(app.handle());
    let handle = app.handle().clone();
    match EventListener::spawn(move |event| on_event(&handle, event)) {
        // Managed so that it lives as long as the app.
        Ok(listener) => {
            app.manage(listener);
        }
        Err(e) => log::line(&format!("event listener: {e}")),
    }
    windows::sync(app.handle(), &placed, surface, false);
    if let Some(page) = settings_at_start(placed.len()) {
        windows::open_settings(app.handle(), Some(page));
    }
}

/// Runs `f` on the core; on success saves the settings. Then, success or not,
/// syncs the windows (a refused drop puts its window back) and publishes.
///
/// # Errors
///
/// The [`Refusal`] returned by `f`; nothing changed then.
pub fn intent<T>(
    app: &AppHandle,
    f: impl FnOnce(&mut Core) -> Result<T, Refusal>,
) -> Result<T, Refusal> {
    let shared = app.state::<Shared>();
    let result = {
        let mut core = shared.lock();
        let result = f(&mut core);
        if result.is_ok() {
            shared.save(&core);
        }
        result
    };
    sync_and_publish_later(app);
    result
}

/// Posts to the main thread: read the core's current placement and snapshot,
/// then sync the windows and publish. Nothing is saved.
pub(crate) fn sync_and_publish_later(app: &AppHandle) {
    let handle = app.clone();
    let posted = app.run_on_main_thread(move || {
        let shared = handle.state::<Shared>();
        let (placed, snapshot) = {
            let core = shared.lock();
            (core.placed(), core.snapshot())
        };
        let surface = snapshot.settings.surface;
        windows::sync(&handle, &placed, surface, shared.desktop_in_front());
        publish(&handle, &snapshot);
    });
    if let Err(e) = posted {
        log::line(&format!("sync: {e}"));
    }
}

/// Reacts to a system event; runs on the listener thread.
fn on_event(app: &AppHandle, event: ShellEvent) {
    let shared = app.state::<Shared>();
    match event {
        ShellEvent::DisplaysChanged => {
            shared.lock().set_monitors(current_monitors());
            sync_and_publish_later(app);
        }
        ShellEvent::ForegroundChanged {
            window, own: true, ..
        } => front::own_later(app, window, berth_shell::secondary_button_down()),
        ShellEvent::ForegroundChanged {
            window, desktop, ..
        } => {
            front::foreign_later(app, window);
            menu::later(app, |app| menu::foreground_changed(app, false));
            shared.desktop_in_front.store(desktop, Ordering::SeqCst);
            berth_shell::set_layer(&app.state::<Tiles>().all(), desktop);
        }
        // Windows may end the process as soon as this returns.
        ShellEvent::SessionEnding => lifecycle::clean_exit(),
        ShellEvent::ExplorerRestarted => {
            shared.desktop_in_front.store(false, Ordering::SeqCst);
            sync_and_publish_later(app);
            berth_shell::set_layer(&app.state::<Tiles>().all(), false);
        }
    }
}

#[cfg(test)]
mod tests {
    use berth_core::layout::{MonitorId, MonitorInfo, Rect};

    use super::*;

    #[test]
    fn shell_monitor_becomes_core_monitor() {
        assert_eq!(
            monitor_info(&shell_monitor(1.5)),
            MonitorInfo {
                id: MonitorId("portrait".into()),
                work: Rect {
                    x: -2160,
                    y: 0,
                    w: 2160,
                    h: 3792
                },
                dpi_scale: 1.5,
                primary: false,
            }
        );
    }

    /// The portrait screen of the bench, at `scale`.
    fn shell_monitor(scale: f64) -> berth_shell::Monitor {
        berth_shell::Monitor {
            id: "portrait".into(),
            device: r"\\.\DISPLAY2".into(),
            bounds: (-2160, 0, 2160, 3840),
            work: (-2160, 0, 2160, 3792),
            dpi_scale: scale,
            primary: false,
        }
    }
}
