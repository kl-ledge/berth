//! Where the docks go: one per screen that has a dock, the primary alone or every screen
//! (`dock_screens`), and whether each is shown before a fullscreen or maximized window.
//!
//! It places no window; the app turns each placement into a dock window.

use crate::dock::{dock_rect, dock_reserve, hover_rect, DockScreens};
use crate::layout::{MonitorId, MonitorInfo, Rect};

use super::Core;

/// Where one monitor's dock goes and whether it is shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DockPlacement {
    /// The monitor the dock belongs to.
    pub monitor: MonitorId,
    /// The dock's strip at the bottom of the monitor, in physical pixels: what the free
    /// zone and the tile grids stop above, shown or not.
    pub reserve: Rect,
    /// The dock at rest: the whole strip, whatever the shell's width, so that the window
    /// does not move when an app joins or leaves (issue #36). The window itself stands on
    /// [`DockPlacement::hover_rect`]; this is the base that rectangle is raised from.
    pub rect: Rect,
    /// The dock window's rectangle: [`DockPlacement::rect`] raised, same bottom edge,
    /// with room for the magnified icons and their names (ADR 0007).
    pub hover_rect: Rect,
    /// False while a fullscreen window covers the monitor and the setting
    /// asks the dock to step aside, or while the window in front is maximized on the
    /// monitor and the pointer has not revealed the dock.
    pub visible: bool,
}

/// The dock the pointer is watched for: its monitor, and whether the pointer revealed
/// it before a maximized window ([`Core::dock_reveal`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DockReveal {
    /// The monitor of the dock watched.
    pub monitor: MonitorId,
    /// Whether the pointer revealed that dock.
    pub revealed: bool,
}

impl Core {
    /// Returns one placement per monitor that has a dock, the primary first: the primary
    /// alone, or every monitor when the setting asks for a dock on each (`dock_screens`).
    pub fn dock_layouts(&self) -> Vec<DockPlacement> {
        self.dock_monitors()
            .map(|m| self.dock_placement(m))
            .collect()
    }

    /// The placement of `m`'s dock.
    fn dock_placement(&self, m: &MonitorInfo) -> DockPlacement {
        let pct = self.settings.dock_pct;
        let revealed = self.dock_revealed.as_ref() == Some(&m.id);
        DockPlacement {
            monitor: m.id.clone(),
            reserve: dock_reserve(m, pct),
            rect: dock_rect(m, pct),
            hover_rect: hover_rect(m, pct),
            visible: !(self.dock_hidden_for_fullscreen(&m.id)
                || (self.maximized_on.as_ref() == Some(&m.id) && !revealed)),
        }
    }

    /// The monitors that have a dock, the primary first.
    fn dock_monitors(&self) -> impl Iterator<Item = &MonitorInfo> {
        let primary = self.primary();
        let others = self
            .monitors
            .iter()
            .filter(move |m| m.id != primary.id && self.settings.dock_screens == DockScreens::All);
        std::iter::once(primary).chain(others)
    }

    /// Whether `monitor` has a dock.
    fn has_dock(&self, monitor: &MonitorId) -> bool {
        self.dock_monitors().any(|m| &m.id == monitor)
    }

    /// The docks' strips ([`DockPlacement::reserve`]), one per monitor that has a dock,
    /// shown or not. The free zone and the tile grid of a monitor stop above the strip
    /// that lies on it; a monitor without one keeps its work area.
    pub fn dock_strips(&self) -> Vec<Rect> {
        self.dock_layouts().into_iter().map(|p| p.reserve).collect()
    }

    /// Records whether the pointer reveals `monitor`'s dock before a maximized window (see
    /// [`crate::dock::reveal_step`]). Returns true when the value changes. One dock at
    /// most is revealed: the window in front is maximized on one screen at a time.
    pub fn set_dock_revealed(&mut self, monitor: &MonitorId, on: bool) -> bool {
        let next = match (on, &self.dock_revealed) {
            (true, _) => Some(monitor.clone()),
            (false, Some(held)) if held == monitor => None,
            (false, held) => held.clone(),
        };
        std::mem::replace(&mut self.dock_revealed, next.clone()) != next
    }

    /// Whether the pointer must be watched for the reveal, and if so for which dock and
    /// the reveal now. The screen the window in front is maximized on comes first, when
    /// its dock can be watched: a reveal held on another screen must not keep that dock
    /// out of reach. Otherwise a revealed dock is watched, as a reveal outlives the
    /// maximized window that asked for it, until the pointer ends it. A dock hidden for a
    /// fullscreen window is not watched, even when that window is also maximized: the
    /// pointer cannot bring it back; nor is a screen without a dock.
    pub fn dock_reveal(&self) -> Option<DockReveal> {
        let watchable = |m: &MonitorId| self.has_dock(m) && !self.dock_hidden_for_fullscreen(m);
        if let Some(m) = self.maximized_on.as_ref().filter(|m| watchable(m)) {
            return Some(DockReveal {
                monitor: m.clone(),
                revealed: self.dock_revealed.as_ref() == Some(m),
            });
        }
        let m = self.dock_revealed.as_ref().filter(|m| watchable(m))?;
        Some(DockReveal {
            monitor: m.clone(),
            revealed: true,
        })
    }

    /// Forgets a reveal whose monitor no longer has a dock: it could never be ended by
    /// the pointer, and would show that dock unasked if the monitor got one back.
    pub(super) fn forget_stale_reveal(&mut self) {
        if self
            .dock_revealed
            .as_ref()
            .is_some_and(|m| !self.has_dock(m))
        {
            self.dock_revealed = None;
        }
    }

    /// Whether a fullscreen window covers `monitor` and the setting asks the dock to step
    /// aside.
    fn dock_hidden_for_fullscreen(&self, monitor: &MonitorId) -> bool {
        self.settings.fullscreen_hides_bar && self.fullscreen.is_fullscreen(monitor)
    }

    /// Shows the dock on the primary screen only or on every screen.
    pub fn set_dock_screens(&mut self, screens: DockScreens) {
        self.settings.dock_screens = screens;
        self.forget_stale_reveal();
    }
}
