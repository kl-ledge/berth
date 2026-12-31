//! The windows that wait for the hidden page to open their page, and those it opened.
//!
//! The hidden page asks for a window by its address alone. A ticket in that address says which
//! one it is for: it is used once, and one given up no longer opens anything.

use std::collections::HashSet;

/// The name of the ticket in an address.
const NAME: &str = "berth-window";

/// A window that waits for its page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ticket {
    /// What the address carries.
    pub number: u64,
    /// The window.
    pub label: String,
    /// Its page, below the app's address.
    pub path: String,
}

/// The windows that share the renderer.
#[derive(Debug, Default)]
pub struct Tickets {
    last: u64,
    waiting: Vec<Ticket>,
    served: HashSet<String>,
}

impl Ticket {
    /// The address the hidden page opens, from the app's root.
    #[must_use]
    pub fn address(&self) -> String {
        let and = if self.path.contains('?') { '&' } else { '?' };
        format!("/{}{and}{NAME}={}", self.path, self.number)
    }
}

/// The ticket among the `pairs` of an address's query.
pub fn number_in<N: AsRef<str>, V: AsRef<str>>(
    pairs: impl IntoIterator<Item = (N, V)>,
) -> Option<u64> {
    let mut pairs = pairs.into_iter();
    let (_, number) = pairs.find(|(name, _)| name.as_ref() == NAME)?;
    number.as_ref().parse().ok()
}

impl Tickets {
    /// The window `label` waits for the page at `path`. A ticket it had before is void.
    pub fn ask(&mut self, label: impl Into<String>, path: impl Into<String>) -> u64 {
        let label = label.into();
        self.waiting.retain(|one| one.label != label);
        self.served.remove(&label);
        self.last += 1;
        self.waiting.push(Ticket {
            number: self.last,
            label,
            path: path.into(),
        });
        self.last
    }

    /// Those that wait, oldest first.
    #[must_use]
    pub fn waiting(&self) -> &[Ticket] {
        &self.waiting
    }

    /// The window that waits with ticket `number`.
    #[must_use]
    pub fn waiting_for(&self, number: u64) -> Option<&Ticket> {
        self.waiting.iter().find(|one| one.number == number)
    }

    /// Uses ticket `number`: the window whose page it opens, once.
    pub fn take(&mut self, number: u64) -> Option<String> {
        let label = self.give_up(number)?.label;
        self.served.insert(label.clone());
        Some(label)
    }

    /// Ticket `number` no longer opens anything.
    pub fn give_up(&mut self, number: u64) -> Option<Ticket> {
        let at = self.waiting.iter().position(|one| one.number == number)?;
        Some(self.waiting.remove(at))
    }

    /// Whether the page of the window `label` runs in the shared renderer.
    #[must_use]
    pub fn is_served(&self, label: &str) -> bool {
        self.served.contains(label)
    }

    /// Whether a page was ever opened.
    #[must_use]
    pub fn any_served(&self) -> bool {
        !self.served.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ticket_is_used_once() {
        let mut tickets = Tickets::default();
        let number = tickets.ask("bar-1", "index.html?view=bar");
        assert!(!tickets.is_served("bar-1"));
        assert_eq!(tickets.take(number), Some("bar-1".to_owned()));
        assert!(tickets.is_served("bar-1"));
        assert_eq!(tickets.take(number), None);
        assert_eq!(tickets.take(99), None, "never given");
    }

    #[test]
    fn a_window_made_again_has_a_new_ticket_and_the_old_one_is_void() {
        let mut tickets = Tickets::default();
        let old = tickets.ask("menu", "a");
        let new = tickets.ask("menu", "b");
        assert_eq!(tickets.take(old), None);
        assert_eq!(tickets.take(new), Some("menu".to_owned()));
        tickets.ask("menu", "c");
        assert!(!tickets.is_served("menu"), "its page is another one");
    }

    #[test]
    fn those_that_wait_are_listed_until_served_or_given_up() {
        let mut tickets = Tickets::default();
        let numbers: Vec<_> = ["a", "b", "c"].map(|l| tickets.ask(l, "page")).to_vec();
        tickets.take(numbers[0]);
        tickets.give_up(numbers[1]);
        let left: Vec<_> = tickets.waiting().iter().map(|t| t.label.clone()).collect();
        assert_eq!(left, ["c"]);
        assert_eq!(tickets.waiting_for(numbers[2]).unwrap().path, "page");
        assert!(tickets.waiting_for(numbers[1]).is_none());
        assert_eq!(tickets.take(numbers[1]), None);
    }

    #[test]
    fn nobody_is_served_before_the_first_page() {
        let mut tickets = Tickets::default();
        assert!(!tickets.any_served());
        let number = tickets.ask("a", "page");
        assert!(!tickets.any_served());
        tickets.take(number);
        assert!(tickets.any_served());
    }

    #[test]
    fn the_address_carries_the_ticket() {
        let ticket = |path: &str| Ticket {
            number: 7,
            label: "dock-1".into(),
            path: path.into(),
        };
        assert_eq!(
            ticket("index.html?view=dock").address(),
            "/index.html?view=dock&berth-window=7"
        );
        assert_eq!(ticket("index.html").address(), "/index.html?berth-window=7");
        assert_eq!(
            number_in([("view", "dock"), ("berth-window", "7")]),
            Some(7)
        );
        assert_eq!(number_in([("berth-window", "x")]), None);
        assert_eq!(number_in([("view", "dock")]), None);
    }
}
