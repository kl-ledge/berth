//! Where the docks go: one per screen that has a dock, the primary alone or every screen
//! (`dock_screens`), and whether each is shown: a fullscreen window hides it, and the
//! « Masquer le dock » mode (`dock_hide`) hides it before a maximized window, before the
//! window in front when it touches the dock's plate, or always, until the pointer
//! reveals it.
//!
//! It places no window; the app turns each placement into a dock window.

use crate::dock::{
    dock_rect, dock_reserve, dock_target, hover_rect, DockApps, DockScope, DockScreens, DockTarget,
};
use crate::layout::{MonitorId, MonitorInfo, Rect};
use crate::settings::DockHide;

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
    /// asks the dock to step aside, or while the `dock_hide` mode hides it (see
    /// [`Core::dock_reveal`]) and the pointer has not revealed it.
    pub visible: bool,
}

/// A dock the pointer is watched for: its monitor, and whether the pointer revealed it
/// ([`Core::dock_reveal`]).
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

    /// One target per dock, in [`Core::dock_layouts`] order (the primary first): where a
    /// minimizing window can fly to, from the plate its view reported or the shell at rest.
    pub fn dock_targets(&self) -> Vec<DockTarget> {
        let (pct, gap) = (self.settings.dock_pct, self.settings.dock_gap);
        self.dock_monitors()
            .map(|m| {
                let items = self.dock_items(&self.dock_scope(Some(&m.id)));
                let shown = self.dock_placement(m).visible;
                dock_target(m, self.dock_plate(&m.id), shown, &items, pct, gap)
            })
            .collect()
    }

    /// The placement of `m`'s dock.
    pub(super) fn dock_placement(&self, m: &MonitorInfo) -> DockPlacement {
        let pct = self.settings.dock_pct;
        let revealed = self.is_revealed(&m.id);
        let scope = self.dock_scope(Some(&m.id));
        // A window asking for attention brings back the docks that show it when their mode
        // hides them; before a fullscreen window, only the pending UAC prompt does.
        let attention = self
            .running
            .iter()
            .any(|r| scope.windows_of(r).any(|w| w.attention));
        let prompt = self.running.iter().any(|r| r.prompt);
        DockPlacement {
            monitor: m.id.clone(),
            reserve: dock_reserve(m, pct),
            rect: dock_rect(m, pct),
            hover_rect: hover_rect(m, pct),
            visible: !((self.dock_hidden_for_fullscreen(&m.id) && !prompt)
                || (self.hidden_by_mode(&m.id) && !revealed && !attention)),
        }
    }

    /// Whether the `dock_hide` mode hides `monitor`'s dock, reveal aside: the window in
    /// front is maximized on it, or (« Fenêtre qui le touche ») crosses its plate, or
    /// (« Toujours ») always.
    fn hidden_by_mode(&self, monitor: &MonitorId) -> bool {
        let maximized = self.maximized_on.as_ref() == Some(monitor);
        match self.settings.dock_hide {
            DockHide::Maximized => maximized,
            DockHide::Touching => {
                maximized
                    || self
                        .front_rect
                        .zip(self.dock_plate(monitor))
                        .is_some_and(|(front, plate)| front.intersects(&plate))
            }
            DockHide::Always => true,
        }
    }

    /// The plate `monitor`'s dock view last reported, if any.
    pub(super) fn dock_plate(&self, monitor: &MonitorId) -> Option<Rect> {
        self.dock_plates
            .iter()
            .find(|(m, _)| m == monitor)
            .map(|(_, plate)| *plate)
    }

    /// The top edge of the dock under `point` (physical pixels), for a menu that must sit
    /// above it: its plate's as last reported, else its strip's. `None` when `point` is on
    /// no dock window (`hover_rect`).
    pub fn dock_top_at(&self, point: (i32, i32)) -> Option<i32> {
        let (px, py) = point;
        self.dock_layouts()
            .into_iter()
            .find(|d| {
                let r = d.hover_rect;
                (r.x..r.x + r.w).contains(&px) && (r.y..r.y + r.h).contains(&py)
            })
            .map(|d| {
                self.dock_plate(&d.monitor)
                    .map_or(d.reserve.y, |plate| plate.y)
            })
    }

    /// Whether the pointer revealed `monitor`'s dock.
    fn is_revealed(&self, monitor: &MonitorId) -> bool {
        self.dock_revealed.contains(monitor)
    }

    /// The monitors that have a dock, the primary first.
    pub(super) fn dock_monitors(&self) -> impl Iterator<Item = &MonitorInfo> {
        let primary = self.primary();
        let others = self
            .monitors
            .iter()
            .filter(move |m| m.id != primary.id && self.settings.dock_screens == DockScreens::All);
        std::iter::once(primary).chain(others)
    }

    /// Which windows `monitor`'s dock shows and acts on: its own screen's when the
    /// settings ask for it (`dock_apps`, with a dock on every screen) and `monitor` is a
    /// connected secondary one; else all of them, as for `None`.
    pub fn dock_scope(&self, monitor: Option<&MonitorId>) -> DockScope {
        let filters = self.settings.dock_apps == DockApps::Screen
            && self.settings.dock_screens == DockScreens::All;
        monitor
            .filter(|id| filters && **id != self.primary().id)
            .filter(|id| self.monitors.iter().any(|m| m.id == **id))
            .map_or(DockScope::All, |id| DockScope::Screen(id.clone()))
    }

    /// Which windows « Fermer » closes from `monitor`'s dock: those of [`Core::dock_scope`],
    /// or none (`None`) when `monitor` is no longer connected. Its menu may still be open,
    /// and the scope is then every window: harmless to show or bring forward, not to close.
    pub fn dock_close_scope(&self, monitor: Option<&MonitorId>) -> Option<DockScope> {
        let gone = monitor.is_some_and(|id| self.monitors.iter().all(|m| m.id != *id));
        (!gone).then(|| self.dock_scope(monitor))
    }

    /// Whether `monitor` has a dock.
    fn has_dock(&self, monitor: &MonitorId) -> bool {
        self.dock_monitors().any(|m| &m.id == monitor)
    }

    /// The docks' strips ([`DockPlacement::reserve`]), one per monitor that has a dock,
    /// shown or not. The free zone and the tile grid of a monitor stop above the strip
    /// that lies on it; a monitor without one keeps its work area. With « Toujours »
    /// there is none: the dock, hidden but when called, floats over the tiles and the
    /// placed windows, which reach the bottom of the screen.
    pub fn dock_strips(&self) -> Vec<Rect> {
        if self.settings.dock_hide == DockHide::Always {
            return Vec::new();
        }
        self.dock_layouts().into_iter().map(|p| p.reserve).collect()
    }

    /// Records whether the pointer reveals `monitor`'s dock (see
    /// [`crate::dock::reveal_step`]). Returns true when the value changes. Each dock has
    /// its own reveal: with « Toujours » every dock is hidden at once.
    pub fn set_dock_revealed(&mut self, monitor: &MonitorId, on: bool) -> bool {
        match (on, self.is_revealed(monitor)) {
            (true, false) => self.dock_revealed.push(monitor.clone()),
            (false, true) => self.dock_revealed.retain(|m| m != monitor),
            _ => return false,
        }
        true
    }

    /// The docks the pointer must be watched for, in dock order, each with its reveal
    /// now: every dock the `dock_hide` mode hides, and every revealed dock, as a reveal
    /// outlives what asked for it (a maximized window, a window on the plate) until the
    /// pointer ends it. Empty when nothing is to be watched. A dock hidden for a
    /// fullscreen window is not watched, even when the mode would hide it too: the
    /// pointer cannot bring it back.
    pub fn dock_reveal(&self) -> Vec<DockReveal> {
        self.dock_monitors()
            .filter(|m| !self.dock_hidden_for_fullscreen(&m.id))
            .filter(|m| self.hidden_by_mode(&m.id) || self.is_revealed(&m.id))
            .map(|m| DockReveal {
                monitor: m.id.clone(),
                revealed: self.is_revealed(&m.id),
            })
            .collect()
    }

    /// Forgets the reveals and plates of monitors that no longer have a dock: such a
    /// reveal could never be ended by the pointer, and would show that dock unasked if
    /// the monitor got one back; its view reports a new plate when it opens again.
    pub(super) fn forget_stale_reveal(&mut self) {
        let docked: Vec<MonitorId> = self.dock_monitors().map(|m| m.id.clone()).collect();
        self.dock_revealed.retain(|m| docked.contains(m));
        self.dock_plates.retain(|(m, _)| docked.contains(m));
    }

    /// Chooses when the dock steps aside (« Masquer le dock »).
    pub fn set_dock_hide(&mut self, mode: DockHide) {
        self.settings.dock_hide = mode;
    }

    /// Records the visible frame of the window in front, Berth's own windows aside, for
    /// « Fenêtre qui le touche »; `None` when no window counts (the desktop, a minimized
    /// window).
    pub fn set_front_rect(&mut self, rect: Option<Rect>) {
        self.front_rect = rect;
    }

    /// Records the plate of `monitor`'s dock: the shell its view reports, on the screen at
    /// rest, in physical pixels; `None` forgets it. A window in front that crosses it hides
    /// the dock under « Fenêtre qui le touche ». A monitor without a dock is ignored.
    pub fn set_dock_plate(&mut self, monitor: &MonitorId, plate: Option<Rect>) {
        self.dock_plates.retain(|(m, _)| m != monitor);
        if let Some(plate) = plate.filter(|_| self.has_dock(monitor)) {
            self.dock_plates.push((monitor.clone(), plate));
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

    /// Chooses which open apps each screen's dock shows.
    pub fn set_dock_apps(&mut self, apps: DockApps) {
        self.settings.dock_apps = apps;
    }
}

#[cfg(test)]
mod tests {
    use crate::core::tests::core_with;
    use crate::layout::{MonitorId, Rect};
    use crate::placement::fixtures::{portrait, primary};

    #[test]
    fn the_dock_top_is_the_plate_s_then_the_strip_s() {
        let mut c = core_with(vec![primary(), portrait()]);
        let strip = c.dock_layouts()[0].reserve;
        let point = (strip.x + strip.w / 2, strip.y + strip.h / 2);
        assert_eq!(c.dock_top_at(point), Some(strip.y));
        let plate = Rect {
            x: 1812,
            y: strip.y + 17,
            w: 216,
            h: 60,
        };
        c.set_dock_plate(&MonitorId("primary".into()), Some(plate));
        assert_eq!(c.dock_top_at(point), Some(plate.y));
        // Far above the dock window: no dock there.
        assert_eq!(c.dock_top_at((point.0, strip.y - 1000)), None);
    }
}
