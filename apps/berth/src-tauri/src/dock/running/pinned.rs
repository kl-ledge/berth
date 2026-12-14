//! The icons of the pinned apps, shown while they are closed: read at start and after a
//! pin, from each app's launch target; an app pinned while running keeps the icon it has.

use berth_core::dock::{AppKey, DockEntry};
use berth_shell::DOCK_ICON_PX;
use tauri::{AppHandle, Manager};

use super::{Running, RunningState};
use crate::app::{sync_and_publish_later, Shared};

impl Running {
    /// Takes the pinned apps (key and target): forgets the icons of those no longer
    /// pinned, gives a pinned app the icon it has while running, and returns those whose
    /// icon must be read.
    pub(super) fn pinned_missing(&mut self, pinned: &[(AppKey, String)]) -> Vec<(AppKey, String)> {
        self.pinned
            .retain(|key, _| pinned.iter().any(|(k, _)| k == key));
        let mut missing = Vec::new();
        for (key, target) in pinned {
            if self.pinned.contains_key(key) {
                continue;
            }
            match self.known.get(key).and_then(|k| k.icon_id.clone()) {
                Some(id) => {
                    self.pinned.insert(key.clone(), id);
                }
                None => missing.push((key.clone(), target.clone())),
            }
        }
        self.prune_images();
        missing
    }

    /// Records the icon read for the pinned app `key`.
    fn learn_pinned(&mut self, key: AppKey, png: &[u8]) {
        let id = self.store(png);
        self.pinned.insert(key, id);
    }
}

/// Gives the core the icon of every pinned app, reading those not known yet. Worker only
/// (see [`super::refresh_pinned`]), so that two readings never interleave.
pub(super) fn read_pinned(app: &AppHandle) {
    let state = app.state::<RunningState>();
    let pinned: Vec<(AppKey, String)> = app
        .state::<Shared>()
        .lock()
        .settings()
        .dock
        .iter()
        .filter_map(|e| match e {
            DockEntry::App { key, target, .. } => Some((key.clone(), target.clone())),
            DockEntry::Separator | DockEntry::Files => None,
        })
        .collect();
    let missing = state.running().pinned_missing(&pinned);
    let read: Vec<(AppKey, Vec<u8>)> = missing
        .into_iter()
        .filter_map(|(key, target)| {
            berth_shell::target_icon_png(&target, DOCK_ICON_PX).map(|png| (key, png))
        })
        .collect();
    let icons: Vec<(AppKey, String)> = {
        let mut running = state.running();
        for (key, png) in read {
            running.learn_pinned(key, &png);
        }
        running
            .pinned
            .iter()
            .map(|(k, id)| (k.clone(), id.clone()))
            .collect()
    };
    {
        let shared = app.state::<Shared>();
        let mut core = shared.lock();
        for (key, id) in icons {
            core.set_pinned_icon(key, Some(id));
        }
    }
    sync_and_publish_later(app);
}
