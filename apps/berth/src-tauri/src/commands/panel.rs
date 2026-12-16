//! Commands of the bar's panel window: open it on a panel from a bar button, show it once
//! its view has drawn the panel, close it.

use berth_core::bar::PanelTarget;
use berth_core::layout::MonitorId;
use serde::Deserialize;
use tauri::AppHandle;

use crate::bar::Choice;
use crate::menu::CardSize;
use crate::panel;

/// Opens the panel window on `target`, under the bar of `monitor`, its card's left edge
/// `anchor_x` logical pixels from the bar's left edge; it replaces the panel open. A
/// hidden bar, or a monitor without one, opens nothing. An anchor that is not a number
/// counts as the bar's left edge.
#[tauri::command]
pub async fn open_panel(app: AppHandle, monitor: MonitorId, target: PanelTarget, anchor_x: f64) {
    let anchor_x = if anchor_x.is_finite() {
        anchor_x.clamp(0.0, 16384.0)
    } else {
        0.0
    };
    panel::later(&app, move |app| panel::open(app, monitor, target, anchor_x));
}

/// Fits the panel window to `size` (logical pixels) under its bar's strip, shows and
/// focuses it; its view calls this once it has drawn opening number `count`. An outdated
/// `count` gets the latest opening sent again instead.
#[tauri::command]
pub async fn show_panel(app: AppHandle, count: u32, size: CardSize) {
    panel::later(&app, move |app| panel::show(app, count, size));
}

/// Why the view closes the panel. A menu action and a window picked in « Fenêtre » close
/// it through `app_action` and `app_activate`, which know their target.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PanelClose {
    /// Escape, a press outside, a choice handled elsewhere: the foreground goes back to
    /// the window in front at the opening.
    Dismiss,
    /// A Windows Settings page is opening and must come forward: nothing is handed back.
    Page,
}

impl From<PanelClose> for Choice {
    fn from(close: PanelClose) -> Choice {
        match close {
            PanelClose::Dismiss => Choice::Dismiss,
            PanelClose::Page => Choice::Page,
        }
    }
}

/// Closes the panel window for `choice`.
#[tauri::command]
pub async fn close_panel(app: AppHandle, choice: PanelClose) {
    panel::later(&app, move |app| {
        panel::close(app, choice.into());
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_view_closes_a_panel_dismissed_or_for_a_page() {
        let parse = |json: &str| serde_json::from_str::<PanelClose>(json).ok();
        assert_eq!(parse(r#""dismiss""#), Some(PanelClose::Dismiss));
        assert_eq!(parse(r#""page""#), Some(PanelClose::Page));
        assert_eq!(parse(r#""activate""#), None);
        assert_eq!(Choice::from(PanelClose::Dismiss), Choice::Dismiss);
        assert_eq!(Choice::from(PanelClose::Page), Choice::Page);
    }
}
