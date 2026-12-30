//! Whether a gesture a view announces is one the person made.
//!
//! A view can forge any message of its frame (ADR 0022), so a tile acts on a press or a
//! right click only when the buttons and the pointer, as Windows sees them, agree.

use std::time::Duration;

/// Longest time between a right press and the menu it opens, on the button's release.
pub const MENU_WITHIN: Duration = Duration::from_secs(2);

/// Whether a tile may act on a gesture: the pointer is `over` it, and either the button is
/// `down` now, or a press accepted `armed_since` ago is recent enough.
pub fn allowed(down: bool, over: bool, armed_since: Option<Duration>) -> bool {
    over && (down || armed_since.is_some_and(|since| since <= MENU_WITHIN))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_press_needs_the_button_down_and_the_pointer_over_the_tile() {
        assert!(allowed(true, true, None));
        assert!(!allowed(false, true, None));
        assert!(!allowed(true, false, None));
        assert!(!allowed(false, false, None));
    }

    #[test]
    fn a_menu_needs_a_recent_right_press_and_the_pointer_over_the_tile() {
        let ms = |ms| Some(Duration::from_millis(ms));
        assert!(allowed(false, true, ms(100)));
        assert!(allowed(false, true, ms(2_000)));
        assert!(!allowed(false, true, ms(2_001)));
        assert!(!allowed(false, false, ms(100)));
        assert!(!allowed(false, true, None));
    }
}
