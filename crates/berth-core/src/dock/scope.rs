//! Which windows a dock shows, and which it acts on.
//!
//! One rule for both, so that a dock's click, previews and menu match its icons. It does
//! not read the settings ([`crate::core::Core::dock_scope`] does), nor find windows.

use crate::layout::MonitorId;

use super::view::{RunningApp, RunningWindow};

/// Which windows a dock shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DockScope {
    /// Every open window, whatever its monitor.
    All,
    /// The windows on this monitor.
    Screen(MonitorId),
}

/// The windows a dock acts on for one app ([`DockScope::aim`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Aimed<T> {
    /// The windows, in the order given.
    pub windows: Vec<T>,
    /// Whether they are on the dock's own screen. Always true for [`DockScope::All`].
    pub local: bool,
}

impl DockScope {
    /// Whether the dock shows a window on `monitor`; `None`, an unknown monitor, is shown
    /// by [`DockScope::All`] only.
    pub fn shows(&self, monitor: Option<&MonitorId>) -> bool {
        match self {
            DockScope::All => true,
            DockScope::Screen(own) => monitor == Some(own),
        }
    }

    /// The windows a dock acts on: its own, else all of them, so that a pinned app open
    /// only on another screen is brought to the front there.
    pub fn aim<T>(
        &self,
        windows: Vec<T>,
        monitor_of: impl Fn(&T) -> Option<MonitorId>,
    ) -> Aimed<T> {
        let (own, others): (Vec<T>, Vec<T>) = windows
            .into_iter()
            .partition(|w| self.shows(monitor_of(w).as_ref()));
        if own.is_empty() && *self != DockScope::All {
            return Aimed {
                windows: others,
                local: false,
            };
        }
        Aimed {
            windows: own,
            local: true,
        }
    }

    /// The windows of `app` the dock shows. The pending UAC prompt's always are: it must
    /// not be missed, whatever screen it is on (ADR 0019).
    pub(crate) fn windows_of<'a>(
        &'a self,
        app: &'a RunningApp,
    ) -> impl Iterator<Item = &'a RunningWindow> {
        app.windows
            .iter()
            .filter(|w| app.prompt || self.shows(w.monitor.as_ref()))
    }

    /// `app` as the dock sees it, with the windows it shows; `None` when it shows none.
    /// [`DockScope::All`] and the pending UAC prompt keep the app as it is.
    pub(crate) fn narrow(&self, app: &RunningApp) -> Option<RunningApp> {
        if app.prompt || *self == DockScope::All {
            return Some(app.clone());
        }
        let windows: Vec<RunningWindow> = self.windows_of(app).cloned().collect();
        (!windows.is_empty()).then(|| RunningApp {
            windows,
            ..app.clone()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(m: &str) -> MonitorId {
        MonitorId(m.into())
    }

    #[test]
    fn a_screen_shows_its_own_windows_only() {
        let own = DockScope::Screen(id("a"));
        assert!(own.shows(Some(&id("a"))));
        assert!(!own.shows(Some(&id("b"))));
        assert!(!own.shows(None));
        for monitor in [Some(&id("a")), Some(&id("b")), None] {
            assert!(DockScope::All.shows(monitor));
        }
    }

    #[test]
    fn a_dock_aims_at_its_own_windows_first_then_at_all() {
        let windows = vec![(1, "a"), (2, "b"), (3, "a")];
        let at = |w: &(i32, &str)| Some(id(w.1));
        let own = DockScope::Screen(id("a")).aim(windows.clone(), at);
        assert_eq!((own.windows, own.local), (vec![(1, "a"), (3, "a")], true));
        let away = DockScope::Screen(id("c")).aim(windows.clone(), at);
        assert_eq!((away.windows, away.local), (windows.clone(), false));
        let all = DockScope::All.aim(windows.clone(), at);
        assert_eq!((all.windows, all.local), (windows, true));
    }
}
