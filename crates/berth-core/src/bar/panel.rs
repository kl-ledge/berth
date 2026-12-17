//! Which panel of the top bar is open, and on which bar: what the bar buttons read to
//! show their pressed state. The panel window itself is the app's business.

use serde::{Deserialize, Serialize};

use crate::layout::{MonitorId, WidgetKind};

/// What a bar panel shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PanelTarget {
    /// The Berth menu.
    BerthMenu,
    /// One menu of the active application.
    AppMenu {
        /// Position of the menu in the application's menu row.
        index: usize,
    },
    /// The « Fenêtre » menu.
    WindowMenu,
    /// The « Aide » menu.
    Help,
    /// The notification area's list of hidden icons.
    Tray,
    /// The control center.
    Control,
    /// The clock's panel.
    Clock,
    /// The menu of one widget of the bar's middle.
    BarWidget {
        /// The widget's kind.
        widget: WidgetKind,
    },
    /// The drawer of « Modifier la barre… ».
    BarEdit,
}

/// The open bar panel, as the snapshot tells it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BarPanelView {
    /// The monitor of the bar the panel hangs from.
    pub monitor: MonitorId,
    /// What the panel shows.
    pub target: PanelTarget,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_panel_target_round_trips_in_json() {
        let targets = [
            (PanelTarget::BerthMenu, r#"{"kind":"berthMenu"}"#),
            (
                PanelTarget::AppMenu { index: 2 },
                r#"{"kind":"appMenu","index":2}"#,
            ),
            (PanelTarget::WindowMenu, r#"{"kind":"windowMenu"}"#),
            (PanelTarget::Help, r#"{"kind":"help"}"#),
            (PanelTarget::Tray, r#"{"kind":"tray"}"#),
            (PanelTarget::Control, r#"{"kind":"control"}"#),
            (PanelTarget::Clock, r#"{"kind":"clock"}"#),
            (
                PanelTarget::BarWidget {
                    widget: WidgetKind::from_static("music"),
                },
                r#"{"kind":"barWidget","widget":"music"}"#,
            ),
            (PanelTarget::BarEdit, r#"{"kind":"barEdit"}"#),
        ];
        for (target, json) in targets {
            assert_eq!(serde_json::to_string(&target).unwrap(), json);
            assert_eq!(serde_json::from_str::<PanelTarget>(json).unwrap(), target);
        }
    }

    #[test]
    fn the_open_panel_names_its_monitor_and_target() {
        let view = BarPanelView {
            monitor: MonitorId("a".into()),
            target: PanelTarget::Control,
        };
        assert_eq!(
            serde_json::to_string(&view).unwrap(),
            r#"{"monitor":"a","target":{"kind":"control"}}"#
        );
    }
}
