//! The screen each window in the dock was last read on.
//!
//! It tells a window that changed screen from one that only moves: a drag reports every
//! pointer step, and only a change of screen is worth another reading. It calls no Windows
//! API: the caller reads the screens, and asks for the reading.

use std::collections::HashMap;

use berth_core::layout::MonitorId;
use berth_shell::{Screen, WindowHandle};

/// The screen each listed window was last read on.
#[derive(Debug, Default)]
pub(super) struct Screens {
    /// Raw window handle to its screen, and that screen's identifier when Windows gave one.
    windows: HashMap<isize, (Screen, Option<MonitorId>)>,
}

impl Screens {
    /// Replaces the record with `found`. `id_of`, costly, is called once per distinct screen.
    pub fn read(
        &mut self,
        found: Vec<(WindowHandle, Screen)>,
        mut id_of: impl FnMut(Screen) -> Option<MonitorId>,
    ) {
        let mut ids: HashMap<Screen, Option<MonitorId>> = HashMap::new();
        self.windows = found
            .into_iter()
            .map(|(window, screen)| {
                let id = ids.entry(screen).or_insert_with(|| id_of(screen));
                (window.0, (screen, id.clone()))
            })
            .collect();
    }

    /// The monitor `window` was last read on; `None` when it is not listed, or its screen
    /// has no known identifier.
    pub fn monitor(&self, window: WindowHandle) -> Option<MonitorId> {
        self.windows.get(&window.0)?.1.clone()
    }

    /// Whether `window` is listed and `now` is another screen than the recorded one.
    /// Records `now`, so that one change answers true once; the monitor waits for the reading.
    pub fn moved(&mut self, window: WindowHandle, now: Screen) -> bool {
        match self.windows.get_mut(&window.0) {
            Some((screen, _)) if *screen != now => {
                *screen = now;
                true
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: Screen = Screen(1);
    const B: Screen = Screen(2);

    fn name(screen: Screen) -> Option<MonitorId> {
        Some(MonitorId(screen.0.to_string()))
    }

    #[test]
    fn a_window_on_another_screen_than_read_asks_for_a_reading() {
        let mut s = Screens::default();
        s.read(vec![(WindowHandle(1), A)], |_| None);
        assert!(!s.moved(WindowHandle(1), A));
        assert!(s.moved(WindowHandle(1), B)); // the first event seen is already on B
        assert!(!s.moved(WindowHandle(1), B)); // once per change, not per step
        assert!(!s.moved(WindowHandle(9), B)); // not in the dock
    }

    #[test]
    fn a_reading_asks_each_screen_s_id_once() {
        let mut s = Screens::default();
        let mut asked = Vec::new();
        let found = vec![
            (WindowHandle(1), A),
            (WindowHandle(2), B),
            (WindowHandle(3), A),
        ];
        s.read(found, |screen| {
            asked.push(screen);
            name(screen)
        });
        assert_eq!(asked, [A, B]);
        assert_eq!(s.monitor(WindowHandle(2)), name(B));
        assert_eq!(s.monitor(WindowHandle(3)), name(A));
    }

    #[test]
    fn a_reading_forgets_the_windows_it_did_not_find() {
        let mut s = Screens::default();
        s.read(vec![(WindowHandle(1), A)], name);
        s.read(vec![(WindowHandle(2), A)], name);
        assert_eq!(s.monitor(WindowHandle(1)), None);
        assert!(!s.moved(WindowHandle(1), B));
    }
}
