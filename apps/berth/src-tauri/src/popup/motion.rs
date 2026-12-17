//! The pure state of the popups' show and leave protocol (spec lot A § 2).
//!
//! A popup that leaves is not hidden at once: its view plays its exit, then says so, and
//! Rust hides it. Each leave gets a token, so that a late « done » or an old deadline,
//! which belong to an earlier leave, never hide a popup shown again since.

use std::collections::HashMap;

use berth_core::motion::MotionLevel;

/// What to do with a popup asked to leave.
#[derive(Debug, PartialEq, Eq)]
pub enum Leave {
    /// Hide the window now.
    HideNow,
    /// Ask the view to play its exit, with this token, and hide at its answer or at the
    /// deadline.
    Animate(u32),
}

/// What one popup window is doing.
#[derive(Debug, Default)]
struct State {
    /// It is on screen (shown and not yet hidden), leaving included.
    shown: bool,
    /// The token of the leave in progress.
    leaving: Option<u32>,
    /// The key of what it last showed.
    key: Option<u32>,
}

/// The popups' states by window label.
#[derive(Debug, Default)]
pub struct PopupMotion {
    states: HashMap<String, State>,
    /// The token the next leave takes.
    next: u32,
}

impl PopupMotion {
    /// Records that `label` shows `key`, cancelling a leave in progress. True when the
    /// view must be told: it was hidden or leaving, `key` is `None`, or `key` changed.
    pub fn show(&mut self, label: &str, key: Option<u32>) -> bool {
        let state = self.states.entry(label.to_owned()).or_default();
        let tell = !state.shown || state.leaving.is_some() || key.is_none() || state.key != key;
        state.shown = true;
        state.leaving = None;
        state.key = key;
        tell
    }

    /// Asks `label` to leave: `None` while it already leaves, `HideNow` under the `None`
    /// level or when it is not shown, else `Animate` with a fresh token.
    pub fn leave(&mut self, label: &str, level: MotionLevel) -> Option<Leave> {
        let state = self.states.entry(label.to_owned()).or_default();
        if state.leaving.is_some() {
            return None;
        }
        if !state.shown || level == MotionLevel::None {
            return Some(Leave::HideNow);
        }
        let token = self.next;
        self.next = self.next.wrapping_add(1);
        state.leaving = Some(token);
        Some(Leave::Animate(token))
    }

    /// The view is done or the deadline came: true when `token` is the leave in
    /// progress, so that the window is to be hidden now. An older token hides nothing.
    pub fn finish(&mut self, label: &str, token: u32) -> bool {
        let Some(state) = self.states.get_mut(label) else {
            return false;
        };
        if state.leaving != Some(token) {
            return false;
        }
        state.leaving = None;
        true
    }

    /// Records that `label` was hidden.
    pub fn hidden(&mut self, label: &str) {
        self.states.remove(label);
    }

    /// Whether `label` is leaving now.
    pub fn leaving(&self, label: &str) -> bool {
        self.states.get(label).is_some_and(|s| s.leaving.is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const L: &str = "menu";

    fn shown() -> PopupMotion {
        let mut m = PopupMotion::default();
        m.show(L, None);
        m
    }

    fn token(leave: Option<Leave>) -> u32 {
        match leave {
            Some(Leave::Animate(t)) => t,
            other => panic!("expected Animate, got {other:?}"),
        }
    }

    #[test]
    fn none_hides_at_once() {
        let mut m = shown();
        assert_eq!(m.leave(L, MotionLevel::None), Some(Leave::HideNow));
    }

    #[test]
    fn a_hidden_popup_hides_at_once() {
        let mut m = PopupMotion::default();
        assert_eq!(m.leave(L, MotionLevel::Full), Some(Leave::HideNow));
    }

    #[test]
    fn full_waits_for_the_view_then_hides() {
        let mut m = shown();
        let t = token(m.leave(L, MotionLevel::Full));
        assert!(m.leaving(L));
        assert!(m.finish(L, t));
        assert!(!m.finish(L, t));
    }

    #[test]
    fn reduced_waits_too() {
        let mut m = shown();
        let t = token(m.leave(L, MotionLevel::Reduced));
        assert!(m.finish(L, t));
    }

    #[test]
    fn leaving_twice_keeps_the_first_token() {
        let mut m = shown();
        let first = token(m.leave(L, MotionLevel::Full));
        assert_eq!(m.leave(L, MotionLevel::Full), None);
        assert!(m.finish(L, first));
    }

    #[test]
    fn a_show_during_a_leave_cancels_it() {
        let mut m = shown();
        let t = token(m.leave(L, MotionLevel::Full));
        assert!(m.show(L, Some(2)));
        assert!(!m.finish(L, t));
        assert!(!m.leaving(L));
    }

    #[test]
    fn a_late_done_hides_nothing() {
        let mut m = shown();
        let t1 = token(m.leave(L, MotionLevel::Full));
        m.show(L, None);
        let t2 = token(m.leave(L, MotionLevel::Full));
        assert!(!m.finish(L, t1));
        assert!(m.finish(L, t2));
    }

    #[test]
    fn show_tells_the_view_only_when_needed() {
        let mut m = PopupMotion::default();
        assert!(m.show(L, Some(1)));
        assert!(!m.show(L, Some(1)));
        assert!(m.show(L, Some(2)));
        assert!(m.show(L, None));
        assert!(m.show(L, None));
        m.show(L, Some(3));
        m.hidden(L);
        assert!(m.show(L, Some(3)));
    }
}
