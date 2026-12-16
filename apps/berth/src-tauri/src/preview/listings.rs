//! The order of the readings of the panel's windows.
//!
//! Each reading runs on a blocking task of its own, and two asked one after the other may
//! come back the other way round: the older one would put back the card of a window closed
//! since, until the next change. It counts them; it reads nothing.

/// Numbers the readings as they are asked, and tells which answers still count.
#[derive(Debug, Default)]
pub struct Listings {
    /// Number of the last reading asked.
    asked: u64,
    /// Number of the last reading taken, or given up.
    taken: u64,
}

impl Listings {
    /// The number of a new reading.
    pub fn ask(&mut self) -> u64 {
        self.asked += 1;
        self.asked
    }

    /// Gives up every reading asked so far: the panel closes, or moves to another app.
    pub fn give_up(&mut self) {
        self.taken = self.asked;
    }

    /// Whether the answer to reading `number` counts: not once one asked after it was
    /// taken, nor once it was given up.
    pub fn take(&mut self, number: u64) -> bool {
        let counts = number > self.taken;
        if counts {
            self.taken = number;
        }
        counts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readings_that_come_back_in_order_all_count() {
        let mut listings = Listings::default();
        let (first, second) = (listings.ask(), listings.ask());
        assert!(listings.take(first));
        assert!(listings.take(second));
    }

    #[test]
    fn a_reading_asked_before_the_last_one_taken_is_dropped() {
        let mut listings = Listings::default();
        let (first, second) = (listings.ask(), listings.ask());
        assert!(listings.take(second));
        assert!(!listings.take(first));
        let third = listings.ask();
        assert!(listings.take(third));
    }

    #[test]
    fn a_reading_given_up_is_dropped() {
        let mut listings = Listings::default();
        let before = listings.ask();
        listings.give_up();
        let after = listings.ask();
        assert!(!listings.take(before));
        assert!(listings.take(after));
    }
}
