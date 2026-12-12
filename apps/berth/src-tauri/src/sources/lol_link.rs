//! How the League source follows the client: the link state, the one log line
//! each change deserves, and when the profile is asked again.
//!
//! Pure: `run` in `lol.rs` feeds it what it saw and the time that passed. It
//! does not read the lockfile, the clock or the network itself.

use std::time::Duration;

use berth_core::lol::PROFILE_STEP;

/// How the client was last found.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Link {
    /// Not running, or not answering.
    Closed,
    /// Answering, and its profile reads.
    Open,
    /// Answering, but this route gave an HTTP error or a body that does not parse.
    Refusing(&'static str),
}

/// What one look at the client found.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Seen {
    /// No client, or it does not answer (a lockfile left by a dead client too).
    Gone,
    /// The client answered and the profile parsed.
    Answered,
    /// The client answered, but this route gave an HTTP error or a body that
    /// does not parse.
    Refused(&'static str),
    /// The client runs; nothing was asked this time.
    Idle,
}

/// What `run` does after a look: the new link, the one log line a change
/// deserves, and whether the shown profile must be republished as not live.
#[derive(Debug, PartialEq)]
pub(super) struct Step {
    pub(super) next: Link,
    pub(super) notice: Option<String>,
    pub(super) republish_stale: bool,
}

/// The state transition of `run`: a log line only when the state changes, never
/// per attempt.
pub(super) fn transition(prev: &Link, seen: &Seen) -> Step {
    let step = |next: Link, notice: Option<String>, republish_stale: bool| Step {
        next,
        notice,
        republish_stale,
    };
    match (prev, seen) {
        (Link::Closed, Seen::Gone) => step(Link::Closed, None, false),
        (_, Seen::Gone) => step(Link::Closed, Some("lol: client gone".into()), true),
        (Link::Closed, Seen::Answered) => step(Link::Open, Some("lol: client found".into()), false),
        (Link::Refusing(_), Seen::Answered) => {
            step(Link::Open, Some("lol: profile reads again".into()), false)
        }
        (Link::Refusing(was), Seen::Refused(route)) if was == route => {
            step(prev.clone(), None, false)
        }
        (Link::Closed, Seen::Refused(route)) => step(
            Link::Refusing(route),
            Some(format!("lol: client found, route {route} refused")),
            false,
        ),
        (_, Seen::Refused(route)) => step(
            Link::Refusing(route),
            Some(format!("lol: route {route} refused")),
            false,
        ),
        (_, Seen::Answered | Seen::Idle) => step(prev.clone(), None, false),
    }
}

/// The pauses between refreshes while the client refuses a route: right after
/// it starts, some routes answer an error for a while. The last one repeats.
const RETRY_STEPS: [Duration; 4] = [
    Duration::from_secs(5),
    Duration::from_secs(15),
    Duration::from_secs(30),
    Duration::from_secs(60),
];

/// How many refreshes in a row were refused, after one that saw `seen`.
pub(super) fn refusals_after(refusals: u32, seen: &Seen) -> u32 {
    match seen {
        Seen::Refused(_) => refusals.saturating_add(1),
        Seen::Answered | Seen::Gone => 0,
        Seen::Idle => refusals,
    }
}

/// The pause after the last refresh before the next one, given the link it
/// left and how many refreshes in a row were refused.
pub(super) fn pause(link: &Link, refusals: u32) -> Duration {
    match link {
        Link::Closed => Duration::ZERO,
        Link::Open => PROFILE_STEP,
        Link::Refusing(_) => {
            let at = usize::try_from(refusals.saturating_sub(1)).unwrap_or(usize::MAX);
            RETRY_STEPS
                .get(at)
                .or(RETRY_STEPS.last())
                .copied()
                .unwrap_or(PROFILE_STEP)
        }
    }
}

/// Whether the profile is asked on this look: at once when no refresh was made
/// yet or the lockfile changed (a client restart, maybe another account), else
/// once [`pause`] has passed since the last refresh.
pub(super) fn due(
    link: &Link,
    refusals: u32,
    since_last: Option<Duration>,
    lock_changed: bool,
) -> bool {
    lock_changed || since_last.is_none_or(|since| since >= pause(link, refusals))
}

#[cfg(test)]
mod tests {
    use berth_core::lol::PROCESS_STEP;

    use super::*;

    /// Runs `seen` through [`transition`] and returns the log lines and the
    /// number of stale republications.
    fn replay(seens: &[Seen]) -> (Vec<String>, usize) {
        let mut link = Link::Closed;
        let (mut lines, mut stale) = (Vec::new(), 0);
        for seen in seens {
            let step = transition(&link, seen);
            lines.extend(step.notice);
            stale += usize::from(step.republish_stale);
            link = step.next;
        }
        (lines, stale)
    }

    #[test]
    fn a_lockfile_with_a_dead_client_is_a_closed_client_logged_once() {
        // The lockfile is there, the connection is refused: `look` says Gone each time.
        let (lines, stale) = replay(&[
            Seen::Gone,
            Seen::Gone,
            Seen::Answered,
            Seen::Idle,
            Seen::Gone,
            Seen::Gone,
            Seen::Gone,
        ]);
        assert_eq!(lines, ["lol: client found", "lol: client gone"]);
        assert_eq!(stale, 1);
    }

    #[test]
    fn a_closed_client_from_the_start_logs_nothing_and_keeps_the_cached_view() {
        assert_eq!(replay(&[Seen::Gone, Seen::Gone]), (Vec::new(), 0));
    }

    #[test]
    fn a_refused_route_is_logged_once_with_its_name() {
        let (lines, stale) = replay(&[
            Seen::Answered,
            Seen::Refused("ranked"),
            Seen::Refused("ranked"),
            Seen::Refused("matches"),
            Seen::Answered,
        ]);
        assert_eq!(
            lines,
            [
                "lol: client found",
                "lol: route ranked refused",
                "lol: route matches refused",
                "lol: profile reads again",
            ]
        );
        assert_eq!(stale, 0);
    }

    #[test]
    fn a_client_first_seen_refusing_is_a_found_client() {
        let (lines, stale) = replay(&[
            Seen::Gone,
            Seen::Refused("summoner"),
            Seen::Refused("summoner"),
            Seen::Answered,
        ]);
        assert_eq!(
            lines,
            [
                "lol: client found, route summoner refused",
                "lol: profile reads again",
            ]
        );
        assert_eq!(stale, 0);
    }

    /// Plays the source's loop on a clock that moves by [`PROCESS_STEP`]: on each
    /// look where a refresh is due, the next answer of `answers` is taken (the
    /// last one repeats). `changes` are the look times, in seconds, at which the
    /// lockfile differs from the stored one. Returns the times, in seconds, of
    /// the refreshes made before `until`.
    fn attempts(answers: &[Seen], changes: &[u64], until: u64) -> Vec<u64> {
        let (mut link, mut refusals, mut last) = (Link::Closed, 0, None::<u64>);
        let (mut made, mut next) = (Vec::new(), answers.iter());
        let mut held = Seen::Gone;
        let mut now = 0;
        while now < until {
            let since = last.map(|at| Duration::from_secs(now - at));
            let seen = if due(&link, refusals, since, changes.contains(&now)) {
                held = next.next().cloned().unwrap_or(held);
                made.push(now);
                last = Some(now);
                held.clone()
            } else {
                Seen::Idle
            };
            refusals = refusals_after(refusals, &seen);
            link = transition(&link, &seen).next;
            now += PROCESS_STEP.as_secs();
        }
        made
    }

    #[test]
    fn a_closed_client_is_looked_for_at_every_step() {
        assert_eq!(attempts(&[Seen::Gone], &[], 20), [0, 5, 10, 15]);
    }

    #[test]
    fn an_answering_client_is_asked_again_after_the_profile_step() {
        let step = PROFILE_STEP.as_secs();
        assert_eq!(
            attempts(&[Seen::Answered], &[], 2 * step + 1),
            [0, step, 2 * step]
        );
    }

    #[test]
    fn a_refusing_client_is_retried_at_5_15_30_then_60_seconds() {
        let refused = Seen::Refused("summoner");
        let answers = [
            refused.clone(),
            refused.clone(),
            refused.clone(),
            refused.clone(),
            refused.clone(),
            Seen::Answered,
        ];
        let step = PROFILE_STEP.as_secs();
        assert_eq!(
            attempts(&answers, &[], 170 + step + 1),
            [0, 5, 20, 50, 110, 170, 170 + step]
        );
    }

    #[test]
    fn a_new_lockfile_asks_at_once() {
        assert_eq!(attempts(&[Seen::Answered], &[30], 100), [0, 30]);
    }
}
