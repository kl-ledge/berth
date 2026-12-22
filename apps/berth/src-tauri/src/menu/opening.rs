//! What the menu is open for: the latest requested target, the cursor it was asked at, and
//! the window that had the foreground before the menu took it.
//!
//! Pure bookkeeping, tested without windows; `menu` reads its decisions and applies them.

use berth_shell::WindowHandle;

use super::target::MenuTarget;

/// A cursor position in physical pixels.
pub type Point = (i32, i32);

/// What to do when the view says it has drawn a target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Show {
    /// The target is the latest opening, asked at this cursor: place the window there,
    /// show it, focus it.
    At(Point),
    /// The view drew an older target (it missed an event): send it the latest one again.
    Resend(MenuTarget),
    /// No menu is being opened (closed meanwhile, or a stray call): do nothing.
    Nothing,
}

/// The menu's current opening, if any.
#[derive(Debug, Default)]
pub struct Opening {
    pending: Option<(MenuTarget, Point)>,
    previous: Option<WindowHandle>,
}

impl Opening {
    /// Opens the menu on `target` asked at `cursor`, replacing any opening in progress.
    /// `foreground` is the window in front and whether it is one of Berth's.
    ///
    /// A foreign window in front is the one to give the foreground back to. A Berth window
    /// in front (the shown menu itself, on a reopen) keeps the window recorded so far, and
    /// is never recorded: handing the foreground to a tile or the menu makes no sense.
    pub fn open(
        &mut self,
        target: MenuTarget,
        cursor: Point,
        foreground: Option<(WindowHandle, bool)>,
    ) {
        self.pending = Some((target, cursor));
        if let Some((window, false)) = foreground {
            self.previous = Some(window);
        }
    }

    /// Answers a view that has drawn `drawn`.
    pub fn show(&self, drawn: &MenuTarget) -> Show {
        match &self.pending {
            Some((target, cursor)) if target == drawn => Show::At(*cursor),
            Some((target, _)) => Show::Resend(target.clone()),
            None => Show::Nothing,
        }
    }

    /// Whether a tile's menu is being opened or is open: the size pill stays away meanwhile.
    pub fn on_tile(&self) -> bool {
        matches!(&self.pending, Some((MenuTarget::Tile { .. }, _)))
    }

    /// Ends the opening by a choice in the menu (or Escape, or a press on a tile); returns
    /// the window to hand the foreground back to. Only while `menu_in_front`: a window
    /// that took the foreground meanwhile (the settings opened by « Réglages… ») keeps it.
    pub fn close(&mut self, menu_in_front: bool) -> Option<WindowHandle> {
        self.pending = None;
        self.previous.take().filter(|_| menu_in_front)
    }

    /// The menu lost the focus to a Berth window (`to_own`) or to another one; returns
    /// whether the menu must hide.
    ///
    /// A right-click makes the tile's webview the foreground before the menu reopens on
    /// it, and every Berth window that takes the focus is followed by `open` or `close`:
    /// the opening stands. Another window ends it, and keeps the foreground.
    pub fn lost_focus(&mut self, to_own: bool) -> bool {
        if to_own {
            return false;
        }
        self.pending = None;
        self.previous = None;
        true
    }

    /// The foreground went to a Berth window (`own`) or to another one; returns whether
    /// the menu must hide.
    ///
    /// Covers what [`Opening::lost_focus`] cannot see: once a tile took the focus from the
    /// menu, a click on the desktop or another program changes the foreground without
    /// touching the menu. That window keeps the foreground; nothing is handed back.
    pub fn foreground_changed(&mut self, own: bool) -> bool {
        if own || self.pending.is_none() {
            return false;
        }
        self.pending = None;
        self.previous = None;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use berth_core::layout::InstanceId;

    const A: Point = (10, 20);
    const B: Point = (500, 600);
    fn tile(id: u32) -> MenuTarget {
        MenuTarget::Tile { id: InstanceId(id) }
    }

    const BROWSER: WindowHandle = WindowHandle(0x100);
    const TILE_WINDOW: WindowHandle = WindowHandle(0x200);

    #[test]
    fn the_latest_opening_is_shown_at_its_place() {
        let mut o = Opening::default();
        o.open(tile(1), A, Some((BROWSER, false)));
        assert_eq!(o.show(&tile(1)), Show::At(A));
    }

    #[test]
    fn an_older_tile_drawn_gets_the_latest_id_again() {
        let mut o = Opening::default();
        o.open(tile(1), A, Some((BROWSER, false)));
        o.open(tile(2), B, None);
        assert_eq!(o.show(&tile(1)), Show::Resend(tile(2)));
        assert_eq!(o.show(&tile(2)), Show::At(B));
    }

    #[test]
    fn a_dock_opening_after_a_tile_one_resends_the_dock_target() {
        let dock = MenuTarget::DockApp {
            key: berth_core::dock::AppKey("exe:notepad".into()),
            monitor: None,
        };
        let mut o = Opening::default();
        o.open(tile(1), A, Some((BROWSER, false)));
        o.open(dock.clone(), B, None);
        assert_eq!(o.show(&tile(1)), Show::Resend(dock.clone()));
        assert_eq!(
            o.show(&MenuTarget::DockBackground),
            Show::Resend(dock.clone())
        );
        assert_eq!(o.show(&dock), Show::At(B));
    }

    #[test]
    fn the_same_app_on_another_screen_s_dock_is_another_target() {
        let on = |monitor: &str| MenuTarget::DockApp {
            key: berth_core::dock::AppKey("exe:notepad".into()),
            monitor: Some(berth_core::layout::MonitorId(monitor.into())),
        };
        let mut o = Opening::default();
        o.open(on("a"), A, None);
        o.open(on("b"), B, None);
        assert_eq!(o.show(&on("a")), Show::Resend(on("b")));
        assert_eq!(o.show(&on("b")), Show::At(B));
    }

    #[test]
    fn nothing_is_shown_without_an_opening_or_after_it_ended() {
        let mut o = Opening::default();
        assert_eq!(o.show(&tile(1)), Show::Nothing);
        o.open(tile(1), A, None);
        o.close(true);
        assert_eq!(o.show(&tile(1)), Show::Nothing);
        o.open(tile(1), A, None);
        assert!(o.lost_focus(false));
        assert_eq!(o.show(&tile(1)), Show::Nothing);
    }

    #[test]
    fn a_tile_menu_holds_the_tiles_until_its_opening_ends() {
        let mut o = Opening::default();
        assert!(!o.on_tile());
        o.open(tile(1), A, None);
        assert!(o.on_tile());
        o.close(true);
        assert!(!o.on_tile());
        o.open(tile(1), A, None);
        assert!(o.lost_focus(false));
        assert!(!o.on_tile());
        o.open(MenuTarget::DockBackground, A, None);
        assert!(!o.on_tile());
    }

    #[test]
    fn closing_hands_the_foreground_back_once() {
        let mut o = Opening::default();
        o.open(tile(1), A, Some((BROWSER, false)));
        assert_eq!(o.close(true), Some(BROWSER));
        assert_eq!(o.close(true), None);
    }

    #[test]
    fn reopening_from_the_shown_menu_keeps_the_first_window() {
        let mut o = Opening::default();
        o.open(tile(1), A, Some((BROWSER, false)));
        // The menu itself is in front now: it is one of ours.
        o.open(tile(2), B, Some((WindowHandle(0x300), true)));
        assert_eq!(o.close(true), Some(BROWSER));
    }

    #[test]
    fn a_berth_window_in_front_is_never_handed_the_foreground() {
        let mut o = Opening::default();
        o.open(tile(1), A, Some((TILE_WINDOW, true)));
        assert_eq!(o.close(true), None);
    }

    #[test]
    fn losing_the_focus_restores_nothing() {
        let mut o = Opening::default();
        o.open(tile(1), A, Some((BROWSER, false)));
        assert!(o.lost_focus(false));
        assert_eq!(o.close(true), None);
    }

    #[test]
    fn a_fresh_opening_forgets_a_window_from_an_earlier_one() {
        let mut o = Opening::default();
        o.open(tile(1), A, Some((BROWSER, false)));
        assert!(o.lost_focus(false));
        o.open(tile(2), B, Some((TILE_WINDOW, true)));
        assert_eq!(o.close(true), None);
    }

    #[test]
    fn a_tile_taking_the_focus_on_a_right_click_keeps_the_opening() {
        // A right-click makes the tile's webview the foreground; the menu then reopens on it.
        let mut o = Opening::default();
        o.open(tile(1), A, Some((BROWSER, false)));
        assert!(!o.lost_focus(true));
        o.open(tile(2), B, Some((TILE_WINDOW, true)));
        assert_eq!(o.show(&tile(2)), Show::At(B));
        assert_eq!(o.close(true), Some(BROWSER));
    }

    #[test]
    fn closing_while_another_window_is_in_front_hands_nothing_back() {
        // « Réglages… » can open the settings window before the menu closes: it keeps the focus.
        let mut o = Opening::default();
        o.open(tile(1), A, Some((BROWSER, false)));
        assert_eq!(o.close(false), None);
        assert_eq!(o.show(&tile(1)), Show::Nothing);
        assert_eq!(o.close(true), None);
    }

    #[test]
    fn a_press_on_a_tile_that_took_the_focus_ends_the_opening() {
        // Signal 1: the tile view sends close_menu on a left press; the tile is in front.
        let mut o = Opening::default();
        o.open(tile(1), A, Some((BROWSER, false)));
        assert!(!o.lost_focus(true));
        assert_eq!(o.close(false), None);
        assert_eq!(o.show(&tile(1)), Show::Nothing);
    }

    #[test]
    fn another_program_in_front_ends_the_opening_without_handing_back() {
        // Signal 2: the focus went to a tile first, then the user clicked the desktop.
        let mut o = Opening::default();
        o.open(tile(1), A, Some((BROWSER, false)));
        assert!(!o.lost_focus(true));
        assert!(o.foreground_changed(false));
        assert_eq!(o.show(&tile(1)), Show::Nothing);
        assert_eq!(o.close(true), None);
    }

    #[test]
    fn a_berth_window_in_front_keeps_the_opening() {
        let mut o = Opening::default();
        o.open(tile(1), A, Some((BROWSER, false)));
        assert!(!o.foreground_changed(true));
        assert_eq!(o.show(&tile(1)), Show::At(A));
    }

    #[test]
    fn without_an_opening_a_foreground_change_hides_nothing() {
        let mut o = Opening::default();
        assert!(!o.foreground_changed(false));
    }
}
