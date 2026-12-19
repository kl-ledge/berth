//! The « Quoi de neuf » window on the core: held until the primary screen is free.
//!
//! The app lists the notes files and calls [`Core::set_releases`] once; it asks
//! [`Core::whats_new_due`] when a window event may have freed the primary
//! monitor. `last_seen_version` is written only when the user has seen the
//! window or there was nothing to show, and never when the installed version is
//! unreadable (a dev build).

use crate::whats_new::{at_start, on_demand, seen, Release, Version, WhatsNewView};

use super::Core;

impl Core {
    /// Stores the notes files and decides what the first window shows.
    ///
    /// With nothing to show, marks the installed version seen and returns
    /// `true` when the settings changed (the caller saves them). With
    /// something, keeps it pending and returns `false`.
    pub fn set_releases(&mut self, releases: Vec<Release>) -> bool {
        self.whats_new_pending = at_start(
            &self.app_version,
            self.settings.last_seen_version.as_deref(),
            &releases,
        );
        self.releases = releases;
        if self.whats_new_pending.is_some() {
            return false;
        }
        self.mark_seen()
    }

    /// The pending window, unless a fullscreen window covers the primary monitor.
    pub fn whats_new_due(&self) -> Option<WhatsNewView> {
        let pending = self.whats_new_pending.as_ref()?;
        if self.fullscreen.is_fullscreen(&self.primary().id) {
            return None;
        }
        Some(pending.clone())
    }

    /// The window « Voir » opens: the newest notes at or below the installed version.
    pub fn whats_new_on_demand(&self) -> Option<WhatsNewView> {
        on_demand(&self.app_version, &self.releases)
    }

    /// The window was closed: drops the pending view and marks the version seen.
    /// Returns whether the settings changed.
    pub fn whats_new_closed(&mut self) -> bool {
        self.whats_new_pending = None;
        self.mark_seen()
    }

    /// Writes the seen version, unless the installed one is unreadable.
    fn mark_seen(&mut self) -> bool {
        if Version::parse(&self.app_version).is_none() {
            return false;
        }
        let value = seen(
            self.settings.last_seen_version.as_deref(),
            &self.app_version,
        );
        if self.settings.last_seen_version.as_deref() == Some(value.as_str()) {
            return false;
        }
        self.settings.last_seen_version = Some(value);
        true
    }
}
