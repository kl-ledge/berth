//! Which monitors are covered by a fullscreen window.

use crate::layout::MonitorId;

/// Native window handle, as an opaque number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowId(pub isize);

/// What the shell saw of one window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Observation {
    /// The window observed.
    pub window: WindowId,
    /// The monitor it covers entirely, or `None` when it covers none, is
    /// minimised or was destroyed.
    pub covers: Option<MonitorId>,
    /// The monitor the window in front is maximized on (`IsZoomed`), or `None` when it is
    /// not maximized. It describes the foreground at the time of the observation, whatever
    /// `window` is: the latest observation wins.
    pub maximized_on: Option<MonitorId>,
}

/// Tracks the fullscreen window of each monitor.
///
/// Only an observation of the window itself clears it: focus moving to another
/// window changes nothing.
#[derive(Debug, Default)]
pub struct Fullscreen {
    covering: Vec<(MonitorId, WindowId)>,
}

impl Fullscreen {
    /// Records an observation: the window now covers `covers` and nothing else.
    pub fn observe(&mut self, obs: Observation) {
        self.covering.retain(|(_, w)| *w != obs.window);
        if let Some(monitor) = obs.covers {
            self.covering.retain(|(m, _)| *m != monitor);
            self.covering.push((monitor, obs.window));
        }
    }

    /// Drops the state of monitors that are no longer connected.
    pub fn forget_monitors_except(&mut self, present: &[MonitorId]) {
        self.covering.retain(|(m, _)| present.contains(m));
    }

    /// Whether a fullscreen window covers this monitor.
    pub fn is_fullscreen(&self, monitor: &MonitorId) -> bool {
        self.covering.iter().any(|(m, _)| m == monitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(id: &str) -> MonitorId {
        MonitorId(id.into())
    }

    fn covers(window: isize, monitor: Option<&str>) -> Observation {
        Observation {
            window: WindowId(window),
            covers: monitor.map(m),
            maximized_on: None,
        }
    }

    #[test]
    fn a_window_covering_a_monitor_makes_it_fullscreen() {
        let mut f = Fullscreen::default();
        f.observe(covers(1, Some("a")));
        assert!(f.is_fullscreen(&m("a")));
        assert!(!f.is_fullscreen(&m("b")));
    }

    #[test]
    fn fullscreen_survives_focus_on_another_monitor() {
        let mut f = Fullscreen::default();
        f.observe(covers(1, Some("a")));
        f.observe(covers(2, None));
        assert!(f.is_fullscreen(&m("a")));
    }

    #[test]
    fn closing_the_fullscreen_window_shows_the_bar() {
        let mut f = Fullscreen::default();
        f.observe(covers(1, Some("a")));
        f.observe(covers(1, None));
        assert!(!f.is_fullscreen(&m("a")));
    }

    #[test]
    fn a_window_moving_to_another_monitor_moves_the_state() {
        let mut f = Fullscreen::default();
        f.observe(covers(1, Some("a")));
        f.observe(covers(1, Some("b")));
        assert!(!f.is_fullscreen(&m("a")));
        assert!(f.is_fullscreen(&m("b")));
    }

    #[test]
    fn removed_monitor_forgets_its_fullscreen() {
        let mut f = Fullscreen::default();
        f.observe(covers(1, Some("a")));
        f.observe(covers(2, Some("b")));
        f.forget_monitors_except(&[m("b")]);
        assert!(!f.is_fullscreen(&m("a")));
        assert!(f.is_fullscreen(&m("b")));
    }
}
