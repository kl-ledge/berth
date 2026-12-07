//! What [`super::sync_bars`] must do to go from the bars it applied last to a new layout.
//!
//! Pure: it compares two lists of placements and touches no window, so it is tested
//! without Windows.

use berth_core::core::BarPlacement;
use berth_core::layout::{MonitorId, Rect};

/// One step that brings the bar windows in line with a layout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BarChange {
    /// Open a bar window for a new monitor, reserve its rectangle, and show it if visible.
    Create(BarPlacement),
    /// Close the bar of a monitor that is gone, which releases its reservation.
    Close(MonitorId),
    /// Ask the system for a new reserved rectangle.
    Reserve {
        /// The monitor of the bar.
        monitor: MonitorId,
        /// The rectangle to reserve, in physical pixels.
        rect: Rect,
    },
    /// Show a hidden bar.
    Show(MonitorId),
    /// Hide a bar; its reservation stays, so windows do not jump under it and back.
    Hide(MonitorId),
}

/// The changes from `previous`, the placements applied last, to `layout`: closings
/// first, then one entry per monitor of `layout` that differs.
///
/// A rectangle is reserved again only when it differs from the one asked last: each
/// reservation makes the system notify every other app bar, so asking again for the
/// same one on every sync would keep them busy (Review Focus 3).
pub fn bar_changes(previous: &[BarPlacement], layout: &[BarPlacement]) -> Vec<BarChange> {
    let mut changes: Vec<BarChange> = previous
        .iter()
        .filter(|old| !layout.iter().any(|new| new.monitor == old.monitor))
        .map(|old| BarChange::Close(old.monitor.clone()))
        .collect();
    for new in layout {
        let Some(old) = previous.iter().find(|old| old.monitor == new.monitor) else {
            changes.push(BarChange::Create(new.clone()));
            continue;
        };
        if old.rect != new.rect {
            changes.push(BarChange::Reserve {
                monitor: new.monitor.clone(),
                rect: new.rect,
            });
        }
        if old.visible != new.visible {
            let monitor = new.monitor.clone();
            changes.push(if new.visible {
                BarChange::Show(monitor)
            } else {
                BarChange::Hide(monitor)
            });
        }
    }
    changes
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bar(monitor: &str, h: i32, visible: bool) -> BarPlacement {
        let rect = Rect {
            x: 0,
            y: 0,
            w: 3840,
            h,
        };
        BarPlacement {
            monitor: MonitorId(monitor.into()),
            rect,
            open_rect: Rect { h: h + 600, ..rect },
            visible,
        }
    }

    fn m(id: &str) -> MonitorId {
        MonitorId(id.into())
    }

    #[test]
    fn appbar_is_set_only_when_the_rect_changes() {
        let layout = [bar("a", 40, true), bar("b", 48, true)];
        assert_eq!(bar_changes(&layout, &layout), []);
        let taller = [bar("a", 60, true), bar("b", 48, true)];
        assert_eq!(
            bar_changes(&layout, &taller),
            [BarChange::Reserve {
                monitor: m("a"),
                rect: taller[0].rect,
            }]
        );
    }

    #[test]
    fn new_monitor_creates_a_bar_and_removed_one_closes_it() {
        let before = [bar("a", 40, true), bar("b", 48, true)];
        let after = [bar("a", 40, true), bar("c", 40, true)];
        assert_eq!(
            bar_changes(&before, &after),
            [
                BarChange::Close(m("b")),
                BarChange::Create(bar("c", 40, true))
            ]
        );
        assert_eq!(
            bar_changes(&[], &before),
            [
                BarChange::Create(bar("a", 40, true)),
                BarChange::Create(bar("b", 48, true))
            ]
        );
    }

    #[test]
    fn hidden_bar_keeps_its_reservation() {
        let shown = [bar("a", 40, true)];
        let hidden = [bar("a", 40, false)];
        assert_eq!(bar_changes(&shown, &hidden), [BarChange::Hide(m("a"))]);
        assert_eq!(bar_changes(&hidden, &shown), [BarChange::Show(m("a"))]);
        assert_eq!(
            bar_changes(&[], &hidden),
            [BarChange::Create(bar("a", 40, false))]
        );
    }
}
