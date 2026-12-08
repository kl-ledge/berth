//! Berth's own updates, through `tauri-plugin-updater` (ADR 0014).
//!
//! A release build asks the release feed two minutes after start, then every six hours
//! ([`next_check_delay`]). A newer version is downloaded and verified in the background
//! and kept in memory; the core then shows it as ready, and the Berth menu offers
//! « Mise à jour prête ». Choosing it runs [`install_later`]: on the main thread, the exit
//! is announced and the bars, the tray host and the native taskbar are settled as
//! « Quitter Berth » does ([`taskbar::stop`]), then the NSIS installer starts in passive
//! mode and Berth exits; the installer starts the new version.
//!
//! The plugin exits with `std::process::exit`, so `RunEvent::Exit` never runs: the
//! clean stop is its `on_before_exit` hook. If the installer then cannot be started,
//! Berth has already given the taskbar back, so it restarts itself.
//!
//! A debug build never checks: it would replace itself with the release.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};

use berth_core::update::{next_check_delay, UpdateView, FIRST_CHECK_DELAY, REQUEST_TIMEOUT};
use tauri::{AppHandle, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::app::{publish_snapshot_later, Shared};
use crate::{lifecycle, log, taskbar};

/// The downloaded update waiting for the user, if any, and whether the stop before the
/// installer already ran.
#[derive(Default)]
pub struct Pending {
    ready: Mutex<Option<Ready>>,
    stopped: AtomicBool,
}

/// An update and its verified installer.
struct Ready {
    update: Update,
    bytes: Vec<u8>,
}

/// Manages the pending update and, in a release build, starts the check loop.
pub fn start(app: &AppHandle) {
    app.manage(Pending::default());
    if cfg!(debug_assertions) {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(FIRST_CHECK_DELAY).await;
        let mut failures = 0;
        loop {
            let wants = app.state::<Shared>().lock().update().wants_check();
            if wants {
                failures = if check_once(&app).await {
                    0
                } else {
                    failures + 1
                };
            }
            tokio::time::sleep(next_check_delay(failures)).await;
        }
    });
}

/// Asks the feed once and downloads a newer version. Returns whether it all went well.
async fn check_once(app: &AppHandle) -> bool {
    set(app, UpdateView::Checking);
    let built = app
        .updater_builder()
        .timeout(REQUEST_TIMEOUT)
        .on_before_exit(stop_hook(app))
        .build();
    let found = match built {
        Ok(updater) => updater.check().await,
        Err(e) => Err(e),
    };
    let update = match found {
        Ok(Some(update)) => update,
        Ok(None) => {
            set(app, UpdateView::Idle);
            return true;
        }
        Err(e) => return failed(app, &format!("check: {e}")),
    };
    let version = update.version.clone();
    log::line(&format!("update: downloading {version}"));
    set(
        app,
        UpdateView::Downloading {
            version: version.clone(),
        },
    );
    match update.download(|_, _| {}, || {}).await {
        Ok(bytes) => {
            *app.state::<Pending>()
                .ready
                .lock()
                .unwrap_or_else(PoisonError::into_inner) = Some(Ready { update, bytes });
            log::line(&format!("update: {version} ready"));
            set(app, UpdateView::Ready { version });
            true
        }
        Err(e) => failed(app, &format!("download of {version}: {e}")),
    }
}

fn failed(app: &AppHandle, what: &str) -> bool {
    log::line(&format!("update: {what}"));
    set(app, UpdateView::Failed);
    false
}

fn set(app: &AppHandle, update: UpdateView) {
    app.state::<Shared>().lock().set_update(update);
    publish_snapshot_later(app);
}

/// Installs the pending update from the main thread; does nothing without one.
pub fn install_later(app: &AppHandle) {
    let taken = app
        .state::<Pending>()
        .ready
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take();
    let Some(ready) = taken else {
        return;
    };
    let handle = app.clone();
    if let Err(e) = app.run_on_main_thread(move || install(&handle, &ready)) {
        // The update is gone with the closure: check again rather than show « prête ».
        log::line(&format!("update: install not posted: {e}"));
        set(app, UpdateView::Failed);
    }
}

/// The plugin's `on_before_exit`: what « Quitter Berth » does at `RunEvent::Exit`, which
/// the plugin's `std::process::exit` skips. Runs on the thread that installs, the main one.
fn stop_hook(app: &AppHandle) -> impl Fn() + Send + Sync + 'static {
    let app = app.clone();
    move || {
        lifecycle::announce_exit(&app.config().identifier);
        taskbar::stop(&app);
        app.state::<Pending>().stopped.store(true, Ordering::SeqCst);
    }
}

/// Main thread. On success the plugin exits the process and never returns.
fn install(app: &AppHandle, ready: &Ready) {
    log::line(&format!("update: installing {}", ready.update.version));
    if let Err(e) = ready.update.install(&ready.bytes) {
        log::line(&format!("update: install: {e}"));
        if app.state::<Pending>().stopped.load(Ordering::SeqCst) {
            // The bars are gone and the native taskbar is back: start again.
            app.restart();
        }
        set(app, UpdateView::Failed);
    }
}
