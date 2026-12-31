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

/// How many beats the hidden page has, once asked, to get a page there.
const LATE: u32 = 10;

/// A window whose page is not there yet.
#[derive(Debug)]
struct Page {
    ticket: Ticket,
    /// The beats since the hidden page was asked for it.
    asked: Option<u32>,
    /// Whether the hidden page's request came: the window is given to it.
    taken: bool,
}

/// The pages that did not come in time.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Late {
    /// The hidden page's request never came: the window can load its page itself.
    pub waiting: Vec<Ticket>,
    /// A window given to the hidden page stays empty.
    pub opening: bool,
}

/// The windows that share the renderer.
#[derive(Debug, Default)]
pub struct Tickets {
    last: u64,
    coming: Vec<Page>,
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
        self.coming.retain(|one| one.ticket.label != label);
        self.served.remove(&label);
        self.last += 1;
        self.coming.push(Page {
            ticket: Ticket {
                number: self.last,
                label,
                path: path.into(),
            },
            asked: None,
            taken: false,
        });
        self.last
    }

    /// Those that wait for the hidden page's request, oldest first.
    #[must_use]
    pub fn waiting(&self) -> Vec<Ticket> {
        let waiting = self.coming.iter().filter(|one| !one.taken);
        waiting.map(|one| one.ticket.clone()).collect()
    }

    /// The window that waits with ticket `number`.
    #[must_use]
    pub fn waiting_for(&self, number: u64) -> Option<&Ticket> {
        let mut waiting = self.coming.iter().filter(|one| !one.taken);
        let one = waiting.find(|one| one.ticket.number == number)?;
        Some(&one.ticket)
    }

    /// The hidden page was asked to open the page of ticket `number`: its time runs.
    pub fn asked(&mut self, number: u64) {
        if let Some(one) = self.coming.iter_mut().find(|p| p.ticket.number == number) {
            one.asked = Some(0);
        }
    }

    /// Uses ticket `number`: the window whose page it opens, once.
    pub fn take(&mut self, number: u64) -> Option<String> {
        let mut waiting = self.coming.iter_mut().filter(|one| !one.taken);
        let one = waiting.find(|one| one.ticket.number == number)?;
        one.taken = true;
        one.asked = one.asked.or(Some(0));
        Some(one.ticket.label.clone())
    }

    /// Ticket `number` no longer opens anything.
    pub fn give_up(&mut self, number: u64) -> Option<Ticket> {
        self.waiting_for(number)?;
        let at = self.coming.iter().position(|p| p.ticket.number == number)?;
        Some(self.coming.remove(at).ticket)
    }

    /// The page of the window `label` is there.
    pub fn arrived(&mut self, label: &str) {
        let taken = |one: &Page| one.taken && one.ticket.label == label;
        if let Some(at) = self.coming.iter().position(taken) {
            self.coming.remove(at);
            self.served.insert(label.to_owned());
        }
    }

    /// A second in which the hidden page could answer: what should be there by now. Those that
    /// wait are no longer waited for, nor are the windows that no longer exist.
    pub fn beat(&mut self, exists: impl Fn(&str) -> bool) -> Late {
        self.coming
            .retain(|one| one.asked.is_none() || exists(&one.ticket.label));
        for beats in self.coming.iter_mut().filter_map(|one| one.asked.as_mut()) {
            *beats += 1;
        }
        let late = |one: &Page| one.asked.is_some_and(|beats| beats >= LATE);
        let opening = self.coming.iter().any(|one| late(one) && one.taken);
        let (out, left): (Vec<_>, _) = std::mem::take(&mut self.coming)
            .into_iter()
            .partition(|one| late(one) && !one.taken);
        self.coming = left;
        Late {
            waiting: out.into_iter().map(|one| one.ticket).collect(),
            opening,
        }
    }

    /// Whether a window is given to the hidden page and its page is not there. When the renderer
    /// ends just then, WebView2 loses the scripts of that window: it is of no more use.
    #[must_use]
    pub fn any_opening(&self) -> bool {
        self.coming.iter().any(|one| one.taken)
    }

    /// Whether the page of the window `label` runs in the shared renderer, or is about to.
    #[must_use]
    pub fn is_served(&self, label: &str) -> bool {
        let coming = |one: &Page| one.taken && one.ticket.label == label;
        self.served.contains(label) || self.coming.iter().any(coming)
    }

    /// Whether a page ever came.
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
        assert!(!tickets.any_served(), "only asked for");
        tickets.arrived("a");
        assert!(tickets.any_served());
    }

    #[test]
    fn a_page_that_never_comes_is_late_after_ten_beats() {
        let mut tickets = Tickets::default();
        let numbers = ["refused", "blank", "there", "gone", "unasked"].map(|l| tickets.ask(l, l));
        for number in &numbers[..4] {
            tickets.asked(*number);
        }
        tickets.take(numbers[1]);
        tickets.take(numbers[2]);
        tickets.arrived("there");
        let exists = |label: &str| label != "gone";
        for _ in 0..9 {
            assert_eq!(tickets.beat(exists), Late::default());
        }
        let late = tickets.beat(exists);
        let refused: Vec<_> = late.waiting.into_iter().map(|t| t.path).collect();
        assert_eq!(refused, ["refused"]);
        assert!(late.opening, "blank");
        assert_eq!(tickets.beat(exists).waiting, [], "said once");
        assert_eq!(tickets.waiting().len(), 1, "unasked");
    }

    #[test]
    fn a_page_is_opening_until_it_arrives() {
        let mut tickets = Tickets::default();
        let number = tickets.ask("menu", "page");
        tickets.asked(number);
        assert!(!tickets.any_opening());
        tickets.take(number);
        assert!(tickets.any_opening());
        assert!(tickets.is_served("menu"), "its end is the shared one's");
        tickets.arrived("other");
        assert!(tickets.any_opening());
        tickets.arrived("menu");
        assert!(!tickets.any_opening() && tickets.is_served("menu"));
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
