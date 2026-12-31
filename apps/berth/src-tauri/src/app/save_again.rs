//! Writing the settings again after Windows refused.

use std::time::Duration;

/// The wait before the first try; it doubles after each.
const FIRST_WAIT: Duration = Duration::from_secs(1);

/// After that many, about four minutes, the next change of a setting writes them.
const TRIES: u32 = 8;

/// Calls `write` until it succeeds, `sleep` waiting longer and longer between two tries.
pub fn until_written(mut sleep: impl FnMut(Duration), mut write: impl FnMut() -> bool) -> bool {
    (0..TRIES).any(|tried| {
        sleep(FIRST_WAIT * 2_u32.pow(tried));
        write()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The seconds waited, and whether a disk that refuses `refusals` times was written.
    fn waits(refusals: usize) -> (Vec<u64>, bool) {
        let (mut waited, mut asked) = (Vec::new(), 0);
        let written = until_written(
            |wait| waited.push(wait.as_secs()),
            || {
                asked += 1;
                asked > refusals
            },
        );
        (waited, written)
    }

    #[test]
    fn it_tries_until_the_disk_accepts_and_not_for_ever() {
        assert_eq!(waits(0), (vec![1], true));
        assert_eq!(waits(2), (vec![1, 2, 4], true));
        assert_eq!(waits(99), (vec![1, 2, 4, 8, 16, 32, 64, 128], false));
    }
}
