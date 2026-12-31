//! Waits for the Credential Manager to give back what was just changed in it.

use std::io;
use std::time::Duration;

/// Longest wait in all.
const LIMIT: Duration = Duration::from_secs(1);

/// The first wait; each is twice the one before, up to [`LONGEST`].
const FIRST: Duration = Duration::from_millis(1);
const LONGEST: Duration = Duration::from_millis(100);

/// Asks `seen` whether the change is there until it is, with a `wait` between two tries.
///
/// # Errors
/// After a second, always [`io::ErrorKind::TimedOut`]: with the last refusal of `seen`, or that
/// Windows still gives what was there before.
pub(super) fn settled(
    mut seen: impl FnMut() -> io::Result<bool>,
    mut wait: impl FnMut(Duration),
) -> io::Result<()> {
    let (mut next, mut waited) = (FIRST, Duration::ZERO);
    loop {
        let why = match seen() {
            Ok(true) => return Ok(()),
            Ok(false) => "still as before the change".to_owned(),
            Err(e) => e.to_string(),
        };
        let left = LIMIT.saturating_sub(waited);
        if left.is_zero() {
            return Err(io::Error::new(io::ErrorKind::TimedOut, why));
        }
        let time = next.min(left);
        wait(time);
        waited += time;
        next = (next * 2).min(LONGEST);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What `settled` answers when the tries give `answers`, then `last` for ever; how many tries
    /// there were, and how long it waited.
    fn run(answers: Vec<io::Result<bool>>, last: bool) -> (io::Result<()>, u32, Duration) {
        let (mut answers, mut tries, mut waited) = (answers.into_iter(), 0, Duration::ZERO);
        let result = settled(
            || {
                tries += 1;
                answers.next().unwrap_or(Ok(last))
            },
            |time| waited += time,
        );
        (result, tries, waited)
    }

    #[test]
    fn a_change_that_is_there_waits_for_nothing() {
        let (result, tries, waited) = run(Vec::new(), true);
        assert!(result.is_ok());
        assert_eq!((tries, waited), (1, Duration::ZERO));
    }

    #[test]
    fn a_late_change_is_asked_for_again_even_after_a_refusal() {
        let refusal = Err(io::Error::other("busy"));
        let (result, tries, waited) = run(vec![Ok(false), refusal, Ok(false)], true);
        assert!(result.is_ok());
        assert_eq!((tries, waited), (4, Duration::from_millis(7)));
    }

    #[test]
    fn a_change_that_never_comes_is_an_error_after_a_second() {
        let (result, tries, waited) = run(Vec::new(), false);
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::TimedOut);
        assert_eq!(waited, LIMIT);
        assert!(tries < 30, "{tries}");
    }

    #[test]
    fn a_refusal_that_stays_is_said() {
        let mut tries = 0;
        let refused = || {
            tries += 1;
            Err(io::Error::other("busy"))
        };
        let error = settled(refused, |_| ()).unwrap_err();
        assert_eq!(
            error.kind(),
            io::ErrorKind::TimedOut,
            "the change was taken"
        );
        assert_eq!(error.to_string(), "busy");
        assert!(tries > 1);
    }
}
