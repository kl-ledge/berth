//! Assembly of the application: settings, monitors and core; the system events are
//! applied in [`events`], the tiles' wait for the strips in [`catchup`]. The guard, start
//! with Windows and the marker are in [`crate::lifecycle`]; the native taskbar and the exit
//! order in [`crate::taskbar`]; the tray, the active application, the status and the
//! brightness in [`crate::tray`], [`crate::foreground`], [`crate::status`] and
//! [`crate::brightness`].
//!
//! Owns the one [`Core`] behind a mutex. Every intent goes through [`intent`]:
//! lock, call the core, save, unlock, then post [`sync_and_publish_later`]; the core's
//! own bookkeeping, never refused, through [`change`], which saves only what changed.
//!
//! Lock rule: no code ever waits on the main thread while holding the core
//! lock. The main thread may therefore take the lock; it is the one that reads
//! the placement and snapshot it applies, so the last state applied is always
//! the latest one, whatever order other threads posted in.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use berth_core::core::{Core, Refusal};
use berth_core::dock::StripCatchUp;
use berth_core::layout::{primary_of, MonitorId, MonitorInfo, Rect};
use berth_core::settings::{self, SettingsError};
use berth_core::snapshot::Snapshot;
use berth_shell::EventListener;
use tauri::{App, AppHandle, Manager};

use crate::bar;
use crate::brightness;
use crate::dock::{self, min_rect::MinRectState};
use crate::foreground::{self, ActiveState};
use crate::front::{self, FrontState};
use crate::gallery::GalleryState;
use crate::grip::GripState;
use crate::lifecycle;
use crate::log;
use crate::media;
use crate::menu::MenuState;
use crate::pill::PillState;
use crate::placement;
use crate::popup;
use crate::publish::publish;
use crate::search;
use crate::startup::{decide, settings_at_start, Start};
use crate::surface;
use crate::taskbar;
use crate::weather_http::{self, WeatherHttp};
use crate::windows::{self, TileMotion, Tiles};
use crate::{status, tray};

/// State shared by commands, the event listener and drags.
pub struct Shared {
    core: Mutex<Core>,
    desktop_in_front: AtomicBool,
    settings_path: PathBuf,
    /// At the start and after Explorer restarts, tile placement waits until the bar and
    /// dock strips are reserved.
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

    /// The decision that holds tile placement until the strips are reserved.
    pub(crate) fn strip_catch_up(&self) -> MutexGuard<'_, StripCatchUp> {
        self.strip_catch_up
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Writes the settings; a failure (such as a sharing violation on the
    /// rename) is logged, and the next intent writes them again.
    fn save(&self, core: &Core) {
        // Logged there.
        let _ = self.try_save(core);
    }

    /// As [`Shared::save`], for who must know whether the settings are on the disk.
    fn try_save(&self, core: &Core) -> Result<(), SettingsError> {
        let saved = settings::save(&self.settings_path, core.settings());
        saved.inspect_err(|e| log::line(&format!("settings: save failed: {e}")))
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
    let (start, line) = decide(
        settings::load(&settings_path),
        &settings_path,
        &primary,
        env!("CARGO_PKG_VERSION"),
    );
    if let Some(line) = line {
        log::line(&line);
    }
    let (settings, save_now) = match start {
        Start::Run { settings, save } => (*settings, save),
        Start::Exit { message } => {
            berth_shell::show_message("Berth", &message);
            lifecycle::exit(app.handle());
            return;
        }
    };
    // Before any other window: it opens their pages.
    let args: Vec<String> = std::env::args().collect();
    crate::share::start(
        app.handle(),
        crate::startup::windows(&args, std::time::SystemTime::now()),
    );
    let guarded = lifecycle::arm_guard();
    taskbar::start(guarded);
    let snapping_off = placement::arranging::take_over(guarded);
    lifecycle::align_autostart(settings.autostart);
    let monitor_ids: Vec<MonitorId> = monitors.iter().map(|m| m.id.clone()).collect();
    let shared = Shared {
        core: Mutex::new(Core::new(settings, monitors, env!("CARGO_PKG_VERSION"))),
        desktop_in_front: AtomicBool::new(false),
        settings_path,
        strip_catch_up: Mutex::new(StripCatchUp::default()),
    };
    let (surface, theme, motion, bars, docks) = {
        let core = shared.lock();
        if save_now {
            shared.save(&core);
        }
        (
            core.settings().surface(),
            core.settings().theme,
            core.settings().motion,
            core.bar_layout(),
            core.dock_layouts(),
        )
    };
    // Before any window is dressed: the frames start in the theme the setting forces,
    // and the first paint in the accent chosen.
    surface::follow_setting(theme);
    surface::follow_accent(&shared.snapshot().appearance.accent);
    app.manage(shared);
    app.manage(Tiles::default());
    app.manage(TileMotion::default());
    app.manage(MenuState::default());
    app.manage(GalleryState::default());
    app.manage(PillState::default());
    app.manage(GripState::default());
    app.manage(FrontState::default());
    app.manage(ActiveState::default());
    // Before the running-apps worker (it writes the table at once) and the shell hook
    // listener (it may ask at once). Empty until the first dock sync and window reading
    // fill it, and an empty table answers nothing, which keeps Windows' own choice.
    app.manage(MinRectState::default());
    if let Some(window) = berth_shell::foreground_window() {
        if !berth_shell::is_own_window(window) {
            front::foreign_later(app.handle(), window);
            foreground::start(app.handle(), window);
        }
    }
    app.manage(WeatherHttp::new());
    // Before the sources start: the Mercedes source and the sign-in share it.
    app.manage(crate::mercedes_http::MercedesHttp::new());
    weather_http::spawn_refresh(app.handle().clone());
    crate::update::start(app.handle());
    media::start(app.handle());
    tray::start(app.handle());
    dock::running::start(app.handle());
    status::start(app.handle());
    brightness::start(app.handle(), monitor_ids);
    search::start(app.handle());
    placement::start(app.handle(), snapping_off);
    bar::front_rect::start(app.handle());
    crate::sources::start(app.handle());
    // Before the tiles open, so that a placed external widget is normally known at their
    // first look; the wait is short whatever the disk does.
    crate::external::start(app.handle());
    let handle = app.handle().clone();
    let min_handle = app.handle().clone();
    // Without a source the shell hook never reads the query's pointer (see ANSWER_MIN_RECT).
    let min_rect: Option<berth_shell::MinRectSource> =
        dock::min_rect::ANSWER_MIN_RECT.then(|| -> berth_shell::MinRectSource {
            Box::new(move |query| dock::min_rect::answer(&min_handle, query))
        });
    match EventListener::spawn(move |event| events::on_event(&handle, event), min_rect) {
        // Managed so that it lives as long as the app.
        Ok(listener) => {
            app.manage(listener);
        }
        Err(e) => log::line(&format!("event listener: {e}")),
    }
    bar::sync_bars(app.handle(), &bars);
    dock::sync_docks(app.handle(), &docks, motion);
    // Posted, not run here: Tauri queues the script that gives the search page its event
    // handler until setup returns, while the page may already have asked for the glass
    // during the WebView2 creations above; an event sent now would find no handler.
    search::window::later(app.handle(), move |app| {
        search::window::follow(app, surface)
    });
    // The monitors read above predate the strips just reserved.
    catchup::strips_reserving(app.handle());
    settle_monitors(app.handle());
    let placed = app.state::<Shared>().lock().placed();
    windows::sync(app.handle(), &placed, false);
    if let Some(page) = settings_at_start(placed.len()) {
        windows::open_settings(app.handle(), Some(page.into()));
    }
    // After the bar, the dock and the tiles: the window opens above them.
    crate::whats_new::start(app.handle());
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

/// Runs `f` on the core and saves the settings when it returns `true` (they changed).
/// Then syncs the windows and publishes, as [`intent`] does. For the core's own
/// bookkeeping, which is never refused.
pub(crate) fn change(app: &AppHandle, f: impl FnOnce(&mut Core) -> bool) {
    let shared = app.state::<Shared>();
    {
        let mut core = shared.lock();
        if f(&mut core) {
            shared.save(&core);
        }
    }
    sync_and_publish_later(app);
}

/// As [`change`], for one that has to be on the disk before the caller goes on.
///
/// # Errors
///
/// Why the settings were not written. The change stands all the same: they are written again a
/// little later, or with the next change.
pub(crate) fn change_on_disk<T>(
    app: &AppHandle,
    f: impl FnOnce(&mut Core) -> T,
) -> Result<T, (T, SettingsError)> {
    let shared = app.state::<Shared>();
    let saved = {
        let mut core = shared.lock();
        let done = f(&mut core);
        match shared.try_save(&core) {
            Ok(()) => Ok(done),
            Err(e) => Err((done, e)),
        }
    };
    if saved.is_err() {
        write_again_later(app);
    }
    sync_and_publish_later(app);
    saved
}

/// Writes the settings again until Windows accepts, one thread at a time.
fn write_again_later(app: &AppHandle) {
    static AGAIN: save_again::Again = save_again::Again::new();
    if !AGAIN.ask() {
        return;
    }
    let handle = app.clone();
    let write = move || {
        let shared = handle.state::<Shared>();
        AGAIN.run(|| {
            let core = shared.lock();
            shared.try_save(&core).is_ok()
        });
    };
    let thread = std::thread::Builder::new().name("settings-again".into());
    if let Err(e) = thread.spawn(write) {
        AGAIN.give_up();
        log::line(&format!("settings: not written again: {e}"));
    }
}

/// Posts to the main thread: read the core's current placement, bar and dock layouts
/// and snapshot, then sync the bar, dock and tile windows and publish. Nothing is saved.
/// The widgets' programs follow the tiles, the settings and the agreements from here too.
pub(crate) fn sync_and_publish_later(app: &AppHandle) {
    crate::external::program::look(app);
    let handle = app.clone();
    let posted = app.run_on_main_thread(move || {
        let shared = handle.state::<Shared>();
        let (placed, bars, docks, snapshot) = {
            let core = shared.lock();
            (
                core.placed(),
                core.bar_layout(),
                core.dock_layouts(),
                core.snapshot(),
            )
        };
        let surface = snapshot.settings.surface;
        bar::front_rect::follow_mode(snapshot.settings.dock_hide);
        if surface::follow_setting(snapshot.settings.theme) {
            // The windows dressed so far keep their frame.
            surface::reframe(&handle);
            surface::redress_glass(&handle);
        }
        bar::sync_bars(&handle, &bars);
        dock::sync_docks(&handle, &docks, snapshot.settings.motion);
        search::window::follow(&handle, surface);
        popup::follow_all(&handle, surface);
        windows::sync(&handle, &placed, shared.desktop_in_front());
        crate::external::bar_host::follow(&handle);
        publish(&handle, &snapshot);
    });
    if let Err(e) = posted {
        log::line(&format!("sync: {e}"));
    }
}

/// Posts to the main thread: publish the core's current snapshot and nothing else. Unlike
/// [`sync_and_publish_later`], no bar, dock, search or tile window is synced; widget data
/// changes only what the views render, and the installed widgets which views the bar runs.
pub(crate) fn publish_snapshot_later(app: &AppHandle) {
    let handle = app.clone();
    let posted = app.run_on_main_thread(move || {
        // A widget found, changed or allowed may be the first of the bar.
        crate::external::bar_host::follow(&handle);
        let snapshot = handle.state::<Shared>().snapshot();
        publish(&handle, &snapshot);
    });
    if let Err(e) = posted {
        log::line(&format!("publish snapshot: {e}"));
    }
}

mod catchup;
mod events;
mod save_again;
pub(crate) use catchup::settle_monitors;
#[cfg(test)]
mod tests;
