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
        /// Tells this painting from the earlier ones: the view gives it back.
        turn: u32,
    },
    /// Show it to the user, focused.
    Show {
        /// It was never shown before, cloaked or not.
        first: bool,
        /// What the view did not say in time, if anything.
        late: Option<Late>,
    },
    /// Send its view this page, then show it to the user, focused.
    SendAndShow(J),
    /// Send its view this page.
    Send(J),
    /// Nothing.
    Nothing,
}

/// What a window shown at its [`Reveal::deadline`] was still waiting for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Late {
    /// Its view to listen: it may have failed to load.
    NotReady,
    /// Its view, which listens, to paint.
    NotPainted,
}

impl Late {
    /// What the log says of it.
    pub(crate) fn line(self) -> &'static str {
        match self {
            Late::NotReady => "its view is not ready, shown anyway",
            Late::NotPainted => "its view is ready but has not painted, shown anyway",
        }
    }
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
    /// The window can show at once, on the page it has.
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
    /// The user sees it.
    seen: bool,
    /// The number of the last painting asked for.
    turn: u32,
}

impl<J> Default for Reveal<J> {
    fn default() -> Reveal<J> {
        Reveal {
            stage: Stage::default(),
            asked: None,
            jump: None,
            shown: false,
            seen: false,
            turn: 0,
        }
    }
}

impl<J> Reveal<J> {
    /// Somebody asks for the window at `now_ms`, on `jump` when given; the last page asked
    /// for wins, and a request without one keeps it.
    pub(crate) fn ask(&mut self, jump: Option<J>, now_ms: u64) -> Act<J> {
        match self.stage {
            Stage::Painted => match jump {
                Some(jump) if self.seen => Act::SendAndShow(jump),
                // The page it had is still in its last frame.
                Some(jump) => self.paint_since(now_ms, Some(jump)),
                None => self.show(None),
            },
            Stage::Painting if jump.is_none() => Act::Nothing,
            Stage::Painting | Stage::Ready => self.paint_since(now_ms, jump),
            Stage::Loading | Stage::ShownEarly => {
                if jump.is_some() {
                    self.jump = jump;
                }
                if self.stage == Stage::ShownEarly {
                    // On screen or closed since. The page stays for `ready`.
                    return self.show(None);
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
            Stage::ShownEarly if !self.seen => {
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

    /// The view has painted since its window was shown cloaked for `turn`. The answer to an
    /// earlier painting, whose page may be another, does not count.
    pub(crate) fn painted(&mut self, turn: u32) -> Act<J> {
        if self.stage != Stage::Painting || turn != self.turn {
            return Act::Nothing;
        }
        self.stage = Stage::Painted;
        self.asked = None;
        self.show(None)
    }

    /// The window was closed: a request under way is dropped.
    pub(crate) fn hidden(&mut self) {
        self.seen = false;
        self.asked = None;
        self.jump = None;
        if self.stage == Stage::Painting {
            self.stage = Stage::Ready;
        }
    }

    /// Shows a window whose view stayed silent until its [`Reveal::deadline`]. A page not
    /// sent yet is kept: the view may not listen.
    pub(crate) fn tick(&mut self, now_ms: u64) -> Act<J> {
        if self.deadline().is_none_or(|at| now_ms < at) {
            return Act::Nothing;
        }
        self.asked = None;
        let (stage, late) = match self.stage {
            Stage::Painting => (Stage::Painted, Late::NotPainted),
            _ => (Stage::ShownEarly, Late::NotReady),
        };
        self.stage = stage;
        self.show(Some(late))
    }

    /// A new address starts loading: its view is not ready, and a request still waiting was
    /// for the address before.
    pub(crate) fn loading(&mut self) {
        *self = Reveal {
            shown: self.shown,
            turn: self.turn,
            ..Reveal::default()
        };
    }

    /// When [`Reveal::tick`] has something to do, if anything.
    pub(crate) fn deadline(&self) -> Option<u64> {
        self.asked.map(|at| at + READY_TIMEOUT_MS)
    }

    /// [`Reveal::paint`] for a request made at `now_ms`, unless an earlier one still waits.
    fn paint_since(&mut self, now_ms: u64, jump: Option<J>) -> Act<J> {
        self.asked.get_or_insert(now_ms);
        self.paint(jump)
    }

    fn paint(&mut self, jump: Option<J>) -> Act<J> {
        self.stage = Stage::Painting;
        self.turn = self.turn.wrapping_add(1);
        Act::Paint {
            jump,
            first: self.first(),
            turn: self.turn,
        }
    }

    fn show(&mut self, late: Option<Late>) -> Act<J> {
        self.seen = true;
        Act::Show {
            first: self.first(),
            late,
        }
    }

    /// Whether the window shows now for the first time.
    fn first(&mut self) -> bool {
        !std::mem::replace(&mut self.shown, true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn show(first: bool, late: Option<Late>) -> Act<u8> {
        Act::Show { first, late }
    }

    fn paint(jump: Option<u8>, first: bool, turn: u32) -> Act<u8> {
        Act::Paint { jump, first, turn }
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
        assert_eq!(r.painted(1), show(false, None));
        r
    }

    #[test]
    fn a_ready_window_is_painted_then_shown() {
        let mut r = ready();
        assert_eq!(r.ask(Some(1), 0), paint(Some(1), true, 1));
        assert_eq!(r.painted(1), show(false, None));
        assert_eq!(r.deadline(), None);
        assert_eq!(r.painted(1), Act::Nothing);
    }

    #[test]
    fn a_painted_window_shows_at_once_on_the_page_asked_for() {
        let mut r = painted();
        assert_eq!(r.ask(None, 10), show(false, None));
        assert_eq!(r.ask(Some(1), 20), Act::SendAndShow(1));
        assert_eq!(r.deadline(), None);
    }

    #[test]
    fn a_request_waits_for_the_view() {
        let mut r = Reveal::default();
        assert_eq!(r.ask(Some(1), 0), Act::Nothing);
        assert_eq!(r.ready(), paint(Some(1), true, 1));
        assert_eq!(r.painted(1), show(false, None));
        assert_eq!(r.tick(READY_TIMEOUT_MS), Act::Nothing);
    }

    #[test]
    fn several_requests_paint_the_window_once_on_the_last_page() {
        let mut r = Reveal::default();
        for jump in [Some(1), Some(2), None] {
            assert_eq!(r.ask(jump, 0), Act::Nothing);
        }
        assert_eq!(r.ready(), paint(Some(2), true, 1));
        assert_eq!(r.ready(), Act::Nothing);
    }

    #[test]
    fn another_page_asked_while_it_paints_is_painted_too() {
        let mut r = ready();
        r.ask(Some(1), 0);
        assert_eq!(r.ask(None, 10), Act::Nothing);
        assert_eq!(r.ask(Some(2), 20), paint(Some(2), false, 2));
        assert_eq!(r.deadline(), Some(READY_TIMEOUT_MS));
        assert_eq!(r.painted(1), Act::Nothing);
        assert_eq!(r.painted(2), show(false, None));
    }

    #[test]
    fn reopened_on_another_page_it_never_shows_the_one_before() {
        let mut r = painted();
        r.hidden();
        assert_eq!(r.ask(Some(1), 5_000), paint(Some(1), false, 2));
        assert_eq!(r.deadline(), Some(8_000));
        assert_eq!(r.painted(2), show(false, None));
        // Without a page, it is the page it had: at once.
        r.hidden();
        assert_eq!(r.ask(None, 9_000), show(false, None));
    }

    #[test]
    fn a_late_answer_for_an_earlier_showing_does_not_count() {
        let mut r = ready();
        r.ask(None, 0);
        r.tick(3_000);
        r.hidden();
        assert_eq!(r.ask(Some(1), 4_000), paint(Some(1), false, 2));
        assert_eq!(r.painted(1), Act::Nothing);
        assert_eq!(r.painted(2), show(false, None));
    }

    #[test]
    fn closing_drops_the_request_under_way() {
        // Waiting for the view.
        let mut r = Reveal::default();
        r.ask(Some(1), 0);
        r.hidden();
        assert_eq!(r.deadline(), None);
        assert_eq!(r.tick(3_000), Act::Nothing);
        assert_eq!(r.ready(), Act::Nothing);
        // Painting.
        assert_eq!(r.ask(Some(1), 4_000), paint(Some(1), true, 1));
        r.hidden();
        assert_eq!(r.painted(1), Act::Nothing);
        assert_eq!(r.tick(9_000), Act::Nothing);
        assert_eq!(r.ask(None, 9_000), paint(None, false, 2));
    }

    #[test]
    fn a_view_ready_after_its_early_window_was_closed_still_has_to_paint() {
        let mut r = Reveal::default();
        r.ask(Some(1), 0);
        r.tick(3_000);
        r.hidden();
        assert_eq!(r.ready(), Act::Nothing);
        assert_eq!(r.ask(None, 5_000), paint(None, false, 1));
    }

    #[test]
    fn a_view_that_never_paints_shows_3_s_after_the_request() {
        let mut r = Reveal::default();
        r.ask(None, 0);
        assert_eq!(r.ready(), paint(None, true, 1));
        assert_eq!(r.tick(2_999), Act::Nothing);
        assert_eq!(r.tick(3_000), show(false, Some(Late::NotPainted)));
        assert_eq!(r.painted(1), Act::Nothing);
        assert_eq!(r.ask(None, 4_000), show(false, None));
    }

    #[test]
    fn a_silent_view_shows_after_3_s_and_gets_its_page_once_it_listens() {
        let mut r = Reveal::default();
        r.ask(Some(1), 500);
        // Counted from the first request.
        r.ask(None, 2_000);
        assert_eq!(r.deadline(), Some(3_500));
        assert_eq!(r.tick(3_499), Act::Nothing);
        assert_eq!(r.tick(3_500), show(true, Some(Late::NotReady)));
        assert_eq!(r.deadline(), None);
        assert_eq!(r.tick(9_000), Act::Nothing);
        assert_eq!(r.ready(), Act::Send(1));
        assert_eq!(r.ask(None, 9_500), show(false, None));
    }

    #[test]
    fn a_late_view_without_a_page_changes_nothing() {
        let mut r = Reveal::default();
        r.ask(None, 0);
        assert_eq!(r.tick(3_000), show(true, Some(Late::NotReady)));
        assert_eq!(r.ready(), Act::Nothing);
    }

    #[test]
    fn asked_again_after_a_late_showing_it_shows_at_once_and_keeps_the_last_page() {
        let mut r = Reveal::default();
        r.ask(Some(1), 0);
        r.tick(3_000);
        assert_eq!(r.ask(Some(2), 4_000), show(false, None));
        assert_eq!(r.deadline(), None);
        assert_eq!(r.ready(), Act::Send(2));
    }

    #[test]
    fn ready_without_a_request_shows_nothing() {
        let mut r = ready();
        assert_eq!(r.deadline(), None);
        assert_eq!(r.tick(10_000), Act::Nothing);
        assert_eq!(r.painted(1), Act::Nothing);
    }

    #[test]
    fn a_new_address_waits_for_a_new_ready_and_paints_again() {
        let mut r = painted();
        r.loading();
        assert_eq!(r.ask(None, 1_000), Act::Nothing);
        assert_eq!(r.deadline(), Some(4_000));
        assert_eq!(r.ready(), paint(None, false, 2));
        // While it paints, and after a late showing.
        r.loading();
        assert_eq!(r.painted(2), Act::Nothing);
        r.ask(None, 5_000);
        assert_eq!(r.tick(8_000), show(false, Some(Late::NotReady)));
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
        assert_eq!(r.ask(None, 4_000), paint(None, true, 1));
    }
}
