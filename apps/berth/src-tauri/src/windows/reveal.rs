//! When a window created hidden shows: once somebody asked for it, its view said it is
//! ready and it has painted, or [`READY_TIMEOUT_MS`] after the request. A hidden window
//! paints nothing, so its first showing on an address is cloaked: on screen for Windows and
//! the view, unseen by the user, until the view says a frame is drawn. Pure:
//! [`super::settings`] and [`super::whats_new`] act on the answers.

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
    /// Show it cloaked, without the focus, and have its view say when it has painted.
    Paint {
        /// The page to send its view first.
        jump: Option<J>,
        /// It was never shown before.
        first: bool,
    },
    /// Show it to the user, focused.
    Show {
        /// It was never shown before, cloaked or not.
        first: bool,
        /// The view did not say in time that it was ready, or that it had painted.
        late: bool,
    },
    /// Send its view this page, then show it to the user, focused.
    SendAndShow(J),
    /// Send its view this page.
    Send(J),
    /// Nothing.
    Nothing,
}

/// How far the view of the address loaded last has come.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Stage {
    /// It may not listen yet.
    #[default]
    Loading,
    /// The same, and the window showed all the same: the wait was over.
    ShownEarly,
    /// It listens and has laid its page out, unseen.
    Ready,
    /// The window is cloaked while it paints.
    Painting,
    /// The window can show at once.
    Painted,
}

/// One window's requests and its view's state. `J` is a page its view can go to.
#[derive(Debug)]
pub(crate) struct Reveal<J> {
    stage: Stage,
    /// When the request that waits for the view was made.
    asked: Option<u64>,
    /// The page to send once the view listens.
    jump: Option<J>,
    /// It showed at least once, cloaked or not.
    shown: bool,
}

impl<J> Default for Reveal<J> {
    fn default() -> Reveal<J> {
        Reveal {
            stage: Stage::default(),
            asked: None,
            jump: None,
            shown: false,
        }
    }
}

impl<J> Reveal<J> {
    /// Somebody asks for the window at `now_ms`, on `jump` when given; the last page asked
    /// for wins, and a request without one keeps it.
    pub(crate) fn ask(&mut self, jump: Option<J>, now_ms: u64) -> Act<J> {
        match self.stage {
            Stage::Painted => match jump {
                Some(jump) => Act::SendAndShow(jump),
                None => self.show(false),
            },
            Stage::Painting => jump.map_or(Act::Nothing, Act::Send),
            Stage::Ready => {
                self.asked = Some(now_ms);
                self.paint(jump)
            }
            Stage::Loading | Stage::ShownEarly => {
                if jump.is_some() {
                    self.jump = jump;
                }
                if self.stage == Stage::ShownEarly {
                    // On screen or closed since. The page stays for `ready`.
                    return self.show(false);
                }
                self.asked.get_or_insert(now_ms);
                Act::Nothing
            }
        }
    }

    /// The view has laid its page out and listens.
    pub(crate) fn ready(&mut self) -> Act<J> {
        let jump = self.jump.take();
        match self.stage {
            Stage::Loading if self.asked.is_some() => self.paint(jump),
            Stage::Loading => {
                self.stage = Stage::Ready;
                Act::Nothing
            }
            Stage::ShownEarly => {
                self.stage = Stage::Painted;
                jump.map_or(Act::Nothing, Act::Send)
            }
            Stage::Ready | Stage::Painting | Stage::Painted => Act::Nothing,
        }
    }

    /// The view has painted since its window was shown cloaked.
    pub(crate) fn painted(&mut self) -> Act<J> {
        if self.stage != Stage::Painting {
            return Act::Nothing;
        }
        self.stage = Stage::Painted;
        self.asked = None;
        self.show(false)
    }

    /// Shows a window whose view stayed silent until its [`Reveal::deadline`]. A page not
    /// sent yet is kept: the view may not listen.
    pub(crate) fn tick(&mut self, now_ms: u64) -> Act<J> {
        if self.deadline().is_none_or(|at| now_ms < at) {
            return Act::Nothing;
        }
        self.asked = None;
        self.stage = match self.stage {
            Stage::Painting => Stage::Painted,
            _ => Stage::ShownEarly,
        };
        self.show(true)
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

    fn paint(&mut self, jump: Option<J>) -> Act<J> {
        self.stage = Stage::Painting;
        let first = self.first();
        Act::Paint { jump, first }
    }

    fn show(&mut self, late: bool) -> Act<J> {
        let first = self.first();
        Act::Show { first, late }
    }

    /// Whether the window shows now for the first time.
    fn first(&mut self) -> bool {
        !std::mem::replace(&mut self.shown, true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn show(first: bool, late: bool) -> Act<u8> {
        Act::Show { first, late }
    }

    fn paint(jump: Option<u8>, first: bool) -> Act<u8> {
        Act::Paint { jump, first }
    }

    /// A window whose view is ready, never shown.
    fn ready() -> Reveal<u8> {
        let mut r = Reveal::default();
        assert_eq!(r.ready(), Act::Nothing);
        r
    }

    /// A window that showed complete.
    fn painted() -> Reveal<u8> {
        let mut r = ready();
        r.ask(None, 0);
        assert_eq!(r.painted(), show(false, false));
        r
    }

    #[test]
    fn a_ready_window_is_painted_then_shown() {
        let mut r = ready();
        assert_eq!(r.ask(Some(1), 0), paint(Some(1), true));
        assert_eq!(r.painted(), show(false, false));
        assert_eq!(r.deadline(), None);
        assert_eq!(r.painted(), Act::Nothing);
    }

    #[test]
    fn a_painted_window_shows_at_once_on_the_page_asked_for() {
        let mut r = painted();
        assert_eq!(r.ask(None, 10), show(false, false));
        assert_eq!(r.ask(Some(1), 20), Act::SendAndShow(1));
        assert_eq!(r.deadline(), None);
    }

    #[test]
    fn a_request_waits_for_the_view() {
        let mut r = Reveal::default();
        assert_eq!(r.ask(Some(1), 0), Act::Nothing);
        assert_eq!(r.ready(), paint(Some(1), true));
        assert_eq!(r.painted(), show(false, false));
        assert_eq!(r.tick(READY_TIMEOUT_MS), Act::Nothing);
    }

    #[test]
    fn several_requests_paint_the_window_once_on_the_last_page() {
        let mut r = Reveal::default();
        for jump in [Some(1), Some(2), None] {
            assert_eq!(r.ask(jump, 0), Act::Nothing);
        }
        assert_eq!(r.ready(), paint(Some(2), true));
        assert_eq!(r.ready(), Act::Nothing);
    }

    #[test]
    fn asked_again_while_it_paints_it_only_changes_its_page() {
        let mut r = ready();
        r.ask(Some(1), 0);
        assert_eq!(r.ask(None, 10), Act::Nothing);
        assert_eq!(r.ask(Some(2), 20), Act::Send(2));
        assert_eq!(r.deadline(), Some(READY_TIMEOUT_MS));
        assert_eq!(r.painted(), show(false, false));
    }

    #[test]
    fn a_view_that_never_paints_shows_3_s_after_the_request() {
        let mut r = Reveal::default();
        r.ask(None, 0);
        assert_eq!(r.ready(), paint(None, true));
        assert_eq!(r.tick(2_999), Act::Nothing);
        assert_eq!(r.tick(3_000), show(false, true));
        assert_eq!(r.painted(), Act::Nothing);
        assert_eq!(r.ask(None, 4_000), show(false, false));
    }

    #[test]
    fn a_silent_view_shows_after_3_s_and_gets_its_page_once_it_listens() {
        let mut r = Reveal::default();
        r.ask(Some(1), 500);
        // Counted from the first request.
        r.ask(None, 2_000);
        assert_eq!(r.deadline(), Some(3_500));
        assert_eq!(r.tick(3_499), Act::Nothing);
        assert_eq!(r.tick(3_500), show(true, true));
        assert_eq!(r.deadline(), None);
        assert_eq!(r.tick(9_000), Act::Nothing);
        assert_eq!(r.ready(), Act::Send(1));
        assert_eq!(r.ask(None, 9_500), show(false, false));
    }

    #[test]
    fn a_late_view_without_a_page_changes_nothing() {
        let mut r = Reveal::default();
        r.ask(None, 0);
        assert_eq!(r.tick(3_000), show(true, true));
        assert_eq!(r.ready(), Act::Nothing);
    }

    #[test]
    fn asked_again_after_a_late_showing_it_shows_at_once_and_keeps_the_last_page() {
        let mut r = Reveal::default();
        r.ask(Some(1), 0);
        r.tick(3_000);
        assert_eq!(r.ask(Some(2), 4_000), show(false, false));
        assert_eq!(r.deadline(), None);
        assert_eq!(r.ready(), Act::Send(2));
    }

    #[test]
    fn ready_without_a_request_shows_nothing() {
        let mut r = ready();
        assert_eq!(r.deadline(), None);
        assert_eq!(r.tick(10_000), Act::Nothing);
        assert_eq!(r.painted(), Act::Nothing);
    }

    #[test]
    fn a_new_address_waits_for_a_new_ready_and_paints_again() {
        let mut r = painted();
        r.loading();
        assert_eq!(r.ask(None, 1_000), Act::Nothing);
        assert_eq!(r.deadline(), Some(4_000));
        assert_eq!(r.ready(), paint(None, false));
        // While it paints, and after a late showing.
        r.loading();
        assert_eq!(r.painted(), Act::Nothing);
        r.ask(None, 5_000);
        assert_eq!(r.tick(8_000), show(false, true));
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
        assert_eq!(r.ask(None, 4_000), paint(None, true));
    }
}
