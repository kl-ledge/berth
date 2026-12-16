//! What the panel window is open for: the latest target asked, on which bar and where,
//! and the window to give the foreground back to when it closes.
//!
//! Pure bookkeeping, tested without windows; `panel` reads it and applies it.

use berth_core::bar::PanelTarget;
use berth_core::layout::MonitorId;
use berth_shell::WindowHandle;
use serde::Serialize;

use crate::bar::give_back_at_opening;

/// What the panel view is told to draw, sent with each opening.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PanelOpening {
    /// What to draw.
    pub target: PanelTarget,
    /// The monitor of the bar it hangs from.
    pub monitor: MonitorId,
    /// The left edge of the card, in logical pixels from the bar's left edge.
    pub anchor_x: f64,
    /// Number of this opening: a view that drew an earlier one tells them apart, even for
    /// the same target.
    pub count: u32,
}

/// The panel's opening in progress.
#[derive(Debug, Clone, PartialEq)]
pub struct Open {
    /// The monitor of the bar it hangs from.
    pub monitor: MonitorId,
    /// What it shows.
    pub target: PanelTarget,
    /// The left edge of the card, in logical pixels from the bar's left edge.
    pub anchor_x: f64,
    /// The window to give the foreground back to when it closes (see [`at_opening`]).
    pub give_back: Option<WindowHandle>,
    /// Number of this opening ([`PanelOpening::count`]).
    pub count: u32,
}

impl Open {
    /// What to tell the view about this opening.
    pub fn opening(&self) -> PanelOpening {
        PanelOpening {
            target: self.target,
            monitor: self.monitor.clone(),
            anchor_x: self.anchor_x,
            count: self.count,
        }
    }
}

/// What to do when the view says it has drawn an opening.
#[derive(Debug, Clone, PartialEq)]
pub enum Show {
    /// It drew the latest one: place the window for it, show it, focus it.
    At(Open),
    /// It drew an older one (it missed an event): send it the latest again.
    Resend(PanelOpening),
    /// No panel is being opened (closed meanwhile, or a stray call): do nothing.
    Nothing,
}

/// The panel's openings: the one in progress, if any, and how many there were.
#[derive(Debug, Default)]
pub struct Panels {
    open: Option<Open>,
    count: u32,
}

impl Panels {
    /// Opens the panel on `target`, hanging from the bar of `monitor` at `anchor_x`,
    /// replacing an opening in progress, and returns what to tell the view.
    ///
    /// `give_back` is [`at_opening`] for the window in front now. A replacement (the ← →
    /// walk between the bar's menus, a click on another bar button) keeps the window
    /// recorded by the first opening: the panel itself is in front by then.
    pub fn open(
        &mut self,
        monitor: MonitorId,
        target: PanelTarget,
        anchor_x: f64,
        give_back: Option<WindowHandle>,
    ) -> PanelOpening {
        let give_back = match &self.open {
            Some(open) => open.give_back,
            None => give_back,
        };
        self.count = self.count.wrapping_add(1);
        let open = Open {
            monitor,
            target,
            anchor_x,
            give_back,
            count: self.count,
        };
        let opening = open.opening();
        self.open = Some(open);
        opening
    }

    /// Answers a view that has drawn opening number `count`.
    pub fn show(&self, count: u32) -> Show {
        match &self.open {
            Some(open) if open.count == count => Show::At(open.clone()),
            Some(open) => Show::Resend(open.opening()),
            None => Show::Nothing,
        }
    }

    /// The opening in progress.
    pub fn current(&self) -> Option<&Open> {
        self.open.as_ref()
    }

    /// Ends the opening in progress and returns it.
    pub fn close(&mut self) -> Option<Open> {
        self.open.take()
    }
}

/// The window to give the foreground back to when a panel opened now closes: the one in
/// front (`in_front`), unless it is the `bar` that opened it ([`give_back_at_opening`]) or
/// the `panel` window itself.
pub fn at_opening(
    in_front: Option<WindowHandle>,
    bar: WindowHandle,
    panel: Option<WindowHandle>,
) -> Option<WindowHandle> {
    give_back_at_opening(in_front.filter(|window| Some(*window) != panel), bar)
}

#[cfg(test)]
mod tests {
    use super::*;

    const BAR: WindowHandle = WindowHandle(1);
    const PANEL: WindowHandle = WindowHandle(2);
    const APP: WindowHandle = WindowHandle(7);

    fn mid(id: &str) -> MonitorId {
        MonitorId(id.into())
    }

    #[test]
    fn each_opening_is_counted_and_sent_with_its_place() {
        let mut panels = Panels::default();
        let first = panels.open(mid("a"), PanelTarget::BerthMenu, 12.0, Some(APP));
        assert_eq!(
            first,
            PanelOpening {
                target: PanelTarget::BerthMenu,
                monitor: mid("a"),
                anchor_x: 12.0,
                count: 1
            }
        );
        let second = panels.open(mid("a"), PanelTarget::BerthMenu, 12.0, Some(APP));
        assert_eq!(second.count, 2);
    }

    #[test]
    fn the_opening_reaches_the_view_in_camel_case() {
        let opening = PanelOpening {
            target: PanelTarget::AppMenu { index: 3 },
            monitor: mid("a"),
            anchor_x: 40.5,
            count: 4,
        };
        assert_eq!(
            serde_json::to_string(&opening).unwrap(),
            r#"{"target":{"kind":"appMenu","index":3},"monitor":"a","anchorX":40.5,"count":4}"#
        );
    }

    #[test]
    fn another_target_replaces_the_open_one_and_keeps_the_first_window() {
        // The ← → walk between the bar's menus: the panel itself is in front by then.
        let mut panels = Panels::default();
        panels.open(mid("a"), PanelTarget::BerthMenu, 12.0, Some(APP));
        panels.open(mid("a"), PanelTarget::AppMenu { index: 0 }, 60.0, None);
        let open = panels.current().expect("open");
        assert_eq!(open.target, PanelTarget::AppMenu { index: 0 });
        assert_eq!(open.anchor_x, 60.0);
        assert_eq!(panels.close().map(|o| o.give_back), Some(Some(APP)));
    }

    #[test]
    fn closing_ends_the_opening_once() {
        let mut panels = Panels::default();
        panels.open(mid("b"), PanelTarget::Clock, 900.0, Some(APP));
        assert_eq!(panels.close().map(|o| o.monitor), Some(mid("b")));
        assert!(panels.current().is_none());
        assert!(panels.close().is_none());
        // A fresh opening forgets the window of the earlier one.
        panels.open(mid("b"), PanelTarget::Tray, 800.0, None);
        assert_eq!(panels.close().map(|o| o.give_back), Some(None));
    }

    #[test]
    fn the_latest_opening_is_shown_and_an_older_one_sent_again() {
        let mut panels = Panels::default();
        assert_eq!(panels.show(1), Show::Nothing);
        panels.open(mid("a"), PanelTarget::Help, 30.0, Some(APP));
        let latest = panels.open(mid("a"), PanelTarget::Tray, 700.0, None);
        assert_eq!(panels.show(1), Show::Resend(latest.clone()));
        match panels.show(2) {
            Show::At(open) => assert_eq!((open.target, open.anchor_x), (PanelTarget::Tray, 700.0)),
            other => panic!("expected At, got {other:?}"),
        }
        panels.close();
        assert_eq!(panels.show(2), Show::Nothing);
    }

    #[test]
    fn neither_the_bar_nor_the_panel_gets_the_foreground_back() {
        assert_eq!(at_opening(Some(APP), BAR, Some(PANEL)), Some(APP));
        assert_eq!(at_opening(Some(BAR), BAR, Some(PANEL)), None);
        assert_eq!(at_opening(Some(PANEL), BAR, Some(PANEL)), None);
        assert_eq!(at_opening(Some(PANEL), BAR, None), Some(PANEL));
        assert_eq!(at_opening(None, BAR, Some(PANEL)), None);
    }
}
