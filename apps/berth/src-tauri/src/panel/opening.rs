//! What the panel window is open for: the latest target asked, on which bar and where,
//! and the window to give the foreground back to when it closes; when a request closes
//! it instead ([`toggles`], [`dismisses`]); what the bar is told for ← and → ([`Walk`]).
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
    /// Whether the first item takes the focus: a keyboard opening (Enter, Space, ↓, the
    /// ← → walk); otherwise the panel itself does.
    pub focus_first: bool,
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
    /// The pointer when it opened, in physical pixels on the screen; `None` for a keyboard
    /// or ← → walk opening.
    pub pointer: Option<(i32, i32)>,
    /// The window to give the foreground back to when it closes (see [`at_opening`]).
    pub give_back: Option<WindowHandle>,
    /// Number of this opening ([`PanelOpening::count`]).
    pub count: u32,
    /// Whether the first item takes the focus ([`PanelOpening::focus_first`]).
    pub focus_first: bool,
}

impl Open {
    /// What to tell the view about this opening.
    pub fn opening(&self) -> PanelOpening {
        PanelOpening {
            target: self.target.clone(),
            monitor: self.monitor.clone(),
            anchor_x: self.anchor_x,
            count: self.count,
            focus_first: self.focus_first,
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
    /// Opens the panel on `target`, hanging from the bar of `monitor` at `anchor_x`, the
    /// pointer at `pointer`, its first item focused when `focus_first`, replacing an
    /// opening in progress, and returns what to tell the view.
    ///
    /// A keyboard or ← → walk opening (`focus_first`) records no pointer: it may still rest
    /// on the previous button, and the card grows from its own anchor instead.
    ///
    /// `give_back` is [`at_opening`] for the window in front now. A replacement (the ← →
    /// walk between the bar's menus, a click on another bar button) keeps the window
    /// recorded by the first opening: the panel itself is in front by then.
    pub fn open(
        &mut self,
        monitor: MonitorId,
        target: PanelTarget,
        anchor_x: f64,
        pointer: Option<(i32, i32)>,
        focus_first: bool,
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
            pointer: pointer.filter(|_| !focus_first),
            give_back,
            count: self.count,
            focus_first,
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

/// Whether asking for `target` on the bar of `monitor` closes the panel instead: it is
/// the one `current`ly open there and already `shown`, so its pressed button was clicked
/// again. The bar's view sends a close for its pressed button itself; this covers a click
/// read against a snapshot that did not show the panel yet. Not shown yet, the panel is
/// drawn again.
pub fn toggles(
    current: Option<&Open>,
    monitor: &MonitorId,
    target: &PanelTarget,
    shown: bool,
) -> bool {
    shown && current.is_some_and(|open| open.monitor == *monitor && open.target == *target)
}

/// Whether a close the view asked for opening number `count` comes too late: another
/// opening is in progress by now, which it must not close. A close without a count (from a
/// bar) or with no opening in progress is never late: the latter still hands the
/// foreground on as its choice says.
pub fn outdated(current: Option<&Open>, count: Option<u32>) -> bool {
    matches!((current, count), (Some(open), Some(count)) if open.count != count)
}

/// What has the foreground, as the panel sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Front {
    /// The panel window.
    Panel,
    /// A bar window.
    Bar,
    /// Any other window, Berth's own included.
    Other,
}

/// Whether the panel closes because the foreground moved to `front` (`None`: no window
/// has it, for a moment): a `shown` panel closes when another window than itself or a
/// bar comes in front, unless a tray menu `held` it. A panel Windows refused the
/// foreground never loses it, so its own focus loss would never close it: this does.
pub fn dismisses(shown: bool, front: Option<Front>, held: bool) -> bool {
    shown && !held && front == Some(Front::Other)
}

/// Whether the shown panel closes when it loses the focus, `front` having the foreground
/// then: not when it went to a bar, nor back to the panel, nor while a tray menu `held`
/// it. A press in a bar's page activates the bar despite `WS_EX_NOACTIVATE` (measured on
/// the owner's machine, the bar editor's chips), and the bar's view decides itself whether
/// that press closes the panel (`useBarPanel`); closing here would take the bar editor
/// away under the pointer. With no window in front yet, it closes, as it always did.
pub fn focus_loss_closes(front: Option<Front>, held: bool) -> bool {
    !held && !matches!(front, Some(Front::Bar | Front::Panel))
}

/// What the bar under the panel is told when ← or → is pressed in it: it opens the
/// neighbouring menu itself, since only it knows where its buttons are.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Walk {
    /// The panel open when the arrow was pressed.
    pub target: PanelTarget,
    /// `1` for →, `-1` for ←.
    pub step: i8,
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
    use berth_core::layout::WidgetKind;

    const BAR: WindowHandle = WindowHandle(1);
    const PANEL: WindowHandle = WindowHandle(2);
    const APP: WindowHandle = WindowHandle(7);

    fn mid(id: &str) -> MonitorId {
        MonitorId(id.into())
    }

    #[test]
    fn each_opening_is_counted_and_sent_with_its_place() {
        let mut panels = Panels::default();
        let first = panels.open(
            mid("a"),
            PanelTarget::BerthMenu,
            12.0,
            None,
            false,
            Some(APP),
        );
        assert_eq!(
            first,
            PanelOpening {
                target: PanelTarget::BerthMenu,
                monitor: mid("a"),
                anchor_x: 12.0,
                count: 1,
                focus_first: false
            }
        );
        let second = panels.open(
            mid("a"),
            PanelTarget::BerthMenu,
            12.0,
            None,
            false,
            Some(APP),
        );
        assert_eq!(second.count, 2);
    }

    #[test]
    fn the_opening_reaches_the_view_in_camel_case() {
        let opening = PanelOpening {
            target: PanelTarget::AppMenu { index: 3 },
            monitor: mid("a"),
            anchor_x: 40.5,
            count: 4,
            focus_first: false,
        };
        assert_eq!(
            serde_json::to_string(&opening).unwrap(),
            r#"{"target":{"kind":"appMenu","index":3},"monitor":"a","anchorX":40.5,"count":4,"focusFirst":false}"#
        );
    }

    #[test]
    fn another_target_replaces_the_open_one_and_keeps_the_first_window() {
        // The ← → walk between the bar's menus: the panel itself is in front by then.
        let mut panels = Panels::default();
        panels.open(
            mid("a"),
            PanelTarget::BerthMenu,
            12.0,
            None,
            false,
            Some(APP),
        );
        panels.open(
            mid("a"),
            PanelTarget::AppMenu { index: 0 },
            60.0,
            Some((75, 20)),
            false,
            None,
        );
        let open = panels.current().expect("open");
        assert_eq!(open.target, PanelTarget::AppMenu { index: 0 });
        assert_eq!((open.anchor_x, open.pointer), (60.0, Some((75, 20))));
        assert_eq!(panels.close().map(|o| o.give_back), Some(Some(APP)));
    }

    #[test]
    fn a_keyboard_or_walk_opening_grows_from_its_own_anchor() {
        let mut panels = Panels::default();
        // A click on the bar: the card grows from the pointer.
        panels.open(
            mid("a"),
            PanelTarget::Help,
            60.0,
            Some((75, 20)),
            false,
            None,
        );
        assert_eq!(panels.current().map(|o| o.pointer), Some(Some((75, 20))));
        // ← → or ↓ while the pointer still rests on the previous button.
        panels.open(
            mid("a"),
            PanelTarget::WindowMenu,
            120.0,
            Some((75, 20)),
            true,
            None,
        );
        assert_eq!(panels.current().map(|o| o.pointer), Some(None));
    }

    #[test]
    fn closing_ends_the_opening_once() {
        let mut panels = Panels::default();
        panels.open(mid("b"), PanelTarget::Clock, 900.0, None, false, Some(APP));
        assert_eq!(panels.close().map(|o| o.monitor), Some(mid("b")));
        assert!(panels.current().is_none());
        assert!(panels.close().is_none());
        // A fresh opening forgets the window of the earlier one.
        panels.open(mid("b"), PanelTarget::Tray, 800.0, None, false, None);
        assert_eq!(panels.close().map(|o| o.give_back), Some(None));
    }

    #[test]
    fn the_latest_opening_is_shown_and_an_older_one_sent_again() {
        let mut panels = Panels::default();
        assert_eq!(panels.show(1), Show::Nothing);
        panels.open(mid("a"), PanelTarget::Help, 30.0, None, false, Some(APP));
        let latest = panels.open(mid("a"), PanelTarget::Tray, 700.0, None, false, None);
        assert_eq!(panels.show(1), Show::Resend(latest.clone()));
        match panels.show(2) {
            Show::At(open) => assert_eq!((open.target, open.anchor_x), (PanelTarget::Tray, 700.0)),
            other => panic!("expected At, got {other:?}"),
        }
        panels.close();
        assert_eq!(panels.show(2), Show::Nothing);
    }

    #[test]
    fn a_keyboard_opening_tells_the_view_to_focus_the_first_item() {
        let mut panels = Panels::default();
        let opening = panels.open(mid("a"), PanelTarget::Clock, 900.0, None, true, None);
        assert!(opening.focus_first);
        assert_eq!(
            serde_json::to_value(&opening).unwrap()["focusFirst"],
            serde_json::Value::Bool(true)
        );
        assert!(
            !panels
                .open(mid("a"), PanelTarget::Tray, 800.0, None, false, None)
                .focus_first
        );
    }

    #[test]
    fn the_shown_panel_asked_again_from_its_bar_closes() {
        let mut panels = Panels::default();
        assert!(!toggles(
            panels.current(),
            &mid("a"),
            &PanelTarget::Clock,
            true
        ));
        panels.open(mid("a"), PanelTarget::Clock, 900.0, None, false, Some(APP));
        let current = panels.current();
        assert!(toggles(current, &mid("a"), &PanelTarget::Clock, true));
        // Not shown yet (a second click while the view draws it): drawn again instead.
        assert!(!toggles(current, &mid("a"), &PanelTarget::Clock, false));
        // Another panel, or the same one from another bar, replaces it.
        assert!(!toggles(current, &mid("a"), &PanelTarget::Control, true));
        assert!(!toggles(current, &mid("b"), &PanelTarget::Clock, true));
        panels.open(
            mid("a"),
            PanelTarget::AppMenu { index: 0 },
            40.0,
            None,
            false,
            None,
        );
        assert!(!toggles(
            panels.current(),
            &mid("a"),
            &PanelTarget::AppMenu { index: 1 },
            true
        ));
    }

    #[test]
    fn a_bar_widget_menu_asked_again_closes_but_another_widget_replaces_it() {
        let music = PanelTarget::BarWidget {
            widget: WidgetKind::from_static("music"),
        };
        let mut panels = Panels::default();
        panels.open(mid("a"), music.clone(), 600.0, None, false, Some(APP));
        let current = panels.current();
        assert!(toggles(current, &mid("a"), &music, true));
        let system = PanelTarget::BarWidget {
            widget: WidgetKind::from_static("system"),
        };
        assert!(!toggles(current, &mid("a"), &system, true));
        assert!(!toggles(current, &mid("a"), &PanelTarget::BarEdit, true));
    }

    #[test]
    fn a_close_for_an_older_opening_leaves_the_newer_one_open() {
        let mut panels = Panels::default();
        assert!(!outdated(panels.current(), Some(1)));
        let first = panels.open(
            mid("a"),
            PanelTarget::AppMenu { index: 0 },
            40.0,
            None,
            false,
            None,
        );
        assert!(!outdated(panels.current(), Some(first.count)));
        let second = panels.open(mid("a"), PanelTarget::Clock, 900.0, None, false, None);
        // The stale menu's close, sent before the clock's opening reached the view.
        assert!(outdated(panels.current(), Some(first.count)));
        assert!(!outdated(panels.current(), Some(second.count)));
        // A bar's close names no opening: it closes whatever is open.
        assert!(!outdated(panels.current(), None));
        panels.close();
        assert!(!outdated(panels.current(), Some(first.count)));
    }

    #[test]
    fn losing_the_focus_to_a_bar_keeps_the_panel() {
        use Front::{Bar, Other, Panel};
        // A press in a bar's page activates it despite WS_EX_NOACTIVATE (measured on the
        // bench: the bar editor's chips took the foreground and the drawer closed under
        // the pointer). The bar's view decides whether its press closes the panel.
        assert!(!focus_loss_closes(Some(Bar), false));
        assert!(!focus_loss_closes(Some(Panel), false));
        // Another window, or none settled yet: the panel closes, as before.
        assert!(focus_loss_closes(Some(Other), false));
        assert!(focus_loss_closes(None, false));
        // An application's menu opened from the tray list holds it.
        assert!(!focus_loss_closes(Some(Other), true));
    }

    #[test]
    fn the_shown_panel_closes_when_another_window_takes_the_foreground() {
        use Front::{Bar, Other, Panel};
        // The panel itself, or a bar (no-activate, but checked all the same), keeps it.
        assert!(!dismisses(true, Some(Panel), false));
        assert!(!dismisses(true, Some(Bar), false));
        // Windows refused the panel the foreground: the next window the user goes to closes it.
        assert!(dismisses(true, Some(Other), false));
        // An application's menu opened from the tray list holds it.
        assert!(!dismisses(true, Some(Other), true));
        // Hidden or not shown yet, or no window in front for a moment: nothing to close.
        assert!(!dismisses(false, Some(Other), false));
        assert!(!dismisses(true, None, false));
    }

    #[test]
    fn a_walk_reaches_the_bar_with_the_open_target_and_its_step() {
        let walk = Walk {
            target: PanelTarget::Help,
            step: -1,
        };
        assert_eq!(
            serde_json::to_string(&walk).unwrap(),
            r#"{"target":{"kind":"help"},"step":-1}"#
        );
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
