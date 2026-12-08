//! Dock model: pinned entries, their stable identity and what the dock shows.
//!
//! It does not know how apps are launched or how running windows are found.

mod entries;
mod geometry;
mod restart;
mod slide;
mod view;
mod visibility;

use serde::{Deserialize, Serialize};

pub use entries::normalize;
pub use geometry::{
    dock_rect, dock_reserve, hover_rect, icon_logical, shell_width, DOCK_FLOAT, DOCK_ICON,
    SEPARATOR_W, SHELL_EXTRA, SHELL_PAD_X,
};
pub use restart::{strips_clear, Reading, StripCatchUp};
pub use slide::{slide_distance, slide_held, Slide, SLIDE_MS};
pub use view::{dock_view, DockItemView, DockView, RunningApp};
pub use visibility::reveal_step;

/// Stable identifier of a dock app, persisted in the settings file.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct AppKey(pub String);

impl AppKey {
    /// Key of an app launched from an executable.
    ///
    /// Lowercasing approximates Windows' case-insensitive path comparison
    /// (NTFS upcase table): <https://learn.microsoft.com/windows/win32/fileio/naming-a-file>.
    pub fn exe(path: &str) -> AppKey {
        AppKey(format!("exe:{}", path.to_lowercase()))
    }

    /// Key of a packaged app by its application user model id, lowercased.
    pub fn aumid(id: &str) -> AppKey {
        AppKey(format!("aumid:{}", id.to_lowercase()))
    }
}

/// One slot of the dock.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum DockEntry {
    /// A pinned app.
    App {
        /// Stable identity.
        key: AppKey,
        /// Name shown to the user.
        name: String,
        /// What launching the app opens: an executable path or a shell target.
        target: String,
    },
    /// A visual divider between groups of apps.
    Separator,
}

/// The dock a fresh install starts with: File Explorer alone.
pub fn default_dock() -> Vec<DockEntry> {
    let target = "C:\\Windows\\explorer.exe";
    vec![DockEntry::App {
        key: AppKey::exe(target),
        name: "Explorateur de fichiers".into(),
        target: target.into(),
    }]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dock_list_round_trips_through_json() {
        let json = r#"[{"kind":"app","key":"exe:c:\\a.exe","name":"A","target":"C:\\A.exe"},{"kind":"separator"}]"#;
        let dock: Vec<DockEntry> = serde_json::from_str(json).unwrap();
        assert_eq!(
            dock,
            vec![
                DockEntry::App {
                    key: AppKey::exe("C:\\A.exe"),
                    name: "A".into(),
                    target: "C:\\A.exe".into(),
                },
                DockEntry::Separator,
            ]
        );
        assert_eq!(serde_json::to_string(&dock).unwrap(), json);
    }

    #[test]
    fn app_key_is_lowercase() {
        assert_eq!(AppKey::exe("C:\\X\\A.exe").0, "exe:c:\\x\\a.exe");
        assert_eq!(
            AppKey::aumid("Microsoft.Foo!App").0,
            "aumid:microsoft.foo!app"
        );
    }
}
