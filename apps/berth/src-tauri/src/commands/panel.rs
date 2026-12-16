//! Commands of the bar's panel window: open it on a panel from a bar button, show it once
//! its view has drawn the panel, close it, walk to the neighbouring menu.

use berth_core::bar::PanelTarget;
use berth_core::layout::MonitorId;
use serde::Deserialize;
use tauri::AppHandle;

use crate::bar::Choice;
use crate::menu::CardSize;
use crate::panel;

/// Opens the panel window on `target`, under the bar of `monitor`, its card's left edge
/// `anchor_x` logical pixels from the bar's left edge, its first item focused when
/// `focus_first` (a keyboard opening); it replaces the panel open, and the same panel,
/// shown, closes. A hidden bar, or a monitor without one, opens nothing. An anchor that
/// is not a number counts as the bar's left edge.
#[tauri::command]
pub async fn open_panel(
    app: AppHandle,
    monitor: MonitorId,
    target: PanelTarget,
    anchor_x: f64,
    focus_first: bool,
) {
    let anchor_x = if anchor_x.is_finite() {
        anchor_x.clamp(0.0, 16384.0)
    } else {
        0.0
    };
    panel::later(&app, move |app| {
        panel::open(app, monitor, target, anchor_x, focus_first);
    });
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

/// Closes the panel window for `choice`. With `count` (the panel view's opening), only
/// while that opening is still the one in progress: a late close never takes a newer one.
#[tauri::command]
pub async fn close_panel(app: AppHandle, choice: PanelClose, count: Option<u32>) {
    panel::later(&app, move |app| {
        panel::close_from(app, choice.into(), count);
    });
}

/// Asks the bar under the open panel to open its menu before (`step` < 0) or after
/// (`step` > 0) the open one: ← and → in a menu. A step of 0 does nothing.
#[tauri::command]
pub async fn walk_panel(app: AppHandle, step: i8) {
    if let Some(step) = walk_step(step) {
        panel::later(&app, move |app| panel::walk(app, step));
    }
}

/// One menu either way, whatever the size of `step`; `None` for 0.
fn walk_step(step: i8) -> Option<i8> {
    (step != 0).then_some(step.signum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_walk_moves_one_menu_either_way_or_not_at_all() {
        assert_eq!(walk_step(1), Some(1));
        assert_eq!(walk_step(-1), Some(-1));
        assert_eq!(walk_step(5), Some(1));
        assert_eq!(walk_step(-128), Some(-1));
        assert_eq!(walk_step(0), None);
    }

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
