//! When a media state is worth publishing.
//!
//! At once on a real change; never for a position that only moves on with playback; for a
//! seek at most once a second, and a seek held back by that second is published by
//! [`Throttle::trailing`] when the second ends. The view moves the bar on by itself.

use std::time::{Duration, Instant};

use berth_core::media::MediaState;

/// Least time between two publications that differ only by the position.
const POSITION_EVERY: Duration = Duration::from_secs(1);
/// A position this far from where the published one has moved to since is a seek.
const SEEK_MS: u64 = 1_500;

/// What to do with a state just reported.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Decision {
    /// Publish it now.
    Publish,
    /// A seek inside the one-second window: call [`Throttle::trailing`] after this delay.
    Later(Duration),
    /// Nothing worth publishing, or a trailing publication is already scheduled.
    Skip,
}

/// The latest state, the one published last and whether a trailing publication waits.
#[derive(Default)]
pub(super) struct Throttle {
    latest: Option<MediaState>,
    published: Option<(Option<MediaState>, Instant)>,
    trailing: bool,
}

impl Throttle {
    /// Records `state`, read at `at`, as the latest and says whether to publish it.
    pub(super) fn report(&mut self, state: Option<MediaState>, at: Instant) -> Decision {
        self.latest = state;
        match self.decide(at) {
            Decision::Later(_) if self.trailing => Decision::Skip,
            Decision::Later(wait) => {
                self.trailing = true;
                Decision::Later(wait)
            }
            decision => decision,
        }
    }

    /// The end of a one-second window: decides again on the latest state.
    pub(super) fn trailing(&mut self, at: Instant) -> Decision {
        let decision = self.decide(at);
        self.trailing = matches!(decision, Decision::Later(_));
        decision
    }

    /// Decides on the latest state; a publication makes it the published one.
    fn decide(&mut self, at: Instant) -> Decision {
        let decision = match &self.published {
            None => Decision::Publish,
            Some((last, when)) => decide(
                last.as_ref(),
                self.latest.as_ref(),
                at.saturating_duration_since(*when),
            ),
        };
        if decision == Decision::Publish {
            self.published = Some((self.latest.clone(), at));
        }
        decision
    }
}

/// What `new` is worth against `last`, published `since` ago.
fn decide(last: Option<&MediaState>, new: Option<&MediaState>, since: Duration) -> Decision {
    let (Some(last), Some(new)) = (last, new) else {
        return if last.is_some() == new.is_some() {
            Decision::Skip
        } else {
            Decision::Publish
        };
    };
    let same_but_position = MediaState {
        position_ms: new.position_ms,
        ..last.clone()
    };
    if same_but_position != *new {
        return Decision::Publish;
    }
    let moved = if last.playing {
        u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
    } else {
        0
    };
    let mut expected = last.position_ms.saturating_add(moved);
    if last.duration_ms > 0 {
        expected = expected.min(last.duration_ms);
    }
    if new.position_ms.abs_diff(expected) <= SEEK_MS {
        Decision::Skip
    } else if since >= POSITION_EVERY {
        Decision::Publish
    } else {
        Decision::Later(POSITION_EVERY - since)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(position_ms: u64, playing: bool) -> Option<MediaState> {
        Some(MediaState {
            title: "Teardrop".into(),
            artist: "Massive Attack".into(),
            playing,
            position_ms,
            duration_ms: 300_000,
            art_id: None,
        })
    }

    fn at(start: Instant, ms: u64) -> Instant {
        start + Duration::from_millis(ms)
    }

    #[test]
    fn the_first_state_and_any_change_but_the_position_are_published() {
        let start = Instant::now();
        let mut b = Throttle::default();
        assert_eq!(b.report(None, at(start, 0)), Decision::Publish);
        assert_eq!(b.report(None, at(start, 10)), Decision::Skip);
        assert_eq!(b.report(state(0, true), at(start, 20)), Decision::Publish);
        assert_eq!(b.report(state(10, false), at(start, 30)), Decision::Publish);
        let mut other = state(10, false);
        other.as_mut().unwrap().title = "Angel".into();
        assert_eq!(b.report(other, at(start, 40)), Decision::Publish);
        assert_eq!(b.report(None, at(start, 50)), Decision::Publish);
    }

    #[test]
    fn a_position_moving_with_playback_is_not_published() {
        let start = Instant::now();
        let mut b = Throttle::default();
        assert_eq!(
            b.report(state(10_000, true), at(start, 0)),
            Decision::Publish
        );
        assert_eq!(
            b.report(state(10_500, true), at(start, 500)),
            Decision::Skip
        );
        assert_eq!(
            b.report(state(15_200, true), at(start, 5_000)),
            Decision::Skip
        );
        assert_eq!(
            b.report(state(299_000, true), at(start, 289_000)),
            Decision::Skip
        );
        assert_eq!(
            b.report(state(300_000, true), at(start, 400_000)),
            Decision::Skip
        );
    }

    #[test]
    fn a_seek_after_the_window_is_published_at_once() {
        let start = Instant::now();
        let mut b = Throttle::default();
        assert_eq!(
            b.report(state(10_000, false), at(start, 0)),
            Decision::Publish
        );
        assert_eq!(
            b.report(state(60_000, false), at(start, 4_000)),
            Decision::Publish
        );
    }

    #[test]
    fn a_paused_seek_inside_the_window_is_published_when_it_ends() {
        let start = Instant::now();
        let mut b = Throttle::default();
        assert_eq!(
            b.report(state(10_000, false), at(start, 0)),
            Decision::Publish
        );
        let wait = b.report(state(60_000, false), at(start, 400));
        assert_eq!(wait, Decision::Later(Duration::from_millis(600)));
        // A second report inside the window does not schedule another one.
        assert_eq!(
            b.report(state(60_000, false), at(start, 600)),
            Decision::Skip
        );
        assert_eq!(b.trailing(at(start, 1_000)), Decision::Publish);
        // Published: the same state again is nothing new.
        assert_eq!(
            b.report(state(60_000, false), at(start, 3_000)),
            Decision::Skip
        );
    }

    #[test]
    fn a_trailing_publication_is_dropped_when_something_else_published_the_state() {
        let start = Instant::now();
        let mut b = Throttle::default();
        assert_eq!(
            b.report(state(10_000, false), at(start, 0)),
            Decision::Publish
        );
        assert!(matches!(
            b.report(state(60_000, false), at(start, 400)),
            Decision::Later(_)
        ));
        assert_eq!(
            b.report(state(60_000, true), at(start, 700)),
            Decision::Publish
        );
        assert_eq!(b.trailing(at(start, 1_000)), Decision::Skip);
        // The window is free again for the next seek.
        assert!(matches!(
            b.report(state(200_000, true), at(start, 1_200)),
            Decision::Later(_)
        ));
    }
}
