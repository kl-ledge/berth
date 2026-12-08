//! One icon as the spy keeps it: what is reported, and what its clicks need.
//!
//! No Win32 call. The bytes of a call are [`super::data::Notify`]; this module only
//! folds them into the entry.

use super::data::Notify;
use super::{TrayIconId, TrayIconInfo};

/// An icon as the spy keeps it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Entry {
    /// What [`super::TrayEvent::Upsert`] reports.
    pub info: TrayIconInfo,
    /// The message clicks are sent with; `None` until the application gives one.
    pub callback: Option<u32>,
    /// The click protocol version; 0 until `NIM_SETVERSION`.
    pub version: u32,
    /// Kept out of Berth's list while it lives, whatever its callback (see
    /// [`berth_core::bar::Sweep::hold`]).
    pub held: bool,
    /// Process that owned the window when this entry was created. 0 when Windows would
    /// not say. A later call from another process does not keep the entry.
    pub owner_pid: u32,
    /// When the entry was created, on the tray thread's clock, in milliseconds.
    pub first_ms: u64,
    /// When it last received `NIM_ADD` with a callback, on that same clock.
    pub added_ms: Option<u64>,
}

impl Entry {
    /// A new, visible icon of the application at `exe_path`, named `app_name`, owned by
    /// `owner_pid`, created at `first_ms` on the tray thread's clock, with nothing else known.
    pub(super) fn new(
        id: TrayIconId,
        exe_path: String,
        app_name: String,
        owner_pid: u32,
        first_ms: u64,
    ) -> Entry {
        Entry {
            info: TrayIconInfo {
                id,
                guid: None,
                exe_path,
                app_name,
                tip: String::new(),
                png: None,
                visible: true,
                clickable: false,
            },
            callback: None,
            version: 0,
            held: false,
            owner_pid,
            first_ms,
            added_ms: None,
        }
    }

    /// What names the icon across windows: see [`berth_core::bar::identity`].
    pub(super) fn identity(&self) -> String {
        berth_core::bar::identity(
            self.info.guid.as_deref(),
            &self.info.exe_path,
            self.info.id.uid,
        )
    }

    /// Keeps the icon out of Berth's list while it lives; its callback stays known.
    pub(super) fn hold(&mut self) {
        self.held = true;
        self.info.clickable = false;
    }

    /// Whether Berth lists the icon: shown by its application and clickable, so not held.
    /// The app's bar keeps the same two conditions.
    pub(super) fn listed(&self) -> bool {
        self.info.visible && self.info.clickable
    }

    /// The icon as the run log names it: its application, then its tooltip's first line.
    pub(super) fn name(&self) -> String {
        format!(
            "{} ({})",
            self.info.app_name,
            self.info.tip.lines().next().unwrap_or("")
        )
    }

    /// Takes the fields `notify` carries and keeps the others. `png` is the image read from
    /// `notify.icon`: `None` when the call gave no icon, `Some(None)` when it could not be
    /// read.
    pub(super) fn apply(&mut self, notify: &Notify, png: Option<Option<Vec<u8>>>) {
        if let Some(png) = png {
            self.info.png = png;
        }
        if let Some(tip) = &notify.tip {
            self.info.tip.clone_from(tip);
        }
        if let Some(guid) = &notify.guid {
            self.info.guid = Some(guid.clone());
        }
        if let Some(hidden) = notify.hidden {
            self.info.visible = !hidden;
        }
        self.callback = notify.callback.or(self.callback);
        self.info.clickable = self.callback.is_some() && !self.held;
        self.version = notify.version.unwrap_or(self.version);
    }
}
