//! Dock model: pinned entries, their stable identity and what the dock shows.
//!
//! It does not know how apps are launched or how running windows are found.

mod attention;
mod entries;
mod geometry;
mod min_rect;
mod peek;
mod preview;
mod preview_place;
mod restart;
mod scope;
mod slide;
mod view;
mod visibility;

use serde::{Deserialize, Serialize};

pub use attention::Attention;
pub use entries::normalize;
pub use geometry::{
    dock_rect, dock_reserve, hover_rect, icon_logical, shell_width, DOCK_FLOAT, DOCK_ICON,
    SEPARATOR_W, SHELL_EXTRA, SHELL_PAD_BOTTOM, SHELL_PAD_X,
};
pub use min_rect::{dock_target, icon_offsets, min_rect, DockTarget};
pub use peek::{picture_rect, reopened_rect, PeekStep, PeekTracker, PEEK_LEAVE_MS, PEEK_OPEN_MS};
pub use preview::{PreviewStep, PreviewTracker, PREVIEW_LEAVE_MS, PREVIEW_OPEN_MS};
pub use preview_place::{
    preview_layout, preview_max_height, preview_place, preview_window_margin, PreviewLayout,
    PreviewPlace,
};
pub use restart::{strips_clear, Reading, StripCatchUp};
pub use scope::{Aimed, DockScope};
pub use slide::{slide_distance, slide_held, Slide, SLIDE_MS};
pub use view::{dock_view, DockItemView, DockView, RunningApp, RunningWindow, ScreenDock};
pub use visibility::reveal_step;

/// Which screens show a dock.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DockScreens {
    /// One dock on every connected screen, each with the same pinned apps; [`DockApps`] says
    /// which open ones it shows.
    All,
    /// One dock, on the primary screen; also what any other value in the settings file
    /// reads as (`serde(other)` must sit on the last variant).
    #[default]
    #[serde(other)]
    Primary,
}

/// Which open apps each screen's dock shows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DockApps {
    /// A secondary screen's dock shows the open apps of its screen; the primary screen's
    /// dock still shows them all.
    Screen,
    /// Every dock shows every open app; also what any other value in the settings file
    /// reads as (`serde(other)` must sit on the last variant).
    #[default]
    #[serde(other)]
    All,
}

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
    /// The file manager's permanent slot; what it runs comes from the settings.
    Files,
}

/// The file manager's slot as the dock shows and launches it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilesSlot {
    /// Dock key of the file manager's program.
    pub key: AppKey,
    /// Name shown to the user.
    pub name: String,
    /// What launching the slot opens: the executable path.
    pub target: String,
}

/// The dock a fresh install starts with: the file manager's slot alone.
pub fn default_dock() -> Vec<DockEntry> {
    vec![DockEntry::Files]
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
    fn files_entry_json_is_kind_files() {
        assert_eq!(
            serde_json::to_string(&DockEntry::Files).unwrap(),
            r#"{"kind":"files"}"#
        );
        assert_eq!(default_dock(), vec![DockEntry::Files]);
    }

    #[test]
    fn dock_screens_read_primary_unless_all() {
        let read = |json: &str| serde_json::from_str::<DockScreens>(json).unwrap();
        assert_eq!(read(r#""all""#), DockScreens::All);
        assert_eq!(read(r#""primary""#), DockScreens::Primary);
        assert_eq!(read(r#""left""#), DockScreens::Primary);
        assert_eq!(
            serde_json::to_string(&DockScreens::All).unwrap(),
            r#""all""#
        );
    }

    #[test]
    fn dock_apps_read_all_unless_screen() {
        let read = |json: &str| serde_json::from_str::<DockApps>(json).unwrap();
        assert_eq!(read(r#""screen""#), DockApps::Screen);
        assert_eq!(read(r#""all""#), DockApps::All);
        assert_eq!(read(r#""left""#), DockApps::All);
        assert_eq!(
            serde_json::to_string(&DockApps::Screen).unwrap(),
            r#""screen""#
        );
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
