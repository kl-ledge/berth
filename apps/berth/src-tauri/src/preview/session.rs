//! The hover sessions of the panel: one per stay of the panel on one app.
//!
//! A new reading of the windows (one opened, closed or retitled) gives the panel a new
//! opening, which the view measures and Rust places again, but it is the same hover: the
//! card must not blink nor play its entrance again. The session tells « a new hover »
//! from « the same hover, refreshed »: it changes only when the panel's app changes or
//! after the panel closed. It counts; it reads nothing.

use berth_core::dock::AppKey;

/// Numbers the hovers of the panel.
#[derive(Debug, Default)]
pub struct Sessions {
    /// Number of the current session; 0 before the first.
    number: u32,
    /// The app of the current session; `None` once the panel closed.
    key: Option<AppKey>,
}

impl Sessions {
    /// The session of an opening for `key`: the current one while the panel stays on that
    /// app, a new one when the app changed or the panel closed since.
    pub fn open(&mut self, key: &AppKey) -> u32 {
        if self.key.as_ref() != Some(key) {
            self.number = self.number.wrapping_add(1);
            self.key = Some(key.clone());
        }
        self.number
    }

    /// The panel closed: the next opening is a new hover, whatever its app.
    pub fn close(&mut self) {
        self.key = None;
    }

    /// Number of the current session.
    pub fn current(&self) -> u32 {
        self.number
    }
}

/// Whether the panel showing session `shown` (`None` while hidden) enters anew to show
/// `session`: false for a refreshed content of the session on screen.
pub fn enters(shown: Option<u32>, session: u32) -> bool {
    shown != Some(session)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(name: &str) -> AppKey {
        AppKey(name.into())
    }

    #[test]
    fn the_same_app_keeps_its_session() {
        let mut s = Sessions::default();
        let first = s.open(&key("chrome"));
        assert_eq!(s.open(&key("chrome")), first);
        assert_eq!(s.current(), first);
    }

    #[test]
    fn another_app_or_a_close_starts_a_new_session() {
        let mut s = Sessions::default();
        let first = s.open(&key("chrome"));
        let second = s.open(&key("code"));
        assert_ne!(second, first);
        s.close();
        let third = s.open(&key("code"));
        assert_ne!(third, second);
        assert_ne!(third, first);
    }

    #[test]
    fn a_refreshed_content_does_not_enter_again() {
        assert!(enters(None, 1));
        assert!(enters(Some(1), 2));
        assert!(!enters(Some(2), 2));
    }
}
