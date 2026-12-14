//! Search, app side: the [`Search`] of `berth-core` fed with the installed applications
//! and the indexed files, and the opening of a result. The `search` window itself is in
//! [`window`], the application listing and its icons in `apps`, the Alt+Space hotkey in
//! `hotkey` and `usage.json` in `usage_file`.
//!
//! It ranks nothing and decides nothing about a result: `berth-core` does. It holds the
//! application icons, served by id as the tray serves its own.
//!
//! Lock rule: [`SearchState`] has its own mutex, taken briefly and never held while
//! listing applications, querying the index, launching, waiting on the main thread or
//! taking the core lock. The hotkey has a mutex of its own, so that two changes of the
//! setting register and release in turn, and so do the saves of `usage.json`, so that
//! two openings write the file in turn.

mod apps;
mod hotkey;
mod usage_file;
pub mod window;

use std::collections::HashMap;
use std::io;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use berth_core::files::FileAction;
use berth_core::layout::Rect;
use berth_core::search::{file_words, FileEntry, Results, Search, Target, MAX_FILES};
use berth_shell::{Hotkey, Launch, WindowHandle};
use serde::Serialize;
use tauri::{AppHandle, Manager};

use crate::{files, log};
pub use apps::icon;
use apps::rescan_if_stale;
pub use hotkey::set_hotkey;
use usage_file::UsageFile;
pub use window::card_height;
use window::MIN_CARD_HEIGHT;

/// How long the index may take: past it the files are left out.
const FILE_TIMEOUT: Duration = Duration::from_secs(2);

/// Why `search_open` did nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SearchRefusal {
    /// The key is not among the results offered (or no longer is).
    UnknownResult,
    /// Windows could not open the target or fill the clipboard; the run log says why.
    Failed,
}

/// The search and the window's placement, behind their mutex.
struct Inner {
    search: Search,
    /// PNG of each application icon, by id.
    icons: HashMap<String, Vec<u8>>,
    /// Start of the last application listing.
    scanned: Option<Instant>,
    /// Newest query whose files were kept, so that a slower, older answer does not
    /// replace the files that can be opened. Reset at each opening: the view's query ids
    /// only need to grow within one opening.
    newest_files: u64,
    /// Foreign window in front when the panel opened, given the foreground back on close.
    previous: Option<WindowHandle>,
    /// Work area and scale of the monitor the panel opened on.
    screen: Option<(Rect, f64)>,
    /// Last card height the view reported, in logical px.
    height: f64,
    /// Whether the window wears Windows' acrylic, as DWM last accepted.
    glass: bool,
}

/// State of the search, managed by the app.
pub struct SearchState {
    inner: Mutex<Inner>,
    hotkey: Mutex<Option<Hotkey>>,
    usage: UsageFile,
}

impl SearchState {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Sets the search up at start: reads `usage.json`, creates the hidden `search` window,
/// lists the applications on a thread and registers the hotkey as the setting says.
/// Main thread, once the core is managed.
pub fn start(app: &AppHandle) {
    let usage = UsageFile::new(berth_shell::settings_dir().join("usage.json"));
    app.manage(SearchState {
        inner: Mutex::new(Inner {
            search: Search::new(usage.load()),
            icons: HashMap::new(),
            scanned: None,
            newest_files: 0,
            previous: None,
            screen: None,
            height: MIN_CARD_HEIGHT,
            glass: false,
        }),
        hotkey: Mutex::new(None),
        usage,
    });
    if let Err(e) = window::create(app) {
        log::line(&format!("search window: {e}"));
    }
    rescan_if_stale(app);
    hotkey::align(app);
}

/// Answers `text` without files.
pub fn query(app: &AppHandle, query_id: u64, text: &str) -> Results {
    app.state::<SearchState>()
        .lock()
        .search
        .query(query_id, text)
}

/// Answers `text` with the files the index finds, off the lock; without them when the
/// text is too short, the index fails or it is too slow (logged).
pub async fn with_files(app: AppHandle, query_id: u64, text: String) -> Results {
    let Some(words) = file_words(&text) else {
        return query(&app, query_id, &text);
    };
    let found = tauri::async_runtime::spawn_blocking(move || {
        berth_shell::find_files(&words, MAX_FILES, FILE_TIMEOUT)
    })
    .await
    .map_err(io::Error::other)
    .and_then(|found| found);
    let files = match found {
        Ok(found) => found
            .into_iter()
            .map(|f| FileEntry {
                path: f.path,
                name: f.name,
                folder: f.folder,
            })
            .collect(),
        Err(e) => {
            log::line(&format!("search: files: {e}"));
            return query(&app, query_id, &text);
        }
    };
    let state = app.state::<SearchState>();
    let mut inner = state.lock();
    if query_id < inner.newest_files {
        return inner.search.query(query_id, &text);
    }
    inner.newest_files = query_id;
    inner.search.with_files(query_id, &text, files)
}

/// Opens the result `key` (its folder when `reveal`) on a blocking thread, as
/// [`open_now`] says.
///
/// # Errors
///
/// [`SearchRefusal::UnknownResult`] for a key that was not offered;
/// [`SearchRefusal::Failed`] when Windows could not open it or the thread failed
/// (logged).
pub async fn open(app: AppHandle, key: String, reveal: bool) -> Result<(), SearchRefusal> {
    tauri::async_runtime::spawn_blocking(move || open_now(&app, &key, reveal))
        .await
        .unwrap_or_else(|e| {
            log::line(&format!("search: open: {e}"));
            Err(SearchRefusal::Failed)
        })
}

/// Brings the application `id` forward when it already runs, restoring its window, so that
/// no second instance starts; launches it otherwise, and when its window cannot be told
/// apart from another application's (`running_window_for` then finds none).
fn open_app(id: String) -> io::Result<()> {
    match berth_shell::running_window_for(&id) {
        Some(window) => {
            if !berth_shell::activate(window) {
                log::line(&format!(
                    "search: {id} restored but not given the foreground"
                ));
            }
            Ok(())
        }
        None => berth_shell::launch(&Launch::App(id)),
    }
}

/// Opens the result `key` (its folder when `reveal`; a running application is brought
/// forward instead, see [`open_app`]), counts the opening, saves the counters and hides
/// the panel, which leaves the foreground to what was opened. A
/// calculation copied to the clipboard opens nothing, so the panel then closes as on
/// Escape, giving the foreground back to the window the result is to be pasted into.
/// Blocks up to the launch's own timeout.
fn open_now(app: &AppHandle, key: &str, reveal: bool) -> Result<(), SearchRefusal> {
    let state = app.state::<SearchState>();
    let target = state.lock().search.target(key, reveal);
    let target = target.ok_or(SearchRefusal::UnknownResult)?;
    let then: fn(&AppHandle) = if matches!(target, Target::Copy(_)) {
        window::close
    } else {
        window::hide
    };
    let done = match target {
        Target::App(id) => open_app(id),
        Target::Uri(uri) => berth_shell::launch(&Launch::Uri(uri)),
        Target::File(path) => berth_shell::launch(&Launch::File(path)),
        Target::Reveal(path) => files::open(app, FileAction::Reveal(&path)),
        Target::Copy(text) => berth_shell::set_clipboard_text(&text),
    };
    if let Err(e) = done {
        log::line(&format!("search: open failed: {e}"));
        return Err(SearchRefusal::Failed);
    }
    // Counted and serialized under one lock, so that the JSON is this count's.
    let saved = state.usage.save(|| {
        let mut inner = state.lock();
        inner
            .search
            .opened(key)
            .then(|| inner.search.usage().to_json())
    });
    if let Err(e) = saved {
        log::line(&format!("search: usage.json: {e}"));
    }
    window::later(app, then);
    Ok(())
}
