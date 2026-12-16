//! Window placement intents on the core: the margin around placed windows.
//!
//! These never touch the layout lock: it guards widgets only.

use crate::settings::{WINDOW_GAP_MAX, WINDOW_GAP_MIN};

use super::Core;

impl Core {
    /// Sets the margin around placed windows, clamped to the allowed range.
    pub fn set_window_gap(&mut self, gap: u16) {
        self.settings.window_gap = gap.clamp(WINDOW_GAP_MIN, WINDOW_GAP_MAX);
    }

    /// The margin around placed windows in pixels.
    pub fn window_gap(&self) -> u16 {
        self.settings.window_gap
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{core_with, monitor};
    use super::*;

    fn core() -> Core {
        core_with(vec![monitor("a", 1920, 1080, 1.0, true)])
    }

    #[test]
    fn the_window_gap_defaults_to_ten_and_is_clamped() {
        let mut c = core();
        assert_eq!(c.window_gap(), 10);
        c.set_window_gap(12);
        assert_eq!(c.window_gap(), 12);
        c.set_window_gap(99);
        assert_eq!(c.window_gap(), 24);
        c.set_window_gap(0);
        assert_eq!(c.window_gap(), 0);
    }

    #[test]
    fn the_snapshot_carries_the_gap() {
        let mut c = core();
        c.set_window_gap(6);
        assert_eq!(c.snapshot().settings.window_gap, 6);
    }
}
