//! Notification area model: icon identity and the pinned/hidden split.
//!
//! It does not know how icons are collected from Windows.

use serde::{Deserialize, Serialize};

/// Stable identifier of a tray icon, persisted in the settings file.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TrayKey(pub String);

impl TrayKey {
    /// Builds the key of an icon: its GUID when it has one (it survives
    /// updates and moves of the executable), else the executable path and the
    /// icon's id within its window. Both are lowercased.
    pub fn new(guid: Option<&str>, exe_path: &str, uid: u32) -> TrayKey {
        match guid {
            Some(guid) => TrayKey(format!("guid:{}", guid.to_lowercase())),
            None => TrayKey(format!("exe:{}#{uid}", exe_path.to_lowercase())),
        }
    }
}

/// One icon currently in the notification area.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrayIcon {
    /// Stable identity.
    pub key: TrayKey,
    /// Tooltip text.
    pub tip: String,
    /// The name to show, from [`tray_name`].
    pub name: String,
    /// Identifier of the rendered image, when one has been produced.
    pub image_id: Option<String>,
}

/// The icons split for display.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrayView {
    /// Icons shown in the bar, in the user's pinned order.
    pub pinned: Vec<TrayIcon>,
    /// Icons kept in the overflow, in arrival order.
    pub hidden: Vec<TrayIcon>,
}

/// The name an icon goes by: the first non-blank line of its tooltip, trimmed (a tooltip
/// often adds a status on later lines), else the owning application's name, trimmed.
/// Empty when neither says anything.
pub fn tray_name(tip: &str, app_name: &str) -> String {
    tip.lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or_else(|| app_name.trim())
        .to_owned()
}

/// Splits the present icons into pinned and hidden ones. Pinned keys with no
/// matching icon are skipped.
pub fn tray_view(present: &[TrayIcon], pinned: &[TrayKey]) -> TrayView {
    TrayView {
        pinned: pinned
            .iter()
            .filter_map(|key| present.iter().find(|i| i.key == *key).cloned())
            .collect(),
        hidden: present
            .iter()
            .filter(|i| !pinned.contains(&i.key))
            .cloned()
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn icon(key: &str) -> TrayIcon {
        TrayIcon {
            key: TrayKey(key.into()),
            tip: key.into(),
            name: key.into(),
            image_id: None,
        }
    }

    fn keys(icons: &[TrayIcon]) -> Vec<&str> {
        icons.iter().map(|i| i.key.0.as_str()).collect()
    }

    #[test]
    fn name_is_the_first_line_of_the_tip_trimmed() {
        assert_eq!(tray_name("  Discord \nConnecté", "Discord"), "Discord");
        assert_eq!(
            tray_name("\n  \nGrok Bot (2)\n", "Grok Bot"),
            "Grok Bot (2)"
        );
        assert_eq!(
            tray_name("2\u{a0}applications utilisent votre micro", ""),
            "2\u{a0}applications utilisent votre micro"
        );
    }

    #[test]
    fn name_without_tip_is_the_application_name() {
        assert_eq!(tray_name("", "Razer App Engine"), "Razer App Engine");
        assert_eq!(tray_name(" \n ", " DPM "), "DPM");
        assert_eq!(tray_name("", ""), "");
    }

    #[test]
    fn key_prefers_the_guid() {
        let key = TrayKey::new(Some("{AB-CD}"), "C:\\X.exe", 1);
        assert_eq!(key.0, "guid:{ab-cd}");
    }

    #[test]
    fn key_without_guid_is_exe_and_uid() {
        let key = TrayKey::new(None, "C:\\Program Files\\Discord\\Discord.exe", 3);
        assert_eq!(key.0, "exe:c:\\program files\\discord\\discord.exe#3");
    }

    #[test]
    fn pinned_follow_the_pinned_order() {
        let present = [icon("a"), icon("b"), icon("c")];
        let view = tray_view(&present, &[TrayKey("c".into()), TrayKey("a".into())]);
        assert_eq!(keys(&view.pinned), ["c", "a"]);
        assert_eq!(keys(&view.hidden), ["b"]);
    }

    #[test]
    fn new_icons_are_hidden_in_arrival_order() {
        let present = [icon("z"), icon("a"), icon("m")];
        let view = tray_view(&present, &[]);
        assert!(view.pinned.is_empty());
        assert_eq!(keys(&view.hidden), ["z", "a", "m"]);
    }

    #[test]
    fn pinned_but_absent_icons_are_not_shown() {
        let view = tray_view(&[icon("a")], &[TrayKey("gone".into()), TrayKey("a".into())]);
        assert_eq!(keys(&view.pinned), ["a"]);
        assert!(view.hidden.is_empty());
    }
}
