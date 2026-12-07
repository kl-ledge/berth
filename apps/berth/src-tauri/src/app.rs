//! Assembly of the application: settings, monitors, core and system events. The
//! guard, start with Windows and the marker are in [`crate::lifecycle`]; the native
//! taskbar and the exit order in [`crate::taskbar`]; the tray, the active application,
//! the status and the brightness in [`crate::tray`], [`crate::foreground`],
//! [`crate::status`] and [`crate::brightness`].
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

use berth_core::bar::{Observation, WindowId};
use berth_core::core::{Core, Refusal};
use berth_core::dock::StripCatchUp;
use berth_core::layout::{primary_of, MonitorId, MonitorInfo, Rect};
use berth_core::settings;
use berth_core::snapshot::Snapshot;
use berth_shell::{EventListener, ShellEvent, WindowHandle};
use tauri::{App, AppHandle, Manager};

use crate::bar;
use crate::bar::hold::{self, Seen};
use crate::brightness;
use crate::dock;
use crate::foreground::{self, ActiveState};
use crate::front::{self, FrontState};
use crate::lifecycle;
use crate::log;
use crate::media;
use crate::menu::{self, MenuState};
use crate::publish::publish;
use crate::startup::{decide, settings_at_start, Start};
use crate::taskbar;
use crate::weather_http::{self, WeatherHttp};
use crate::windows::{self, Tiles};
use crate::{status, tray};

/// State shared by commands, the event listener and drags.
pub struct Shared {
    core: Mutex<Core>,
    desktop_in_front: AtomicBool,
    settings_path: PathBuf,
    /// After Explorer restarts, tile placement waits until the dock strip is back.
    strip_catch_up: Mutex<StripCatchUp>,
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

    /// The decision that holds tile placement until the dock strip is reserved again.
    pub(crate) fn strip_catch_up(&self) -> MutexGuard<'_, StripCatchUp> {
        self.strip_catch_up
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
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
        bounds: Rect {
            x: m.bounds.0,
            y: m.bounds.1,
            w: m.bounds.2,
            h: m.bounds.3,
        },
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
        lifecycle::exit(app.handle());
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
            lifecycle::exit(app.handle());
            return;
        }
    };
    let guarded = lifecycle::arm_guard();
    taskbar::start(guarded);
    lifecycle::align_autostart(settings.autostart);
    let monitor_ids: Vec<MonitorId> = monitors.iter().map(|m| m.id.clone()).collect();
    let shared = Shared {
        core: Mutex::new(Core::new(settings, monitors, env!("CARGO_PKG_VERSION"))),
        desktop_in_front: AtomicBool::new(false),
        settings_path,
        strip_catch_up: Mutex::new(StripCatchUp::default()),
    };
    let (placed, surface, bars, dock_placement) = {
        let core = shared.lock();
        if save_now {
            shared.save(&core);
        }
        (
            core.placed(),
            core.settings().surface,
            core.bar_layout(),
            core.dock_layout(),
        )
    };
    app.manage(shared);
    app.manage(Tiles::default());
    app.manage(MenuState::default());
    app.manage(FrontState::default());
    app.manage(ActiveState::default());
    if let Some(window) = berth_shell::foreground_window() {
        if !berth_shell::is_own_window(window) {
            front::foreign_later(app.handle(), window);
            foreground::start(app.handle(), window);
        }
    }
    app.manage(WeatherHttp::new());
    weather_http::spawn_refresh(app.handle().clone());
    media::start(app.handle());
    tray::start(app.handle());
    dock::running::start(app.handle());
    status::start(app.handle());
    brightness::start(app.handle(), monitor_ids);
    let handle = app.handle().clone();
    match EventListener::spawn(move |event| on_event(&handle, event)) {
        // Managed so that it lives as long as the app.
        Ok(listener) => {
            app.manage(listener);
        }
        Err(e) => log::line(&format!("event listener: {e}")),
    }
    bar::sync_bars(app.handle(), &bars, surface);
    dock::sync_dock(app.handle(), &dock_placement, surface);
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

/// Posts to the main thread: read the core's current placement, bar and dock layouts
/// and snapshot, then sync the bar, dock and tile windows and publish. Nothing is saved.
pub(crate) fn sync_and_publish_later(app: &AppHandle) {
    let handle = app.clone();
    let posted = app.run_on_main_thread(move || {
        let shared = handle.state::<Shared>();
        let (placed, bars, dock_placement, snapshot) = {
            let core = shared.lock();
            (
                core.placed(),
                core.bar_layout(),
                core.dock_layout(),
                core.snapshot(),
            )
        };
        let surface = snapshot.settings.surface;
        bar::sync_bars(&handle, &bars, surface);
        dock::sync_dock(&handle, &dock_placement, surface);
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
            // Places the tiles only once the dock strip is out of the work area.
            catchup::settle_monitors(app);
            let ids: Vec<MonitorId> = current_monitors().iter().map(|m| m.id.clone()).collect();
            // A screen that came back, or changed mode, may answer DDC/CI differently.
            brightness::read(app, ids);
        }
        ShellEvent::ForegroundChanged {
            window, own: true, ..
        } => {
            hold::seen(
                app,
                Seen::Foreground {
                    own: true,
                    pid: None,
                },
            );
            front::own_later(app, window, berth_shell::secondary_button_down());
        }
        ShellEvent::ForegroundChanged {
            window,
            desktop,
            fullscreen_on,
            ..
        } => {
            let pid = berth_shell::window_process(window);
            hold::seen(app, Seen::Foreground { own: false, pid });
            observe(app, window, fullscreen_on);
            front::foreign_later(app, window);
            menu::later(app, |app| menu::foreground_changed(app, false));
            shared.desktop_in_front.store(desktop, Ordering::SeqCst);
            berth_shell::set_layer(&app.state::<Tiles>().all(), desktop);
            dock::running::refresh(app);
            // Last: it reads the application's executable.
            foreground::foreign(app, window, desktop);
        }
        ShellEvent::MenuEnded => hold::seen(app, Seen::MenuEnded),
        // Windows may end the process as soon as this returns.
        ShellEvent::SessionEnding => taskbar::session_ending(),
        ShellEvent::WindowObserved { window, covers } => observe(app, window, covers),
        ShellEvent::WindowsChanged => dock::running::refresh(app),
        ShellEvent::ExplorerRestarted => {
            // Before the bars are registered again: a display event in between must
            // not place the tiles from the work area that still covers the dock.
            catchup::explorer_restarted(app);
            taskbar::explorer_restarted(app);
            shared.desktop_in_front.store(false, Ordering::SeqCst);
            berth_shell::set_layer(&app.state::<Tiles>().all(), false);
        }
    }
}

/// Tells the core what `window` covers; syncs and publishes only when that shows or
/// hides a bar or the dock, since a foreground change is observed too and most change
/// nothing.
fn observe(app: &AppHandle, window: WindowHandle, covers: Option<String>) {
    let shared = app.state::<Shared>();
    let changed = {
        let mut core = shared.lock();
        let before = (core.bar_layout(), core.dock_layout());
        core.observe_window(Observation {
            window: WindowId(window.0),
            covers: covers.map(MonitorId),
        });
        (core.bar_layout(), core.dock_layout()) != before
    };
    if changed {
        sync_and_publish_later(app);
    }
}

mod catchup;
pub(crate) use catchup::settle_monitors;

#[cfg(test)]
mod tests;
