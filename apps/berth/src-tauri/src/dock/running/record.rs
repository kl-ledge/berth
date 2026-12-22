//! What the dock knows beside the core: the names and icons already read, the windows it
//! has seen and the ids it handed out for them, and what the core was last given.
//!
//! Bookkeeping only: it reads no window and takes no lock. The caller ([`super::read_running`],
//! [`super::pinned`], [`super::actions`]) reads Windows first, then records it here under the
//! [`super::RunningState`] lock.

use std::collections::HashMap;

use berth_core::dock::{AppKey, Attention, DockScope, RunningApp, RunningWindow};
use berth_core::layout::MonitorId;
use berth_shell::WindowHandle;

use super::actions::active_key;
use super::screens::Screens;
use super::{is_prompt_key, Group};
use crate::png::{png_data_url, png_id};

/// What was read of a running application.
#[derive(Debug, Clone)]
pub(super) struct Known {
    pub(super) name: String,
    pub(super) icon_id: Option<String>,
}

/// What a reading gives the core.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Given {
    pub(super) apps: Vec<RunningApp>,
    /// The application in front.
    pub(super) active_key: Option<AppKey>,
    /// The monitor of the window in front.
    pub(super) active_monitor: Option<MonitorId>,
}

/// What the dock knows beside the core: names, icons and the window list it handed out.
#[derive(Debug, Default)]
pub(super) struct Running {
    /// The running applications already read.
    pub(super) known: HashMap<AppKey, Known>,
    /// The icon id of each pinned application.
    pub(super) pinned: HashMap<AppKey, String>,
    /// Image id to `data:` URL, for every id `known` or `pinned` uses.
    pub(super) images: HashMap<String, String>,
    /// The foreign window last seen in front.
    pub(super) front: Option<WindowHandle>,
    /// What the core was last given.
    pub(super) given: Option<Given>,
    /// The last window list: ids and their windows.
    pub(super) listed: Vec<(u32, WindowHandle)>,
    /// The last window list of the preview panel, apart from `listed` so that neither
    /// makes the other's ids stale.
    pub(super) previewed: Vec<(u32, WindowHandle)>,
    /// Every window seen in the taskbar that still exists, in the order they were first seen.
    pub(super) seen: Vec<WindowHandle>,
    /// The id the next listed window gets; ids are never reused.
    pub(super) next_id: u32,
    /// The windows that asked for attention and have not come to the front since.
    pub(super) attention: Attention,
    /// The screen each window in the dock was last read on.
    pub(super) screens: Screens,
}

impl Running {
    /// The groups whose application has not been read yet.
    pub(super) fn unknown<'a>(
        &'a self,
        groups: &'a [Group],
    ) -> impl Iterator<Item = &'a Group> + 'a {
        groups.iter().filter(|g| !self.known.contains_key(&g.key))
    }

    /// Records what was read of the application `key`.
    pub(super) fn learn(&mut self, key: AppKey, name: String, png: Option<&[u8]>) {
        let icon_id = png.map(|png| self.store(png));
        self.known.insert(key, Known { name, icon_id });
    }

    /// Forgets the applications no longer in `groups`, and the icons no one uses.
    pub(super) fn forget_gone(&mut self, groups: &[Group]) {
        self.known
            .retain(|key, _| groups.iter().any(|g| g.key == *key));
        self.prune_images();
    }

    /// The running apps for the core, in the order of `groups`. The pending UAC prompt
    /// always asks for attention: it waits for an answer.
    pub(super) fn apps(&self, groups: &[Group]) -> Vec<RunningApp> {
        groups
            .iter()
            .map(|g| {
                let known = self.known.get(&g.key);
                let prompt = is_prompt_key(&g.key);
                RunningApp {
                    key: g.key.clone(),
                    name: known.map_or_else(|| g.target.clone(), |k| k.name.clone()),
                    target: g.target.clone(),
                    icon_id: known.and_then(|k| k.icon_id.clone()),
                    windows: g
                        .windows
                        .iter()
                        .map(|&w| RunningWindow {
                            monitor: self.screens.monitor(w),
                            attention: prompt || self.attention.any_of(&[w.0]),
                        })
                        .collect(),
                    prompt,
                }
            })
            .collect()
    }

    /// What the core is to be given for `groups`: the apps, and the key and the monitor of
    /// the window in front. `None` when it already has it.
    pub(super) fn news(&mut self, groups: &[Group]) -> Option<Given> {
        let given = Given {
            apps: self.apps(groups),
            active_key: active_key(groups, self.front),
            active_monitor: self.front.and_then(|w| self.screens.monitor(w)),
        };
        if self.given.as_ref() == Some(&given) {
            return None;
        }
        self.given = Some(given.clone());
        Some(given)
    }

    /// How many windows of the application `key` a dock of `scope` acts on, among those the
    /// core was last given.
    pub(super) fn count(&self, key: &AppKey, scope: &DockScope) -> usize {
        let mut apps = self.given.iter().flat_map(|given| &given.apps);
        apps.find(|a| a.key == *key).map_or(0, |a| {
            let windows = a.windows.iter().collect();
            scope.aim(windows, |w| w.monitor.clone()).windows.len()
        })
    }

    /// Keeps `png` under its id, encoding it only the first time; returns the id.
    pub(super) fn store(&mut self, png: &[u8]) -> String {
        let id = png_id(png);
        self.images
            .entry(id.clone())
            .or_insert_with(|| png_data_url(png));
        id
    }

    pub(super) fn prune_images(&mut self) {
        let used = |id: &String| {
            self.known.values().any(|k| k.icon_id.as_ref() == Some(id))
                || self.pinned.values().any(|p| p == id)
        };
        let unused: Vec<String> = self.images.keys().filter(|id| !used(id)).cloned().collect();
        for id in unused {
            self.images.remove(&id);
        }
    }

    /// The image with id `id` as a `data:` URL, while an app uses it.
    pub(super) fn image(&self, id: &str) -> Option<String> {
        self.images.get(id).cloned()
    }

    /// Replaces the window list with `windows`, giving each a new id.
    pub(super) fn list(&mut self, windows: &[WindowHandle]) -> Vec<u32> {
        self.listed = self.number(windows);
        self.listed.iter().map(|&(id, _)| id).collect()
    }

    /// Gives each of `windows` a new id.
    fn number(&mut self, windows: &[WindowHandle]) -> Vec<(u32, WindowHandle)> {
        windows
            .iter()
            .map(|&window| {
                self.next_id = self.next_id.wrapping_add(1);
                (self.next_id, window)
            })
            .collect()
    }

    /// Replaces the preview panel's window list with `windows`, giving each a new id.
    pub(super) fn list_preview(&mut self, windows: &[WindowHandle]) -> Vec<u32> {
        self.previewed = self.number(windows);
        self.previewed.iter().map(|&(id, _)| id).collect()
    }

    /// The window `id` names in the last preview list.
    pub(super) fn previewed(&self, id: u32) -> Option<WindowHandle> {
        window_of(&self.previewed, id)
    }

    /// Records the taskbar windows open now: a new one goes last. One that left the list
    /// keeps its place while it `exists`: it may only be on another virtual desktop, or a
    /// suspended Store window, and come back.
    pub(super) fn see(&mut self, windows: &[WindowHandle], exists: impl Fn(WindowHandle) -> bool) {
        self.seen
            .retain(|seen| windows.contains(seen) || exists(*seen));
        for window in windows {
            if !self.seen.contains(window) {
                self.seen.push(*window);
            }
        }
    }

    /// `windows` in the order they were first seen, those never seen last.
    pub(super) fn first_seen_order(&self, windows: &[WindowHandle]) -> Vec<WindowHandle> {
        let mut ordered = windows.to_vec();
        ordered.sort_by_key(|window| {
            let rank = self.seen.iter().position(|seen| seen == window);
            rank.unwrap_or(usize::MAX)
        });
        ordered
    }

    /// The window `id` names in the last list.
    pub(super) fn listed(&self, id: u32) -> Option<WindowHandle> {
        window_of(&self.listed, id)
    }

    /// Ends the attention of `front`, now in front, and of the windows `exists` says are
    /// gone.
    pub(super) fn update_attention(
        &mut self,
        front: Option<WindowHandle>,
        exists: impl Fn(WindowHandle) -> bool,
    ) {
        self.attention.retain_alive(|w| exists(WindowHandle(w)));
        self.attention.seen(front.map(|w| w.0));
    }
}

/// The window `id` names in `list`.
fn window_of(list: &[(u32, WindowHandle)], id: u32) -> Option<WindowHandle> {
    list.iter().find(|&&(i, _)| i == id).map(|&(_, w)| w)
}
