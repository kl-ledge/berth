//! Widgets people install themselves: finding their folders ([`scan`]) and serving their
//! files to the sandboxed frame that runs their view ([`serve`]), checking the gestures that
//! view announces ([`gesture`]) and ending it when it is stuck ([`stop`]), installing and
//! removing them ([`install`]), and running the program of one the person allowed
//! ([`program`]). See ADR 0022.
//!
//! The disk is never read under the core lock nor on the main thread, and nothing is
//! published without a change. A folder may be on a drive that does not answer: [`watch`]
//! bounds the wait at the start, [`limit`] what one widget can hold.

use std::sync::{mpsc, Mutex, PoisonError};
use std::time::Duration;

use tauri::http::Request;
use tauri::{AppHandle, Manager, UriSchemeResponder};

use crate::app::{self, publish_snapshot_later, Shared};

mod archive;
mod folders;
pub mod gesture;
pub mod install;
mod limit;
pub mod program;
pub mod scan;
pub mod secrets;
pub mod serve;
pub mod stop;
mod vault;
mod watch;

/// Time between two looks at the widgets folder.
const PERIOD: Duration = Duration::from_secs(2);

/// Longest time the start of Berth waits for the first look.
const FIRST_LOOK: Duration = Duration::from_millis(300);

/// What the last scan saw. Locked for the whole of a scan, so that an older one never
/// replaces a newer one's result.
static LAST: Mutex<watch::Last> = Mutex::new(watch::Last::new());

/// Finds the installed widgets, then watches their folders, on a thread that lives as long as
/// Berth. The first look normally ends before the first tile asks for its widget; when the
/// disk is slow, the start goes on without it and [`rescan`] publishes it later.
///
/// `same_settings` says that the settings are those of the last run, and not new ones: the
/// secrets of the widgets that have no agreement there are deleted.
pub fn start(app: &AppHandle, same_settings: bool) {
    app.manage(limit::Limits::default());
    app.manage(gesture::RightPress::default());
    program::start(app);
    let (first, app) = (app.clone(), app.clone());
    let (tell, leftovers) = mpsc::channel();
    let first_look = move || {
        // Before the scan: a widget whose replacement was interrupted is put back.
        let _ = tell.send(folders::recover(&berth_shell::widgets_dir()));
        install::allow();
        rescan(&first);
    };
    let look_again = move || {
        // Listed before anyone may install, so nothing of this run is among them.
        for folder in leftovers.iter().flatten() {
            folders::delete_or_log(&folder);
        }
        if same_settings {
            secrets::sweep(&app);
        }
        watch_folders(&app);
    };
    match watch::spawn(FIRST_LOOK, first_look, look_again) {
        Ok(true) => {}
        Ok(false) => crate::log::line("external widgets: slow disk, started without them"),
        Err(e) => crate::log::line(&format!("external widgets: {e}")),
    }
}

/// Scans the widgets folder again each time its files change, for ever.
fn watch_folders(app: &AppHandle) {
    loop {
        std::thread::sleep(PERIOD);
        let seen = scan::revisions(&berth_shell::widgets_dir());
        let stale = LAST
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .is_stale(&seen);
        if stale {
            rescan(app);
        }
    }
}

/// Reads the widgets folder again and publishes the installed widgets if they changed.
///
/// Blocks on the disk, for as long as it takes to answer, and on a scan already running:
/// never call it on the main thread, nor with the core lock held.
pub fn rescan(app: &AppHandle) {
    let mut last = LAST.lock().unwrap_or_else(PoisonError::into_inner);
    let root = berth_shell::widgets_dir();
    let scan = scan::scan(&root);
    for line in last.follow(&scan) {
        crate::log::line(&line);
    }
    secrets::load(app, &scan.found);
    let changed = app.state::<Shared>().lock().set_external(scan.found);
    if changed {
        publish_snapshot_later(app);
        program::look(app);
    }
    let dropped = app.state::<Shared>().lock().drop_former_texts();
    if dropped {
        app::change(app, |_| true);
    }
    // Another widget that takes the name of one that left gets neither its agreement nor its secrets.
    let mut gone = app.state::<Shared>().lock().external_agreements();
    gone.retain(|kind| folders::is_gone(&root, kind));
    install::forbid(app, &gone);
}

/// Answers a frame's request off the main thread, where WebView2 asks: a file may be large.
/// One over its widget's [`limit`] waits, then is refused when too many already do.
pub fn answer(app: &AppHandle, request: &Request<Vec<u8>>, responder: UriSchemeResponder) {
    let host = request.uri().host().unwrap_or_default().to_owned();
    let path = request.uri().path().to_owned();
    // Without a widget to count it for, a request is refused before any file is read.
    let id = serve::widget_of(&host);
    let id = id.as_ref().map_or("", |id| id.as_str());
    let Some(accepted) = app.state::<limit::Limits>().accept(id) else {
        responder.respond(serve::refused(&host));
        return;
    };
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let reading = accepted.turn().await;
        let asked = host.clone();
        let read = tauri::async_runtime::spawn_blocking(move || {
            serve::respond(&berth_shell::widgets_dir(), &asked, &path)
        });
        // A request left without an answer would stay open for ever.
        let response = read.await.unwrap_or_else(|_| serve::refused(&host));
        // Handed over on the main thread, where the bytes are copied to WebView2: only then
        // are they freed, and the next read may start.
        let handed = app.run_on_main_thread(move || {
            responder.respond(response);
            drop(reading);
        });
        if let Err(e) = handed {
            crate::log::line(&format!("external widgets: {e}"));
        }
    });
}
