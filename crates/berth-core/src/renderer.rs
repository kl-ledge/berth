//! What to do when the renderer that Berth's windows share ends or freezes. Nothing here is
//! WebView2's: it is told what happened and answers how to repair it.
//!
//! Every window of a renderer says that it ended, almost together: it is one failure. Three close
//! failures, or a hidden page that never loads, end the sharing until Berth's next start: more
//! memory, but windows that hold.

use std::time::{Duration, Instant};

pub mod tickets;

/// How long the reports of one failure may take to come, its repair included.
const SAME_FAILURE: Duration = Duration::from_secs(3);

/// Failures this close count together.
const CLOSE: Duration = Duration::from_secs(120);

/// How many close failures end the sharing.
const TOO_MANY: usize = 3;

/// The longest the hidden page may take to load.
const LOADING: Duration = Duration::from_secs(10);

/// The longest silence of a page that holds.
const SILENCE: Duration = Duration::from_secs(10);

/// Ticks come every second: a longer gap is the PC's sleep, or a Berth that was held up.
const GAP: Duration = Duration::from_secs(5);

/// Whether the light windows share one renderer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sharing {
    /// One renderer for all of them.
    Shared,
    /// Each its own, until Berth's next start.
    Separate,
}

/// What a failure calls for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Repair {
    /// Nothing: no failure, or one already being repaired.
    Nothing,
    /// The windows stay, and load their pages again.
    Reload,
    /// The windows are made again: their browser is gone.
    Rebuild,
    /// The windows are made again, each with its own renderer.
    Separate,
    /// Berth leaves, which gives the native taskbar back: no window of it holds.
    Quit,
}

/// The close failures, oldest first.
#[derive(Debug, Default)]
struct Failures(Vec<Instant>);

impl Failures {
    /// One more at `now`: whether they are too many.
    fn add(&mut self, now: Instant) -> bool {
        self.0
            .retain(|one| now.saturating_duration_since(*one) < CLOSE);
        self.0.push(now);
        self.0.len() >= TOO_MANY
    }
}

/// A page with a renderer of its own, which is loaded again when it fails.
#[derive(Debug, Default)]
pub struct Lone(Failures);

impl Lone {
    /// Its page failed at `now`: whether to load it again, or to leave one that only fails.
    pub fn failed(&mut self, now: Instant) -> bool {
        !self.0.add(now)
    }
}

/// The life of the shared renderer.
#[derive(Debug)]
pub struct Renderer {
    sharing: Sharing,
    /// Since when the hidden page loads; `None` once it is there.
    loading: Option<Instant>,
    /// When it last gave a sign of life.
    heard: Instant,
    ticked: Instant,
    failures: Failures,
    /// Whether the last failure took the browser too.
    browser_gone: bool,
}

impl Renderer {
    /// A renderer whose hidden page starts to load at `now`.
    #[must_use]
    pub fn new(now: Instant) -> Self {
        Self {
            sharing: Sharing::Shared,
            loading: Some(now),
            heard: now,
            ticked: now,
            failures: Failures::default(),
            browser_gone: false,
        }
    }

    /// As [`Renderer::new`], for a Berth that started again after `failures` close failures.
    #[must_use]
    pub fn resumed(failures: usize, now: Instant) -> Self {
        Self {
            failures: Failures(vec![now; failures]),
            ..Self::new(now)
        }
    }

    /// How many close failures there were, as of the last one.
    #[must_use]
    pub fn failures(&self) -> usize {
        self.failures.0.len()
    }

    /// No renderer is shared, from now on.
    pub fn give_up(&mut self) {
        self.separate();
    }

    /// Whether the windows share it.
    #[must_use]
    pub fn sharing(&self) -> Sharing {
        self.sharing
    }

    /// The hidden page is there, for the first time or again.
    pub fn loaded(&mut self, now: Instant) {
        self.loading = None;
        self.heard = now;
    }

    /// The hidden page gave a sign of life.
    pub fn answered(&mut self, now: Instant) {
        self.heard = now;
    }

    /// A window says that the process of its page ended, or the `whole_browser`.
    pub fn failed(&mut self, whole_browser: bool, now: Instant) -> Repair {
        if self.sharing == Sharing::Separate {
            return self.failed_apart(whole_browser, now);
        }
        let last = self.failures.0.last();
        if last.is_some_and(|last| now.saturating_duration_since(*last) < SAME_FAILURE) {
            // The browser took its pages with it, and only now says so: reloading is no use.
            if whole_browser && !std::mem::replace(&mut self.browser_gone, true) {
                self.loading = Some(now);
                return Repair::Rebuild;
            }
            return Repair::Nothing;
        }
        let too_many = self.failures.add(now);
        self.browser_gone = whole_browser;
        self.loading = Some(now);
        if too_many {
            return self.separate();
        }
        if whole_browser {
            Repair::Rebuild
        } else {
            Repair::Reload
        }
    }

    /// As [`Renderer::failed`] with nothing shared: only the browser is everybody's, and with
    /// one that keeps ending there is no Berth to show.
    fn failed_apart(&mut self, whole_browser: bool, now: Instant) -> Repair {
        if !whole_browser || std::mem::replace(&mut self.browser_gone, true) {
            return Repair::Nothing;
        }
        if self.failures.add(now) {
            Repair::Quit
        } else {
            Repair::Rebuild
        }
    }

    /// To call every second: whether the page takes too long to load or to answer.
    pub fn tick(&mut self, now: Instant) -> Repair {
        let slept = now.saturating_duration_since(self.ticked) > GAP;
        self.ticked = now;
        if self.sharing == Sharing::Separate {
            return Repair::Nothing;
        }
        if slept {
            self.heard = now;
            self.loading = self.loading.map(|_| now);
            return Repair::Nothing;
        }
        match self.loading {
            Some(since) if now.saturating_duration_since(since) >= LOADING => self.separate(),
            None if now.saturating_duration_since(self.heard) >= SILENCE => self.failed(false, now),
            _ => Repair::Nothing,
        }
    }

    fn separate(&mut self) -> Repair {
        self.sharing = Sharing::Separate;
        self.loading = None;
        self.browser_gone = false;
        Repair::Separate
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(start: Instant, seconds: u64) -> Instant {
        start + Duration::from_secs(seconds)
    }

    /// A renderer whose page is there.
    fn steady() -> (Renderer, Instant) {
        let now = Instant::now();
        let mut renderer = Renderer::new(now);
        renderer.loaded(now);
        (renderer, now)
    }

    /// Ticks each second from `from` to `to`, a page that answers or not. Returns what was asked.
    fn run(r: &mut Renderer, start: Instant, from: u64, to: u64, answers: bool) -> Vec<Repair> {
        let mut asked = Vec::new();
        for second in from..=to {
            if answers {
                r.answered(at(start, second));
            }
            let repair = r.tick(at(start, second));
            if repair != Repair::Nothing {
                asked.push(repair);
            }
        }
        asked
    }

    #[test]
    fn one_failure_reloads() {
        let (mut r, now) = steady();
        assert_eq!(r.failed(false, at(now, 5)), Repair::Reload);
        assert_eq!(r.sharing(), Sharing::Shared);
    }

    #[test]
    fn a_dead_browser_rebuilds() {
        let (mut r, now) = steady();
        assert_eq!(r.failed(true, at(now, 5)), Repair::Rebuild);
        assert_eq!(r.sharing(), Sharing::Shared);
    }

    #[test]
    fn the_same_failure_said_by_many_windows_counts_once() {
        let (mut r, now) = steady();
        let said: Vec<_> = (0..18_u64)
            .map(|n| r.failed(false, at(now, 5) + Duration::from_millis(50 * n)))
            .collect();
        assert_eq!(said[0], Repair::Reload);
        assert!(said[1..].iter().all(|one| *one == Repair::Nothing));
        r.loaded(at(now, 7));
        assert_eq!(
            r.failed(false, at(now, 60)),
            Repair::Reload,
            "the second one"
        );
    }

    #[test]
    fn a_browser_that_ends_after_its_page_still_rebuilds() {
        let (mut r, now) = steady();
        assert_eq!(r.failed(false, at(now, 5)), Repair::Reload);
        assert_eq!(r.failed(true, at(now, 6)), Repair::Rebuild);
        assert_eq!(r.failed(true, at(now, 6)), Repair::Nothing);
        r.loaded(at(now, 7));
        assert_eq!(
            r.failed(false, at(now, 60)),
            Repair::Reload,
            "one failure so far"
        );
    }

    #[test]
    fn three_failures_in_two_minutes_separate() {
        let (mut r, now) = steady();
        for second in [0, 50] {
            assert_eq!(r.failed(false, at(now, second)), Repair::Reload);
            r.loaded(at(now, second + 1));
        }
        assert_eq!(r.failed(false, at(now, 110)), Repair::Separate);
        assert_eq!(r.sharing(), Sharing::Separate);
        assert_eq!(
            r.failed(false, at(now, 500)),
            Repair::Nothing,
            "nothing is shared"
        );
        assert_eq!(run(&mut r, now, 501, 600, false), []);
        assert_eq!(r.sharing(), Sharing::Separate);
    }

    #[test]
    fn failures_far_apart_never_separate() {
        let (mut r, now) = steady();
        for n in 0..10 {
            assert_eq!(r.failed(false, at(now, n * 61)), Repair::Reload);
            r.loaded(at(now, n * 61 + 1));
        }
    }

    #[test]
    fn a_host_that_never_loads_separates() {
        let now = Instant::now();
        let mut r = Renderer::new(now);
        assert_eq!(run(&mut r, now, 1, 9, false), []);
        assert_eq!(r.tick(at(now, 10)), Repair::Separate);
        assert_eq!(r.sharing(), Sharing::Separate);
    }

    #[test]
    fn a_host_that_does_not_come_back_separates() {
        let (mut r, now) = steady();
        r.failed(false, at(now, 1));
        assert_eq!(run(&mut r, now, 2, 11, false), [Repair::Separate]);
    }

    #[test]
    fn ten_silent_seconds_are_a_failure() {
        let (mut r, now) = steady();
        assert_eq!(run(&mut r, now, 1, 30, true), []);
        assert_eq!(run(&mut r, now, 31, 39, false), []);
        assert_eq!(r.tick(at(now, 40)), Repair::Reload);
        assert_eq!(r.tick(at(now, 41)), Repair::Nothing, "being repaired");
    }

    #[test]
    fn a_sleep_is_not_silence() {
        let (mut r, now) = steady();
        assert_eq!(run(&mut r, now, 1, 8, false), []);
        assert_eq!(r.tick(at(now, 4000)), Repair::Nothing);
        assert_eq!(run(&mut r, now, 4001, 4009, false), []);
        assert_eq!(
            r.tick(at(now, 4010)),
            Repair::Reload,
            "silent since it woke up"
        );
    }

    #[test]
    fn a_sleep_while_the_page_loads_gives_it_its_time_again() {
        let now = Instant::now();
        let mut r = Renderer::new(now);
        assert_eq!(r.tick(at(now, 4000)), Repair::Nothing);
        assert_eq!(run(&mut r, now, 4001, 4009, false), []);
        assert_eq!(r.tick(at(now, 4010)), Repair::Separate);
    }

    #[test]
    fn failures_before_a_new_start_still_count() {
        let now = Instant::now();
        let mut r = Renderer::resumed(2, now);
        assert_eq!(r.failures(), 2);
        r.loaded(now);
        assert_eq!(r.failed(true, at(now, 100)), Repair::Separate);

        let mut r = Renderer::resumed(2, now);
        r.loaded(now);
        assert_eq!(r.failed(true, at(now, 130)), Repair::Rebuild, "long after");
        assert_eq!(r.failures(), 1);
    }

    #[test]
    fn separate_windows_come_back_from_a_dead_browser_but_not_for_ever() {
        let now = Instant::now();
        for (before, repair) in [
            (0, Repair::Rebuild),
            (1, Repair::Rebuild),
            (2, Repair::Quit),
        ] {
            let mut r = Renderer::resumed(before, now);
            r.give_up();
            assert_eq!(r.failed(false, now), Repair::Nothing, "not shared");
            assert_eq!(r.failed(true, at(now, 5)), repair, "after {before}");
            assert_eq!(
                r.failed(true, at(now, 5)),
                Repair::Nothing,
                "said by another"
            );
            assert_eq!(r.sharing(), Sharing::Separate);
        }
    }

    #[test]
    fn a_lone_page_is_brought_back_twice() {
        let now = Instant::now();
        let mut page = Lone::default();
        assert!(page.failed(now));
        assert!(page.failed(at(now, 10)));
        assert!(!page.failed(at(now, 20)), "it only fails");
        assert!(page.failed(at(now, 200)), "another day");
    }
}
