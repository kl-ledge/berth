//! The installed applications of the search: listed on a thread, again at an opening when
//! the last listing is older than a minute, and their icons, served by id.
//!
//! It ranks nothing: the list goes to [`berth_core::search::Search::set_apps`].

use std::collections::{HashMap, HashSet};
use std::thread;
use std::time::{Duration, Instant};

use berth_core::search::AppEntry;
use berth_shell::InstalledApp;
use tauri::{AppHandle, Manager};

use super::SearchState;
use crate::log;
use crate::png::{png_data_url, png_id};

/// The applications are listed again at an opening when the last listing is older.
const RESCAN_AFTER: Duration = Duration::from_secs(60);

/// The application icon `id` as a `data:` URL; `None` once no application uses it.
pub fn icon(app: &AppHandle, id: &str) -> Option<String> {
    let png = app.state::<SearchState>().lock().icons.get(id).cloned()?;
    Some(png_data_url(&png))
}

/// Lists the applications again on a thread when the last listing is older than a minute.
pub(super) fn rescan_if_stale(app: &AppHandle) {
    let now = Instant::now();
    let state = app.state::<SearchState>();
    let with_icon: HashSet<String> = {
        let mut inner = state.lock();
        if !needs_rescan(inner.scanned, now) {
            return;
        }
        inner.scanned = Some(now);
        let apps = inner.search.apps().iter();
        apps.filter(|a| a.icon_id.is_some())
            .map(|a| a.id.clone())
            .collect()
    };
    let handle = app.clone();
    let spawned = thread::Builder::new()
        .name("berth-search-apps".into())
        .spawn(move || match berth_shell::installed_apps(with_icon) {
            Ok(apps) => store_apps(&handle, apps),
            Err(e) => log::line(&format!("search: applications: {e}")),
        });
    if let Err(e) = spawned {
        log::line(&format!("search: applications: {e}"));
    }
}

/// Whether the applications must be listed again at `now`, the last listing having
/// started at `last`.
fn needs_rescan(last: Option<Instant>, now: Instant) -> bool {
    last.is_none_or(|last| now.saturating_duration_since(last) > RESCAN_AFTER)
}

/// Replaces the applications and their icons; an application listed without an icon keeps
/// the one it had, which the listing skipped.
fn store_apps(app: &AppHandle, installed: Vec<InstalledApp>) {
    // Hashed off the lock.
    let listed: Vec<_> = installed
        .into_iter()
        .map(|a| (a.id, a.name, a.png.map(|png| (png_id(&png), png))))
        .collect();
    let state = app.state::<SearchState>();
    let mut inner = state.lock();
    let mut kept: HashMap<String, Option<String>> = (inner.search.apps().iter())
        .map(|a| (a.id.clone(), a.icon_id.clone()))
        .collect();
    let mut old = std::mem::take(&mut inner.icons);
    let mut icons = HashMap::new();
    let entries = listed
        .into_iter()
        .map(|(id, name, icon)| {
            let icon_id = match icon {
                Some((icon_id, png)) => {
                    icons.insert(icon_id.clone(), png);
                    Some(icon_id)
                }
                // Several applications may share one icon: the first moves it over.
                None => kept.remove(&id).flatten().filter(|icon_id| {
                    icons.contains_key(icon_id)
                        || old
                            .remove(icon_id)
                            .map(|png| icons.insert(icon_id.clone(), png))
                            .is_some()
                }),
            };
            AppEntry { id, name, icon_id }
        })
        .collect();
    inner.search.set_apps(entries);
    inner.icons = icons;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apps_are_rescanned_after_sixty_seconds() {
        assert!(needs_rescan(None, Instant::now()));
        let t = Instant::now();
        assert!(!needs_rescan(Some(t), t + Duration::from_secs(59)));
        assert!(needs_rescan(Some(t), t + Duration::from_secs(61)));
    }
}
