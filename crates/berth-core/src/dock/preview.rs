//! When the dock's window previews open and close.
//!
//! Pure: callers feed it the app under the pointer, where the pointer is and the time
//! (milliseconds from one monotonic clock), and act on the step it returns.

use super::AppKey;

/// How long the pointer rests on an app before its panel opens.
pub const PREVIEW_OPEN_MS: u64 = 400;
/// How long the pointer may be away from the icon and the panel before it closes.
pub const PREVIEW_LEAVE_MS: u64 = 250;

/// What the caller does next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PreviewStep {
    /// Nothing changes.
    Keep,
    /// Show the panel of this app (or move it there if one is open).
    Open(AppKey),
    /// Hide the panel.
    Close,
}

/// Decides when the panel opens and closes.
#[derive(Debug, Default)]
pub struct PreviewTracker {
    /// App whose panel is shown.
    open: Option<AppKey>,
    /// Eligible app under the pointer, as last reported.
    icon: Option<AppKey>,
    /// An app waiting for its panel, with the time it opens.
    pending: Option<(AppKey, u64)>,
    /// When the open panel closes if nothing changes.
    close_at: Option<u64>,
    on_panel: bool,
    blocked: bool,
}

impl PreviewTracker {
    /// The app under the pointer and its window count; `None` between icons.
    ///
    /// An app without a window counts as no icon.
    pub fn icon(&mut self, now: u64, app: Option<(AppKey, u32)>) -> PreviewStep {
        if self.blocked {
            return PreviewStep::Keep;
        }
        self.icon = app.filter(|(_, windows)| *windows >= 1).map(|(key, _)| key);
        self.settle(now)
    }

    /// Where the watch read the pointer.
    ///
    /// Off the shell the icon is forgotten, on the panel or not; on the shell it says
    /// nothing about the icon, the last [`icon`](Self::icon) call stands.
    pub fn cursor(&mut self, now: u64, on_shell: bool, on_panel: bool) -> PreviewStep {
        self.on_panel = on_panel;
        if !on_shell {
            self.icon = None;
        }
        self.settle(now)
    }

    /// Opens or closes what is due at `now`.
    pub fn tick(&mut self, now: u64) -> PreviewStep {
        if let Some((key, due)) = self.pending.clone() {
            if due <= now {
                self.pending = None;
                self.open = Some(key.clone());
                return PreviewStep::Open(key);
            }
        }
        if self.close_at.is_some_and(|due| due <= now) {
            return self.close();
        }
        PreviewStep::Keep
    }

    /// Closes at once; the same icon opens again only after a new `icon` call.
    pub fn dismiss(&mut self) -> PreviewStep {
        self.icon = None;
        self.close()
    }

    /// While a dock menu is open: closes, then ignores every icon.
    pub fn block(&mut self, on: bool) -> PreviewStep {
        self.blocked = on;
        if on {
            self.dismiss()
        } else {
            PreviewStep::Keep
        }
    }

    /// When `tick` must be called next.
    pub fn deadline(&self) -> Option<u64> {
        let open = self.pending.as_ref().map(|(_, due)| *due);
        match (open, self.close_at) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }
    }

    /// App whose panel is shown.
    pub fn open_key(&self) -> Option<&AppKey> {
        self.open.as_ref()
    }

    fn close(&mut self) -> PreviewStep {
        self.pending = None;
        self.close_at = None;
        self.on_panel = false;
        if self.open.take().is_some() {
            PreviewStep::Close
        } else {
            PreviewStep::Keep
        }
    }

    /// Brings the waits in line with where the pointer is.
    fn settle(&mut self, now: u64) -> PreviewStep {
        if self.open.is_none() {
            self.close_at = None;
            match &self.icon {
                Some(key) if self.pending.as_ref().map(|(p, _)| p) != Some(key) => {
                    self.pending = Some((key.clone(), now + PREVIEW_OPEN_MS));
                }
                Some(_) => {}
                None => self.pending = None,
            }
            return PreviewStep::Keep;
        }
        self.pending = None;
        match &self.icon {
            Some(key) if self.open.as_ref() != Some(key) => {
                self.open = Some(key.clone());
                self.close_at = None;
                PreviewStep::Open(key.clone())
            }
            Some(_) => {
                self.close_at = None;
                PreviewStep::Keep
            }
            None if self.on_panel => {
                self.close_at = None;
                PreviewStep::Keep
            }
            None => {
                self.close_at.get_or_insert(now + PREVIEW_LEAVE_MS);
                PreviewStep::Keep
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::PreviewStep::{Close, Keep, Open};
    use super::*;

    fn key(name: &str) -> AppKey {
        AppKey(name.into())
    }

    fn a2() -> Option<(AppKey, u32)> {
        Some((key("a"), 2))
    }

    fn b(windows: u32) -> Option<(AppKey, u32)> {
        Some((key("b"), windows))
    }

    /// A tracker with the panel of `a` open at 400 ms, the pointer on its icon.
    fn open_on_a() -> PreviewTracker {
        let mut t = PreviewTracker::default();
        t.icon(0, a2());
        assert_eq!(t.tick(400), Open(key("a")));
        t
    }

    #[test]
    fn it_opens_after_400_ms_on_the_same_icon() {
        let mut t = PreviewTracker::default();
        assert_eq!(t.icon(0, a2()), Keep);
        assert_eq!(t.deadline(), Some(400));
        assert_eq!(t.tick(399), Keep);
        assert_eq!(t.tick(400), Open(key("a")));
        assert_eq!(t.deadline(), None);
        assert_eq!(t.open_key(), Some(&key("a")));
    }

    #[test]
    fn a_sweep_across_the_dock_opens_nothing() {
        let mut t = PreviewTracker::default();
        t.icon(0, a2());
        t.icon(300, b(2));
        assert_eq!(t.tick(400), Keep);
        t.cursor(600, false, false);
        assert_eq!(t.deadline(), None);
        assert_eq!(t.tick(1000), Keep);
    }

    #[test]
    fn the_same_icon_again_does_not_restart_the_wait() {
        let mut t = PreviewTracker::default();
        t.icon(0, a2());
        t.icon(300, a2());
        assert_eq!(t.deadline(), Some(400));
    }

    #[test]
    fn one_window_is_enough_and_none_never_opens() {
        let mut t = PreviewTracker::default();
        t.icon(0, b(0));
        assert_eq!(t.deadline(), None);
        t.icon(10, b(1));
        assert_eq!(t.tick(410), Open(key("b")));
    }

    #[test]
    fn an_open_panel_follows_to_another_app_at_once() {
        let mut t = open_on_a();
        assert_eq!(t.icon(500, b(2)), Open(key("b")));
        assert_eq!(t.open_key(), Some(&key("b")));
        assert_eq!(t.deadline(), None);
    }

    #[test]
    fn an_open_panel_over_an_app_without_window_closes_after_250_ms() {
        let mut t = open_on_a();
        assert_eq!(t.icon(500, b(0)), Keep);
        assert_eq!(t.tick(749), Keep);
        assert_eq!(t.tick(750), Close);
        assert_eq!(t.open_key(), None);
    }

    #[test]
    fn the_way_from_the_icon_to_the_panel_keeps_it_open() {
        let mut t = open_on_a();
        t.cursor(500, false, false);
        t.cursor(700, false, true);
        assert_eq!(t.deadline(), None);
        assert_eq!(t.tick(2000), Keep);
    }

    #[test]
    fn leaving_the_panel_closes_after_250_ms() {
        let mut t = open_on_a();
        t.cursor(600, false, true);
        t.cursor(1000, false, false);
        assert_eq!(t.tick(1249), Keep);
        assert_eq!(t.tick(1250), Close);
    }

    #[test]
    fn leaving_the_panel_for_the_shell_closes_after_250_ms() {
        let mut t = open_on_a();
        t.icon(450, None);
        t.cursor(600, false, true);
        t.cursor(1000, true, false);
        assert_eq!(t.deadline(), Some(1250));
    }

    #[test]
    fn moving_on_outside_does_not_put_the_close_off() {
        let mut t = open_on_a();
        t.cursor(500, false, false);
        t.cursor(700, false, false);
        assert_eq!(t.tick(749), Keep);
        assert_eq!(t.tick(750), Close);
    }

    #[test]
    fn coming_back_to_the_icon_cancels_the_close() {
        let mut t = open_on_a();
        t.cursor(500, false, false);
        assert_eq!(t.icon(600, a2()), Keep);
        assert_eq!(t.deadline(), None);
    }

    #[test]
    fn a_dismissed_panel_waits_for_a_new_icon() {
        let mut t = open_on_a();
        assert_eq!(t.dismiss(), Close);
        assert_eq!(t.dismiss(), Keep);
        t.cursor(500, true, false);
        assert_eq!(t.deadline(), None);
        t.icon(600, a2());
        assert_eq!(t.deadline(), Some(1000));
    }

    #[test]
    fn a_menu_blocks_every_icon() {
        let mut t = open_on_a();
        assert_eq!(t.block(true), Close);
        t.icon(500, a2());
        assert_eq!(t.deadline(), None);
        assert_eq!(t.block(false), Keep);
        t.icon(600, a2());
        assert_eq!(t.deadline(), Some(1000));
    }

    #[test]
    fn the_icon_is_forgotten_on_the_way_to_the_panel() {
        let mut t = open_on_a();
        t.cursor(500, false, true);
        t.cursor(600, true, false);
        assert_eq!(t.deadline(), Some(850));
    }

    #[test]
    fn a_closed_panel_no_longer_holds_the_pointer() {
        let mut t = open_on_a();
        t.cursor(500, false, true);
        t.dismiss();
        t.icon(600, a2());
        assert_eq!(t.tick(1000), Open(key("a")));
        t.icon(1100, None);
        assert_eq!(t.deadline(), Some(1350));
    }
}
