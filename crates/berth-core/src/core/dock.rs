//! Dock intents on the core: running apps, pins, separators, order and look.
//!
//! These intents never touch the layout lock: it guards widgets only. The
//! stored dock list stays normalized after each of them.

use std::collections::HashSet;

use crate::dock::{
    dock_rect, dock_reserve, dock_view, hover_rect, normalize, AppKey, DockEntry, DockItemView,
    DockView, RunningApp,
};
use crate::files::FileManager;
use crate::layout::{MonitorId, Rect};
use crate::settings::{DOCK_GAP_MAX, DOCK_GAP_MIN, DOCK_PCT_MAX, DOCK_PCT_MIN};

use super::{Core, Refusal};

/// Where the dock goes on the primary monitor and whether it is shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DockPlacement {
    /// The monitor the dock belongs to.
    pub monitor: MonitorId,
    /// The dock's strip at the bottom of the monitor, in physical pixels: what the free
    /// zone and the tile grids stop above, shown or not.
    pub reserve: Rect,
    /// The dock at rest: the whole strip, whatever the shell's width, so that the window
    /// does not move when an app joins or leaves (issue #36). The window itself stands on
    /// [`DockPlacement::hover_rect`]; this is the base that rectangle is raised from.
    pub rect: Rect,
    /// The dock window's rectangle: [`DockPlacement::rect`] raised, same bottom edge,
    /// with room for the magnified icons and their names (ADR 0007).
    pub hover_rect: Rect,
    /// False while a fullscreen window covers the monitor and the setting
    /// asks the dock to step aside, or while the window in front is maximized on the
    /// monitor and the pointer has not revealed the dock.
    pub visible: bool,
}

impl Core {
    /// Returns the dock's placement on the primary monitor.
    pub fn dock_layout(&self) -> DockPlacement {
        let m = self.primary();
        let pct = self.settings.dock_pct;
        DockPlacement {
            monitor: m.id.clone(),
            reserve: dock_reserve(m, pct),
            rect: dock_rect(m, pct),
            hover_rect: hover_rect(m, pct),
            visible: !(self.dock_hidden_for_fullscreen()
                || (self.maximized_on.as_ref() == Some(&m.id) && !self.dock_revealed)),
        }
    }

    /// The dock's strip on its monitor ([`DockPlacement::reserve`]), shown or not. It is
    /// always there today; `None` would mean no dock, and the free zone would be the work
    /// area.
    pub fn dock_strip(&self) -> Option<Rect> {
        Some(self.dock_layout().reserve)
    }

    /// Records whether the pointer reveals the dock before a maximized window (see
    /// [`crate::dock::reveal_step`]). Returns true when the value changes.
    pub fn set_dock_revealed(&mut self, on: bool) -> bool {
        std::mem::replace(&mut self.dock_revealed, on) != on
    }

    /// Whether the pointer must be watched for the reveal, and if so the reveal now:
    /// `Some(revealed)` while the dock is revealed or the window in front is maximized on
    /// the dock's screen, `None` otherwise. A reveal outlives the maximized window that
    /// asked for it, so it is watched until the pointer ends it. A dock hidden for a
    /// fullscreen window is not watched, even when that window is also maximized: the
    /// pointer cannot bring it back.
    pub fn dock_reveal(&self) -> Option<bool> {
        let maximized = self.maximized_on.as_ref() == Some(&self.primary().id);
        let watched = (self.dock_revealed || maximized) && !self.dock_hidden_for_fullscreen();
        watched.then_some(self.dock_revealed)
    }

    /// Whether a fullscreen window covers the dock's screen and the setting asks the dock
    /// to step aside.
    fn dock_hidden_for_fullscreen(&self) -> bool {
        self.settings.fullscreen_hides_bar && self.fullscreen.is_fullscreen(&self.primary().id)
    }

    /// Replaces the running apps, keeping the order they were first seen in:
    /// a known key keeps its place, a new one goes last. A key given twice
    /// keeps its first entry.
    pub fn set_running(&mut self, mut apps: Vec<RunningApp>) {
        let mut seen = HashSet::new();
        apps.retain(|a| seen.insert(a.key.clone()));
        let mut ordered = Vec::with_capacity(apps.len());
        for known in &self.running {
            if let Some(i) = apps.iter().position(|a| a.key == known.key) {
                ordered.push(apps.remove(i));
            }
        }
        ordered.extend(apps);
        self.running = ordered;
    }

    /// Stores the app in front; `None` when it is not a dock app.
    pub fn set_active_key(&mut self, key: Option<AppKey>) {
        self.active_key = key;
    }

    /// Stores the icon shown for a pinned app while it is closed; `None`
    /// forgets it.
    pub fn set_pinned_icon(&mut self, key: AppKey, icon_id: Option<String>) {
        match icon_id {
            Some(id) => self.pinned_icons.insert(key, id),
            None => self.pinned_icons.remove(&key),
        };
    }

    /// Pins a running app (appended last) or unpins an app with the
    /// separator that follows it and its closed-app icon. Pinning a pinned app or unpinning an
    /// unpinned one changes nothing.
    ///
    /// # Errors
    ///
    /// [`Refusal::UnknownApp`] when pinning an app that is neither pinned nor
    /// running: its name and target are unknown. [`Refusal::FilesSlot`] when unpinning
    /// the file manager's slot: it goes through [`Core::set_files_in_dock`].
    pub fn dock_pin(&mut self, key: &AppKey, pinned: bool) -> Result<(), Refusal> {
        match (self.pinned_at(key), pinned) {
            (Some(_), true) | (None, false) => {}
            (None, true) => {
                let entry = self.running_entry(key).ok_or(Refusal::UnknownApp)?;
                self.settings.dock.push(entry);
            }
            (Some(_), false) if self.is_files_key(key) => return Err(Refusal::FilesSlot),
            (Some(i), false) => {
                self.take_pinned(i);
                self.pinned_icons.remove(key);
            }
        }
        self.normalize_dock();
        Ok(())
    }

    /// Adds (`on`) or removes the separator right after a pinned app. Adding
    /// one after the last pinned app changes nothing: a trailing separator is
    /// normalized away, and the automatic one already marks the end.
    ///
    /// # Errors
    ///
    /// [`Refusal::UnknownApp`] when `after` is not pinned.
    pub fn dock_separator(&mut self, after: &AppKey, on: bool) -> Result<(), Refusal> {
        let i = self.pinned_at(after).ok_or(Refusal::UnknownApp)?;
        let dock = &mut self.settings.dock;
        let has = dock.get(i + 1) == Some(&DockEntry::Separator);
        if on && !has {
            dock.insert(i + 1, DockEntry::Separator);
        } else if !on && has {
            dock.remove(i + 1);
        }
        self.normalize_dock();
        Ok(())
    }

    /// Moves an app to rank `to` among the pinned apps once it is taken out
    /// (clamped to the end), with the separator that follows it. A running
    /// unpinned app is pinned there.
    ///
    /// # Errors
    ///
    /// [`Refusal::UnknownApp`] when the app is neither pinned nor running.
    pub fn dock_move(&mut self, key: &AppKey, to: usize) -> Result<(), Refusal> {
        let moved = match self.pinned_at(key) {
            Some(i) => self.take_pinned(i),
            None => vec![self.running_entry(key).ok_or(Refusal::UnknownApp)?],
        };
        let dock = &mut self.settings.dock;
        let at = dock
            .iter()
            .enumerate()
            .filter(|(_, e)| matches!(e, DockEntry::App { .. } | DockEntry::Files))
            .nth(to)
            .map_or(dock.len(), |(i, _)| i);
        dock.splice(at..at, moved);
        self.normalize_dock();
        Ok(())
    }

    /// Returns what launching an app opens: its pinned target, else the
    /// running app's.
    pub fn dock_target(&self, key: &AppKey) -> Option<String> {
        if self.is_files_key(key) {
            return Some(self.settings.file_manager.exe().to_owned());
        }
        self.settings
            .dock
            .iter()
            .find_map(|e| match e {
                DockEntry::App { key: k, target, .. } if k == key => Some(target.clone()),
                _ => None,
            })
            .or_else(|| self.running_of(key).map(|r| r.target.clone()))
    }

    /// The file manager behind the Files slot.
    pub fn file_manager(&self) -> &FileManager {
        &self.settings.file_manager
    }

    /// Chooses the file manager. The program path is cleaned (spaces and quotes around
    /// it dropped); the other fields are stored as given.
    ///
    /// # Errors
    ///
    /// [`Refusal::EmptyProgram`] when the program path is empty once cleaned; nothing
    /// changes.
    pub fn set_file_manager(&mut self, mut manager: FileManager) -> Result<(), Refusal> {
        match &mut manager {
            FileManager::Explorer => {}
            FileManager::TotalCommander { exe } | FileManager::Custom { exe, .. } => {
                *exe = clean_program(exe);
                if exe.is_empty() {
                    return Err(Refusal::EmptyProgram);
                }
            }
        }
        self.settings.file_manager = manager;
        self.normalize_dock();
        Ok(())
    }

    /// Shows the Files slot first in the dock (absorbing the manager's own pin), or hides
    /// it with its separator. Doing either twice changes nothing.
    pub fn set_files_in_dock(&mut self, on: bool) {
        let at = self
            .settings
            .dock
            .iter()
            .position(|e| *e == DockEntry::Files);
        match (at, on) {
            (None, true) => self.settings.dock.insert(0, DockEntry::Files),
            (Some(i), false) => {
                self.take_pinned(i);
            }
            _ => {}
        }
        self.normalize_dock();
    }

    /// Every pinned app with what launching it opens, the Files slot as the manager's
    /// key and program.
    pub fn pinned_targets(&self) -> Vec<(AppKey, String)> {
        let slot = self.settings.file_manager.slot();
        self.settings
            .dock
            .iter()
            .filter_map(|e| match e {
                DockEntry::App { key, target, .. } => Some((key.clone(), target.clone())),
                DockEntry::Files => Some((slot.key.clone(), slot.target.clone())),
                DockEntry::Separator => None,
            })
            .collect()
    }

    /// Whether the key is the file manager's and the slot is shown.
    pub fn is_files_key(&self, key: &AppKey) -> bool {
        self.settings.dock.contains(&DockEntry::Files) && *key == self.settings.file_manager.key()
    }

    /// Sets the dock scale: rounded to the nearest step of 5 (half up), then
    /// clamped to the allowed range.
    pub fn set_dock_pct(&mut self, pct: u16) {
        let snapped = pct.saturating_add(2) / 5 * 5;
        self.settings.dock_pct = snapped.clamp(DOCK_PCT_MIN, DOCK_PCT_MAX);
    }

    /// Sets the gap between dock icons, clamped to the allowed range.
    pub fn set_dock_gap(&mut self, gap: u16) {
        self.settings.dock_gap = gap.clamp(DOCK_GAP_MIN, DOCK_GAP_MAX);
    }

    /// Turns the magnification under the pointer on or off.
    pub fn set_dock_magnify(&mut self, on: bool) {
        self.settings.dock_magnify = on;
    }

    /// Builds the dock part of the snapshot.
    pub(super) fn dock_snapshot(&self) -> DockView {
        DockView {
            items: self.dock_items(),
            pct: self.settings.dock_pct,
            gap: self.settings.dock_gap,
            magnify: self.settings.dock_magnify,
        }
    }

    /// The slots the snapshot publishes.
    fn dock_items(&self) -> Vec<DockItemView> {
        let icons = |key: &AppKey| self.pinned_icons.get(key).cloned();
        dock_view(
            &self.settings.dock,
            &self.settings.file_manager.slot(),
            &self.running,
            self.active_key.as_ref(),
            &icons,
        )
    }

    /// Index of a pinned app in the stored dock list.
    fn pinned_at(&self, key: &AppKey) -> Option<usize> {
        let files = self.is_files_key(key);
        self.settings.dock.iter().position(|e| match e {
            DockEntry::App { key: k, .. } => k == key,
            DockEntry::Files => files,
            DockEntry::Separator => false,
        })
    }

    fn running_of(&self, key: &AppKey) -> Option<&RunningApp> {
        self.running.iter().find(|r| &r.key == key)
    }

    /// The entry pinning a running app.
    fn running_entry(&self, key: &AppKey) -> Option<DockEntry> {
        self.running_of(key).map(|r| DockEntry::App {
            key: r.key.clone(),
            name: r.name.clone(),
            target: r.target.clone(),
        })
    }

    /// Takes the pinned app at `i` out of the list, with its separator.
    fn take_pinned(&mut self, i: usize) -> Vec<DockEntry> {
        let dock = &mut self.settings.dock;
        let end = if dock.get(i + 1) == Some(&DockEntry::Separator) {
            i + 2
        } else {
            i + 1
        };
        dock.drain(i..end).collect()
    }

    fn normalize_dock(&mut self) {
        self.settings.dock = normalize(
            std::mem::take(&mut self.settings.dock),
            &self.settings.file_manager.key(),
        );
    }
}

/// A program path without the spaces and quotes a pasted path comes with.
fn clean_program(exe: &str) -> String {
    exe.trim().trim_matches('"').trim().to_owned()
}
