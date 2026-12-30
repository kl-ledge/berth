//! Widgets people install themselves: finding their folders ([`scan`]) and serving their
//! files to the sandboxed frame that runs their view ([`serve`]). See ADR 0022.
//!
//! The disk is never read under the core lock, and nothing is published without a change.

use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use tauri::http::Request;
use tauri::{AppHandle, Manager, UriSchemeResponder};

use crate::app::{publish_snapshot_later, Shared};

pub mod scan;
pub mod serve;

/// Time between two looks at the widgets folder.
const PERIOD: Duration = Duration::from_secs(2);

/// One scan at a time, so that an older one never replaces a newer one's result.
static SCANNING: Mutex<()> = Mutex::new(());

/// Finds the installed widgets, before the first tile asks for them, then watches their
/// folders on a thread that lives as long as Berth.
pub fn start(app: &AppHandle) {
    let root = berth_shell::widgets_dir();
    let mut known = scan::revisions(&root);
    rescan(app);
    let app = app.clone();
    let spawned = std::thread::Builder::new()
        .name("berth-external".into())
        .spawn(move || loop {
            std::thread::sleep(PERIOD);
            let seen = scan::revisions(&root);
            if seen != known {
                known = seen;
                rescan(&app);
            }
        });
    if let Err(e) = spawned {
        crate::log::line(&format!("external widgets: {e}"));
    }
}

/// Reads the widgets folder again and publishes the installed widgets if they changed.
pub fn rescan(app: &AppHandle) {
    let _alone = SCANNING.lock().unwrap_or_else(PoisonError::into_inner);
    let found = scan::scan(&berth_shell::widgets_dir());
    let changed = app.state::<Shared>().lock().set_external(found);
    if changed {
        publish_snapshot_later(app);
    }
}

/// Answers a frame's request off the main thread, where WebView2 asks: a file may be large.
pub fn answer(request: &Request<Vec<u8>>, responder: UriSchemeResponder) {
    let host = request.uri().host().unwrap_or_default().to_owned();
    let path = request.uri().path().to_owned();
    tauri::async_runtime::spawn_blocking(move || {
        responder.respond(serve::respond(&berth_shell::widgets_dir(), &host, &path));
    });
}
