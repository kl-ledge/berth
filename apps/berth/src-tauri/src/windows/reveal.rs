//! When a window created hidden shows: once somebody asked for it and its view said it is
//! ready, or [`READY_TIMEOUT_MS`] after the request. Pure: [`super::settings`] and
//! [`super::whats_new`] act on the answers.

use std::sync::OnceLock;
use std::time::{Duration, Instant};

/// How long a request waits for the view, in milliseconds. After that the window shows as
/// it is: a view that failed to load must not leave a click without an answer.
pub(crate) const READY_TIMEOUT_MS: u64 = 3_000;

/// [`READY_TIMEOUT_MS`], for the timer that calls [`Reveal::tick`].
pub(crate) const READY_TIMEOUT: Duration = Duration::from_millis(READY_TIMEOUT_MS);

/// Milliseconds since the first call: the clock of the requests.
pub(crate) fn now_ms() -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    let elapsed = START.get_or_init(Instant::now).elapsed().as_millis();
    u64::try_from(elapsed).unwrap_or(u64::MAX)
}

/// What to do with the window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Act<J> {
    /// Show and focus it.
    Show {
        /// The page to send its view.
        jump: Option<J>,
        /// It was never shown before.
        first: bool,
        /// The view never said it was ready.
        late: bool,
    },
    /// Send its view this page: the window already shows.
    Send(J),
    /// Nothing.
    Nothing,
}

/// One window's requests and its view's state. `J` is a page its view can go to.
#[derive(Debug)]
pub(crate) struct Reveal<J> {
    ready: bool,
    /// When the request that waits for the view was made.
    asked: Option<u64>,
    /// The page to send once the view listens.
    jump: Option<J>,
    /// It showed before its view was ready.
    early: bool,
    /// It showed at least once.
    shown: bool,
}

impl<J> Default for Reveal<J> {
    fn default() -> Reveal<J> {
        Reveal {
            ready: false,
            asked: None,
            jump: None,
            early: false,
            shown: false,
        }
    }
}

impl<J> Reveal<J> {
    /// Somebody asks for the window at `now_ms`, on `jump` when given; the last page asked
    /// for wins, and a request without one keeps it.
    pub(crate) fn ask(&mut self, jump: Option<J>, now_ms: u64) -> Act<J> {
        if jump.is_some() {
            self.jump = jump;
        }
        if self.ready {
            let jump = self.jump.take();
            self.show(jump, false)
        } else if self.early {
            // On screen or closed since: the wait is over. The page stays for `ready`.
            self.show(None, false)
        } else {
            self.asked.get_or_insert(now_ms);
            Act::Nothing
        }
    }

    /// The view has drawn and listens.
    pub(crate) fn ready(&mut self) -> Act<J> {
        self.ready = true;
        self.early = false;
        let jump = self.jump.take();
        if self.asked.take().is_some() {
            return self.show(jump, false);
        }
        jump.map_or(Act::Nothing, Act::Send)
    }

    /// Shows a window whose view stayed silent until its [`Reveal::deadline`]. The page is
    /// kept: the view may not listen yet.
    pub(crate) fn tick(&mut self, now_ms: u64) -> Act<J> {
        if self.deadline().is_none_or(|at| now_ms < at) {
            return Act::Nothing;
        }
        self.asked = None;
        self.early = true;
        self.show(None, true)
    }

    /// A new address starts loading: its view is not ready, and a request still waiting was
    /// for the address before.
    pub(crate) fn loading(&mut self) {
        *self = Reveal {
            shown: self.shown,
            ..Reveal::default()
        };
    }

    /// When [`Reveal::tick`] has something to do, if anything.
    pub(crate) fn deadline(&self) -> Option<u64> {
        self.asked.map(|at| at + READY_TIMEOUT_MS)
    }

    fn show(&mut self, jump: Option<J>, late: bool) -> Act<J> {
        let first = !std::mem::replace(&mut self.shown, true);
        Act::Show { jump, first, late }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn show(jump: Option<u8>, first: bool, late: bool) -> Act<u8> {
        Act::Show { jump, first, late }
    }

    /// A window whose view is ready.
    fn ready() -> Reveal<u8> {
        let mut r = Reveal::default();
        assert_eq!(r.ready(), Act::Nothing);
        r
    }

    #[test]
    fn a_ready_window_shows_at_once() {
        let mut r = ready();
        assert_eq!(r.ask(Some(1), 0), show(Some(1), true, false));
        assert_eq!(r.ask(None, 10), show(None, false, false));
        assert_eq!(r.deadline(), None);
    }

    #[test]
    fn a_request_waits_for_the_view() {
        let mut r = Reveal::default();
        assert_eq!(r.ask(Some(1), 0), Act::Nothing);
        assert_eq!(r.ready(), show(Some(1), true, false));
        assert_eq!(r.deadline(), None);
        assert_eq!(r.tick(READY_TIMEOUT_MS), Act::Nothing);
    }

    #[test]
    fn several_requests_show_the_window_once_on_the_last_page() {
        let mut r = Reveal::default();
        for jump in [Some(1), Some(2), None] {
            assert_eq!(r.ask(jump, 0), Act::Nothing);
        }
        assert_eq!(r.ready(), show(Some(2), true, false));
        assert_eq!(r.ready(), Act::Nothing);
    }

    #[test]
    fn a_silent_view_shows_after_3_s_and_gets_its_page_once_it_listens() {
        let mut r = Reveal::default();
        r.ask(Some(1), 500);
        // Counted from the first request.
        r.ask(None, 2_000);
        assert_eq!(r.deadline(), Some(3_500));
        assert_eq!(r.tick(3_499), Act::Nothing);
        assert_eq!(r.tick(3_500), show(None, true, true));
        assert_eq!(r.deadline(), None);
        assert_eq!(r.tick(9_000), Act::Nothing);
        assert_eq!(r.ready(), Act::Send(1));
        assert_eq!(r.ask(None, 9_500), show(None, false, false));
    }

    #[test]
    fn a_late_view_without_a_page_changes_nothing() {
        let mut r = Reveal::default();
        r.ask(None, 0);
        assert_eq!(r.tick(3_000), show(None, true, true));
        assert_eq!(r.ready(), Act::Nothing);
    }

    #[test]
    fn asked_again_after_a_late_showing_it_shows_at_once_and_keeps_the_last_page() {
        let mut r = Reveal::default();
        r.ask(Some(1), 0);
        r.tick(3_000);
        assert_eq!(r.ask(Some(2), 4_000), show(None, false, false));
        assert_eq!(r.deadline(), None);
        assert_eq!(r.ready(), Act::Send(2));
    }

    #[test]
    fn ready_without_a_request_shows_nothing() {
        let mut r = ready();
        assert_eq!(r.deadline(), None);
        assert_eq!(r.tick(10_000), Act::Nothing);
    }

    #[test]
    fn a_new_address_waits_for_a_new_ready() {
        let mut r = ready();
        r.ask(None, 0);
        r.loading();
        assert_eq!(r.ask(None, 1_000), Act::Nothing);
        assert_eq!(r.deadline(), Some(4_000));
        assert_eq!(r.ready(), show(None, false, false));
        // After a late showing too.
        r.loading();
        r.ask(None, 5_000);
        r.tick(8_000);
        r.loading();
        assert_eq!(r.ask(None, 9_000), Act::Nothing);
    }

    #[test]
    fn a_new_address_drops_the_request_for_the_one_before() {
        let mut r = Reveal::default();
        r.ask(Some(1), 0);
        r.loading();
        assert_eq!(r.deadline(), None);
        assert_eq!(r.tick(3_000), Act::Nothing);
        assert_eq!(r.ready(), Act::Nothing);
        assert_eq!(r.ask(None, 4_000), show(None, true, false));
    }
}
