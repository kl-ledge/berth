//! The table of Windows Settings pages: title, keywords and `ms-settings:` address.
//!
//! Data only: one file per part of the Settings app, joined here in one ordered slice.
//! Addresses: <https://learn.microsoft.com/windows/apps/develop/launch/launch-settings-app>.

use super::SettingsPageEntry;

mod accessibility;
mod apps_accounts;
mod common;
mod devices;
mod network;
mod personalization;
mod privacy_system;

/// The parts, in table order: the most common pages first, then each part of the
/// Settings app.
const PARTS: &[&[SettingsPageEntry]] = &[
    common::PAGES,
    devices::PAGES,
    network::PAGES,
    personalization::PAGES,
    apps_accounts::PAGES,
    accessibility::PAGES,
    privacy_system::PAGES,
];

const LEN: usize = {
    let mut len = 0;
    let mut part = 0;
    while part < PARTS.len() {
        len += PARTS[part].len();
        part += 1;
    }
    len
};

/// The parts joined, at compile time.
const JOINED: [SettingsPageEntry; LEN] = {
    let mut all = [PARTS[0][0]; LEN];
    let (mut at, mut part) = (0, 0);
    while part < PARTS.len() {
        let mut i = 0;
        while i < PARTS[part].len() {
            all[at] = PARTS[part][i];
            at += 1;
            i += 1;
        }
        part += 1;
    }
    all
};

/// Every settings page, most common first.
///
/// The order is a tie-break between equal matches, so the pages people look
/// for most often ("wifi", "son", "mise à jour") come first.
pub const SETTINGS_PAGES: &[SettingsPageEntry] = &JOINED;
