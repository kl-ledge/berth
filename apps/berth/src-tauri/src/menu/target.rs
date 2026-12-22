//! What a menu opens on, and how the view tells its card's size.
//!
//! Plain data with its JSON form and the query that carries it in the window's URL; it
//! places nothing (see `place`) and opens no window.

use berth_core::dock::AppKey;
use berth_core::layout::{InstanceId, MonitorId};
use serde::{Deserialize, Serialize};

/// What the one menu window is opened on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum MenuTarget {
    /// A desktop tile: the tile menu.
    Tile {
        /// The tile.
        id: InstanceId,
    },
    /// An app of the dock: its windows and its dock actions.
    DockApp {
        /// The app.
        key: AppKey,
        /// The monitor of the dock it was opened from, whose windows it is about; all of
        /// the app's when absent.
        monitor: Option<MonitorId>,
    },
    /// The dock's shell around the icons: the dock settings.
    DockBackground,
}

impl MenuTarget {
    /// The query that names this target in the menu window's URL, its values
    /// percent-encoded: `kind=tile&id=3`, `kind=dockApp&key=…&monitor=…` (no
    /// `monitor` without one), `kind=dockBackground`.
    pub fn query(&self) -> String {
        match self {
            MenuTarget::Tile { id } => format!("kind=tile&id={}", id.0),
            MenuTarget::DockApp { key, monitor } => {
                let monitor = monitor
                    .as_ref()
                    .map_or_else(String::new, |m| format!("&monitor={}", encode(&m.0)));
                format!("kind=dockApp&key={}{monitor}", encode(&key.0))
            }
            MenuTarget::DockBackground => "kind=dockBackground".into(),
        }
    }

    /// Whether the card hangs above the cursor (the dock is at the bottom of the screen)
    /// rather than below it.
    pub fn above_cursor(&self) -> bool {
        !matches!(self, MenuTarget::Tile { .. })
    }
}

/// The size of the menu's card as the view measured it, in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct CardSize {
    /// Width of the card.
    pub width: f64,
    /// Height of the card.
    pub height: f64,
}

impl CardSize {
    /// The size with each side kept within 1..=4096; a side that is not a number becomes 1.
    pub fn clamped(self) -> CardSize {
        let side = |v: f64| {
            if v.is_finite() {
                v.clamp(1.0, 4096.0)
            } else {
                1.0
            }
        };
        CardSize {
            width: side(self.width),
            height: side(self.height),
        }
    }
}

/// Percent-encodes every byte of `value` outside the URL's unreserved characters.
pub(crate) fn encode(value: &str) -> String {
    value
        .bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
                char::from(b).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_target_round_trips_in_json() {
        let targets = [
            (
                MenuTarget::Tile { id: InstanceId(3) },
                r#"{"kind":"tile","id":3}"#,
            ),
            (
                MenuTarget::DockApp {
                    key: AppKey(r"exe:c:\windows\explorer.exe".into()),
                    monitor: Some(MonitorId(r"\\?\DISPLAY#A".into())),
                },
                r#"{"kind":"dockApp","key":"exe:c:\\windows\\explorer.exe","monitor":"\\\\?\\DISPLAY#A"}"#,
            ),
            (
                MenuTarget::DockApp {
                    key: AppKey("k".into()),
                    monitor: None,
                },
                r#"{"kind":"dockApp","key":"k","monitor":null}"#,
            ),
            (MenuTarget::DockBackground, r#"{"kind":"dockBackground"}"#),
        ];
        for (target, json) in targets {
            assert_eq!(serde_json::to_string(&target).unwrap(), json);
            assert_eq!(serde_json::from_str::<MenuTarget>(json).unwrap(), target);
        }
    }

    #[test]
    fn a_dock_app_without_a_monitor_has_none() {
        let target: MenuTarget = serde_json::from_str(r#"{"kind":"dockApp","key":"k"}"#).unwrap();
        assert_eq!(
            target,
            MenuTarget::DockApp {
                key: AppKey("k".into()),
                monitor: None
            }
        );
    }

    #[test]
    fn the_query_encodes_the_app_key_and_the_monitor() {
        let key = AppKey(r"aumid:Microsoft.WindowsTerminal_8wekyb3d8bbwe!App é".into());
        assert_eq!(
            MenuTarget::DockApp { key, monitor: None }.query(),
            "kind=dockApp&key=aumid%3AMicrosoft.WindowsTerminal_8wekyb3d8bbwe%21App%20%C3%A9"
        );
        assert_eq!(
            MenuTarget::DockApp {
                key: AppKey("k".into()),
                monitor: Some(MonitorId(r"\\?\DISPLAY#A".into())),
            }
            .query(),
            "kind=dockApp&key=k&monitor=%5C%5C%3F%5CDISPLAY%23A"
        );
        assert_eq!(
            MenuTarget::Tile { id: InstanceId(7) }.query(),
            "kind=tile&id=7"
        );
        assert_eq!(MenuTarget::DockBackground.query(), "kind=dockBackground");
    }

    #[test]
    fn only_the_dock_menus_hang_above_the_cursor() {
        assert!(!MenuTarget::Tile { id: InstanceId(1) }.above_cursor());
        assert!(MenuTarget::DockBackground.above_cursor());
        assert!(MenuTarget::DockApp {
            key: AppKey("k".into()),
            monitor: None,
        }
        .above_cursor());
    }

    #[test]
    fn a_card_size_is_kept_sane() {
        let size = CardSize {
            width: f64::NAN,
            height: 1e9,
        };
        assert_eq!(
            size.clamped(),
            CardSize {
                width: 1.0,
                height: 4096.0
            }
        );
        let size = CardSize {
            width: 220.0,
            height: 0.0,
        };
        assert_eq!(
            size.clamped(),
            CardSize {
                width: 220.0,
                height: 1.0
            }
        );
    }
}
