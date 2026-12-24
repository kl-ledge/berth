//! Dock intents on the core: running apps, pins, separators, order and look.
//!
//! These intents never touch the layout lock: it guards widgets only. The
//! stored dock list stays normalized after each of them.

use std::collections::HashSet;

use crate::dock::{
    dock_view, normalize, AppKey, DockEntry, DockItemView, DockScope, DockView, RunningApp,
    ScreenDock,
};
use crate::files::FileManager;
use crate::layout::MonitorId;
use crate::settings::{DOCK_GAP_MAX, DOCK_GAP_MIN, DOCK_PCT_MAX, DOCK_PCT_MIN};

use super::{Core, Refusal};

impl Core {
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

    /// Stores the monitor of the window in front; `None` when it is unknown. A dock that
    /// shows only its screen's apps marks the app in front only when this is its monitor.
    pub fn set_active_monitor(&mut self, monitor: Option<MonitorId>) {
        self.active_monitor = monitor;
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
    /// [`Refusal::ElevationPrompt`] when pinning the pending UAC prompt.
    pub fn dock_pin(&mut self, key: &AppKey, pinned: bool) -> Result<(), Refusal> {
        if pinned {
            self.refuse_prompt(key)?;
        }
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
    /// [`Refusal::ElevationPrompt`] for the pending UAC prompt.
    pub fn dock_move(&mut self, key: &AppKey, to: usize) -> Result<(), Refusal> {
        self.refuse_prompt(key)?;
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

    /// Refuses `key` when it is the pending UAC prompt's entry.
    fn refuse_prompt(&self, key: &AppKey) -> Result<(), Refusal> {
        if self.running.iter().any(|r| &r.key == key && r.prompt) {
            return Err(Refusal::ElevationPrompt);
        }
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
            FileManager::TotalCommander { exe }
            | FileManager::Hold { exe }
            | FileManager::Custom { exe, .. } => {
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
            items: self.dock_items(&DockScope::All),
            screens: self.screen_docks(),
            pct: self.settings.dock_pct,
            gap: self.settings.dock_gap,
            magnify: self.settings.dock_magnify,
        }
    }

    /// The docks that show only their screen's open apps, each with its slots.
    fn screen_docks(&self) -> Vec<ScreenDock> {
        self.dock_monitors()
            .filter_map(|m| match self.dock_scope(Some(&m.id)) {
                DockScope::All => None,
                scope @ DockScope::Screen(_) => Some(ScreenDock {
                    monitor: m.id.clone(),
                    items: self.dock_items(&scope),
                }),
            })
            .collect()
    }

    /// The slots of a dock that shows the windows of `scope`.
    pub(super) fn dock_items(&self, scope: &DockScope) -> Vec<DockItemView> {
        let running: Vec<RunningApp> = self
            .running
            .iter()
            .filter_map(|r| scope.narrow(r))
            .collect();
        let active = self
            .active_key
            .as_ref()
            .filter(|_| scope.shows(self.active_monitor.as_ref()));
        // A pinned app open on another screen only is not in `running`, but keeps the icon
        // it shows on the other docks.
        let icons = |key: &AppKey| {
            self.running_of(key)
                .and_then(|r| r.icon_id.clone())
                .or_else(|| self.pinned_icons.get(key).cloned())
        };
        dock_view(
            &self.settings.dock,
            &self.settings.file_manager.slot(),
            &running,
            active,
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
