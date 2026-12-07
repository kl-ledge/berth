//! The icon table: what the snapshot and the settings name ([`TrayKey`]) mapped to what a
//! click needs ([`TrayIconId`]), and each icon's image as a `data:` URL made once per
//! distinct PNG. It does not decide which icons are pinned: the core does.

use berth_core::bar::{tray_name, TrayIcon, TrayKey};
use berth_shell::{TrayEvent, TrayIconId, TrayIconInfo};

use crate::png::{png_data_url, png_id};

/// One icon as last reported.
#[derive(Debug, Clone)]
struct Entry {
    key: TrayKey,
    id: TrayIconId,
    tip: String,
    app_name: String,
    image_id: Option<String>,
    visible: bool,
    clickable: bool,
}

/// The icons present, in arrival order, and the images they use, by image id.
#[derive(Debug, Default)]
pub(super) struct Icons {
    entries: Vec<Entry>,
    images: Vec<(String, String)>,
}

impl Icons {
    /// Takes one change of the notification area.
    ///
    /// An icon is found by its id, else by its key: an application that recreated its
    /// window keeps its place, and its key now leads to the new window.
    ///
    /// An icon met without a callback stays unclickable until its application removes it,
    /// even when a later call gives one. Windows' volume and Security icons reach Berth only
    /// as `NIM_MODIFY` (no callback) until an Explorer restart makes them send `NIM_ADD`
    /// with one; listing them then would change the list a restart must leave alone (final
    /// acceptance, A′).
    pub(super) fn apply(&mut self, event: TrayEvent) {
        match event {
            TrayEvent::Upsert(info) => self.upsert(info),
            TrayEvent::Remove(id) => self.entries.retain(|e| e.id != id),
        }
        let entries = &self.entries;
        self.images
            .retain(|(id, _)| entries.iter().any(|e| e.image_id.as_ref() == Some(id)));
    }

    fn upsert(&mut self, info: TrayIconInfo) {
        let key = TrayKey::new(info.guid.as_deref(), &info.exe_path, info.id.uid);
        let image_id = info.png.as_deref().map(|png| self.store(png));
        let at = self
            .entries
            .iter()
            .position(|e| e.id == info.id || e.key == key);
        let met_clickable = at.is_none_or(|at| self.entries[at].clickable);
        self.entries.retain(|e| e.id != info.id && e.key != key);
        let entry = Entry {
            key,
            id: info.id,
            tip: info.tip,
            app_name: info.app_name,
            image_id,
            visible: info.visible,
            clickable: info.clickable && met_clickable,
        };
        // Every entry before `at` was kept, so `at` is still where the icon stood.
        match at {
            Some(at) => self.entries.insert(at, entry),
            None => self.entries.push(entry),
        }
    }

    /// Keeps `png` under its id, encoding it only the first time; returns the id.
    fn store(&mut self, png: &[u8]) -> String {
        let id = png_id(png);
        if !self.images.iter().any(|(known, _)| *known == id) {
            self.images.push((id.clone(), png_data_url(png)));
        }
        id
    }

    /// The icons the applications show, for `Core::set_tray`. An icon no click can reach
    /// (no callback message, such as Explorer's own) would be a dead row: it is left out.
    pub(super) fn present(&self) -> Vec<TrayIcon> {
        self.entries
            .iter()
            .filter(|e| e.visible && e.clickable)
            .map(|e| TrayIcon {
                key: e.key.clone(),
                tip: e.tip.clone(),
                name: tray_name(&e.tip, &e.app_name),
                image_id: e.image_id.clone(),
            })
            .collect()
    }

    /// The icon that `key` names now.
    pub(super) fn icon(&self, key: &TrayKey) -> Option<TrayIconId> {
        self.entries.iter().find(|e| e.key == *key).map(|e| e.id)
    }

    /// The image with id `id` as a `data:` URL, while an icon uses it.
    pub(super) fn image(&self, id: &str) -> Option<String> {
        self.images
            .iter()
            .find(|(known, _)| known == id)
            .map(|(_, url)| url.clone())
    }
}
