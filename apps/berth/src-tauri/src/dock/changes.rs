//! What [`super::sync_dock`] must do to go from the placement it applied last to a new
//! one, and which app bar windows the guard marker lists.
//!
//! Pure: it compares two placements and touches no window, so it is tested without
//! Windows.

use berth_core::core::DockPlacement;
use berth_core::layout::Rect;
use berth_shell::WindowHandle;

/// One step that brings the dock window in line with a placement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DockChange {
    /// Open the dock window and register it as an app bar on the bottom edge.
    Create,
    /// Ask the system for a new reserved strip, in physical pixels.
    Reserve(Rect),
    /// Move the window to this rectangle, in physical pixels.
    Place(Rect),
    /// Show the hidden dock, then place it on this rectangle again (`AppBar::place`, which
    /// also pins its origin there).
    Show(Rect),
    /// Hide the dock; its reservation stays, so windows do not jump under it and back.
    Hide,
}

/// The changes from `previous`, the placement applied last (`None` before the window
/// exists), to `now`.
///
/// The window stays on `hover_rect` at rest and while the pointer is on the shell, so
/// its top edge never moves. Clicks in the margin above the shell pass through the
/// window instead.
///
/// The strip is reserved again only when it differs from the one asked last: reserving
/// changes the work area, which reports a display change, which syncs the dock again
/// (Review Focus 2). A wider or narrower dock only moves its window.
///
/// [`DockChange::Show`] places the window again once shown, as the bars do (`show_at`):
/// Explorer moves an app bar window that is shown after being placed on its strip to just
/// above its own reservation (lot 3 bench, `probe --appbar bottom 85`: placed at y 2075,
/// shown, found at y 1990). The [`DockChange::Place`] before the show stays: a new window
/// never appears at its default position, and that place pins the window's origin, so
/// the app bar subclass already undoes Explorer's lift during the show.
pub fn dock_changes(previous: Option<&DockPlacement>, now: &DockPlacement) -> Vec<DockChange> {
    let target = |p: &DockPlacement| p.hover_rect;
    let Some(old) = previous else {
        let mut changes = vec![
            DockChange::Create,
            DockChange::Reserve(now.reserve),
            DockChange::Place(target(now)),
        ];
        if now.visible {
            changes.push(DockChange::Show(target(now)));
        }
        return changes;
    };
    let mut changes = Vec::new();
    if old.reserve != now.reserve {
        changes.push(DockChange::Reserve(now.reserve));
    }
    if target(old) != target(now) {
        changes.push(DockChange::Place(target(now)));
    }
    match (old.visible, now.visible) {
        (false, true) => changes.push(DockChange::Show(target(now))),
        (true, false) => changes.push(DockChange::Hide),
        _ => {}
    }
    changes
}

/// The raw handles the guard marker must unregister: the bars, then the dock.
pub fn marker_windows(mut bars: Vec<isize>, dock: Option<WindowHandle>) -> Vec<isize> {
    bars.extend(dock.map(|dock| dock.0));
    bars
}

#[cfg(test)]
mod tests {
    use berth_core::layout::MonitorId;
    use berth_shell::RestoreAction;

    use super::*;
    use crate::taskbar::marker_actions;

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
    fn first_sync_creates_reserves_places_and_shows() {
        let now = placement(304, true);
        assert_eq!(
            dock_changes(None, &now),
            [
                DockChange::Create,
                DockChange::Reserve(now.reserve),
                DockChange::Place(now.hover_rect),
                DockChange::Show(now.hover_rect),
            ]
        );
        let hidden = placement(304, false);
        assert_eq!(
            dock_changes(None, &hidden),
            [
                DockChange::Create,
                DockChange::Reserve(hidden.reserve),
                DockChange::Place(hidden.hover_rect),
            ]
        );
    }

    #[test]
    fn reserve_only_when_the_band_changes() {
        let before = placement(304, true);
        assert_eq!(dock_changes(Some(&before), &before), []);
        let wider = placement(400, true);
        assert_eq!(
            dock_changes(Some(&before), &wider),
            [DockChange::Place(wider.hover_rect)]
        );
        let taller = DockPlacement {
            reserve: r(0, 2060, 3840, 100),
            rect: r(1768, 2060, 304, 100),
            hover_rect: r(1768, 1980, 304, 180),
            ..before.clone()
        };
        assert_eq!(
            dock_changes(Some(&before), &taller),
            [
                DockChange::Reserve(taller.reserve),
                DockChange::Place(taller.hover_rect)
            ]
        );
    }

    #[test]
    fn hidden_dock_keeps_its_reservation() {
        let shown = placement(304, true);
        let hidden = placement(304, false);
        assert_eq!(dock_changes(Some(&shown), &hidden), [DockChange::Hide]);
    }

    #[test]
    fn shown_dock_is_placed_again() {
        let hidden = placement(304, false);
        let shown = placement(304, true);
        assert_eq!(
            dock_changes(Some(&hidden), &shown),
            [DockChange::Show(shown.hover_rect)]
        );
        let wider = placement(400, true);
        assert_eq!(
            dock_changes(Some(&hidden), &wider),
            [
                DockChange::Place(wider.hover_rect),
                DockChange::Show(wider.hover_rect)
            ]
        );
    }

    #[test]
    fn dock_window_is_in_the_marker() {
        let windows = marker_windows(vec![0x10, 0x20], Some(WindowHandle(0x30)));
        assert_eq!(
            marker_actions(&windows, Some(false), false)[0],
            RestoreAction::RemoveAppBars {
                windows: vec![0x10, 0x20, 0x30]
            }
        );
        assert_eq!(marker_windows(vec![0x10], None), [0x10]);
    }
}
