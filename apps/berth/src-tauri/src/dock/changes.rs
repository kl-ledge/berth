//! What [`super::sync_docks`] must do to go from the placements it applied last to new
//! ones: which dock windows close, and what each remaining one does.
//!
//! Pure: it compares two placements and touches no window, so it is tested without
//! Windows.

use berth_core::core::DockPlacement;
use berth_core::layout::{MonitorId, Rect};

/// One step that brings the dock window in line with a placement. None of them reserves
/// a strip: the dock is no app bar (ADR 0011).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DockChange {
    /// Open the dock window.
    Create,
    /// Move the window to this rectangle, in physical pixels.
    Place(Rect),
    /// Show the hidden dock where it stands.
    Show,
    /// Hide the dock: a fullscreen window covers its screen, or the window in front is
    /// maximized there and the pointer has not revealed the dock.
    Hide,
}

/// The monitors among `previous`, those whose dock window is open, that `now` gives no
/// dock: a monitor gone, or the setting back to the primary screen alone.
pub fn closed(previous: &[MonitorId], now: &[DockPlacement]) -> Vec<MonitorId> {
    previous
        .iter()
        .filter(|monitor| !now.iter().any(|p| &p.monitor == *monitor))
        .cloned()
        .collect()
}

/// The changes of one dock window from `previous`, the placement applied last (`None` before the window
/// exists), to `now`.
///
/// The window stays on `hover_rect` at rest and while the pointer is on the shell, so
/// its top edge never moves. Clicks in the margin above the shell pass through the
/// window instead. A new window is placed before it is shown, so it never appears at
/// its default position.
pub fn dock_changes(previous: Option<&DockPlacement>, now: &DockPlacement) -> Vec<DockChange> {
    let target = |p: &DockPlacement| p.hover_rect;
    let Some(old) = previous else {
        let mut changes = vec![DockChange::Create, DockChange::Place(target(now))];
        if now.visible {
            changes.push(DockChange::Show);
        }
        return changes;
    };
    let mut changes = Vec::new();
    if target(old) != target(now) {
        changes.push(DockChange::Place(target(now)));
    }
    match (old.visible, now.visible) {
        (false, true) => changes.push(DockChange::Show),
        (true, false) => changes.push(DockChange::Hide),
        _ => {}
    }
    changes
}

#[cfg(test)]
mod tests {
    use berth_core::bar::{Observation, WindowId};
    use berth_core::core::Core;
    use berth_core::layout::MonitorInfo;
    use berth_core::settings::Settings;

    use super::*;

    fn r(x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect { x, y, w, h }
    }

    /// The bench's primary screen at 125 %: an 85 px strip, a window 304 px wide.
    fn placement(width: i32, visible: bool) -> DockPlacement {
        let x = (3840 - width) / 2;
        DockPlacement {
            monitor: MonitorId("a".into()),
            reserve: r(0, 2075, 3840, 85),
            rect: r(x, 2075, width, 85),
            hover_rect: r(x, 1995, width, 165),
            visible,
        }
    }

    #[test]
    fn no_reserve_change_is_ever_made() {
        let now = placement(304, true);
        assert_eq!(
            dock_changes(None, &now),
            [
                DockChange::Create,
                DockChange::Place(now.hover_rect),
                DockChange::Show,
            ]
        );
        let hidden = placement(304, false);
        assert_eq!(
            dock_changes(None, &hidden),
            [DockChange::Create, DockChange::Place(hidden.hover_rect)]
        );
        // A taller strip only moves the window: nothing is asked of the system.
        let taller = DockPlacement {
            reserve: r(0, 2060, 3840, 100),
            rect: r(1768, 2060, 304, 100),
            hover_rect: r(1768, 1980, 304, 180),
            ..now.clone()
        };
        assert_eq!(
            dock_changes(Some(&now), &taller),
            [DockChange::Place(taller.hover_rect)]
        );
    }

    #[test]
    fn unchanged_or_wider_dock() {
        let before = placement(304, true);
        assert_eq!(dock_changes(Some(&before), &before), []);
        let wider = placement(400, true);
        assert_eq!(
            dock_changes(Some(&before), &wider),
            [DockChange::Place(wider.hover_rect)]
        );
        assert_eq!(
            dock_changes(Some(&placement(304, false)), &wider),
            [DockChange::Place(wider.hover_rect), DockChange::Show]
        );
    }

    #[test]
    fn only_the_monitors_left_without_a_dock_close() {
        let on = |m: &str| DockPlacement {
            monitor: MonitorId(m.into()),
            ..placement(304, true)
        };
        let open = [MonitorId("a".into()), MonitorId("b".into())];
        assert_eq!(closed(&open, &[on("a"), on("b")]), []);
        assert_eq!(closed(&open, &[on("a")]), [MonitorId("b".into())]);
        assert_eq!(closed(&open, &[on("b"), on("c")]), [MonitorId("a".into())]);
        assert_eq!(closed(&[], &[on("a")]), []);
    }

    #[test]
    fn hidden_for_a_maximized_window_then_shown_when_revealed() {
        let screen = r(0, 0, 3840, 2160);
        let monitor = MonitorInfo {
            id: MonitorId("a".into()),
            bounds: screen,
            work: r(0, 40, 3840, 2120),
            dpi_scale: 1.25,
            primary: true,
        };
        let mut core = Core::new(Settings::default(), vec![monitor], "0");
        let shown = core.dock_layouts().remove(0);
        core.observe_window(Observation {
            window: WindowId(7),
            covers: None,
            maximized_on: Some(MonitorId("a".into())),
        });
        let hidden = core.dock_layouts().remove(0);
        assert_eq!(dock_changes(Some(&shown), &hidden), [DockChange::Hide]);
        assert!(core.set_dock_revealed(&MonitorId("a".into()), true));
        let revealed = core.dock_layouts().remove(0);
        assert_eq!(dock_changes(Some(&hidden), &revealed), [DockChange::Show]);
    }
}
