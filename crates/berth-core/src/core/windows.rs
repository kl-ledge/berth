//! Window placement intents on the core: the margin and the shortcuts another
//! application holds.
//!
//! These never touch the layout lock: it guards widgets only.

use crate::placement::PlaceKey;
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

    /// Records the placement shortcuts the shell could not register because another
    /// application holds them; the settings page names them.
    pub fn set_place_keys_taken(&mut self, taken: Vec<PlaceKey>) {
        self.place_keys_taken = taken;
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
    fn the_snapshot_carries_the_gap_and_the_taken_shortcuts() {
        let mut c = core();
        assert!(c.snapshot().windows.taken.is_empty());
        c.set_window_gap(6);
        c.set_place_keys_taken(vec![PlaceKey::LeftHalf, PlaceKey::Fill]);
        let s = c.snapshot();
        assert_eq!(s.settings.window_gap, 6);
        assert_eq!(s.windows.taken, vec![PlaceKey::LeftHalf, PlaceKey::Fill]);
    }
}
