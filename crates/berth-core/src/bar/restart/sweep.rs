//! Which icons an Explorer restart left behind: marked at the restart, seen again when
//! their application sends them, dropped when still unseen after the icons were asked for
//! and their owner window is gone.
//!
//! The applications answer Explorer's own `TaskbarCreated` first, then Berth's. Some answer
//! only the first (integration bench 2: 12 hidden icons, then 11 after a forget-all), so an
//! icon seen since the restart is kept even when it does not answer Berth. An application
//! alive but slow, or one that never answers, keeps its icon too: only a gone owner window
//! proves the icon dead. Pure: the caller says which owners are alive.
//!
//! An icon can also leave Berth's list during a restart without being swept: its
//! application removes or hides it, or sends it again from a new window without a callback.
//! Those are named too, so that the run log accounts for every icon the list lost.
//!
//! A listed icon known at the restart that its application removes or hides, and does not
//! send again before the sweep ends, is asked for once more (B0 trace of #12: `msrdc.exe`
//! removes its icon after Berth's broadcast and never adds it back, while other
//! applications remove then add within 50 ms). It stays listed meanwhile. A short final
//! check then drops those still not sent: there is no third ask and no sweep after it.
//!
//! Windows' volume and Security icons reach Berth only as `NIM_MODIFY`, without a callback,
//! while Explorer runs; after a restart they send `NIM_ADD` with one (final acceptance
//! A′). Such an icon is held out of the list, so that a restart leaves the list as it was.
//! Outside a restart, an icon that gives its callback late is listed.

use std::collections::{HashMap, HashSet};

use super::rules::stale;
use super::{IconId, TrayCommand};

/// Where a call sits in a sweep, for the restart trace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// The icon had not been sent since the restart, and Berth has not asked yet.
    Before,
    /// The icon was already sent since the restart, and Berth has not asked yet.
    AfterRestart,
    /// Berth has asked the applications for their icons.
    AfterAsking,
    /// The sweep is over and Berth asked the owners of the icons that left once more.
    AfterAskingAgain,
}

/// When an icon was last sent, relative to the restart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Seen {
    /// Not since the restart.
    Before,
    /// Since the restart, before Berth asked.
    AfterRestart,
    /// Since Berth asked.
    AfterAsking,
}

/// The icons of a restart being swept.
#[derive(Debug, Default)]
pub struct Sweep {
    /// `None` outside a sweep.
    asked: Option<bool>,
    icons: HashMap<IconId, Seen>,
    /// The icons known at the restart.
    known: HashSet<IconId>,
    /// Listed icons known at the restart that their application took away, not sent since.
    left_ids: HashSet<IconId>,
    /// The icons asked for once more, not sent since; `None` outside the final check.
    retry: Option<HashSet<IconId>>,
    left: Vec<String>,
    unclickable: Vec<String>,
    /// Identities of the icons known without a callback at the restart.
    no_callback: HashSet<String>,
    held: Vec<String>,
}

/// What a finished sweep found.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Swept {
    /// Icons not sent since the restart whose owner window is gone.
    pub gone: Vec<IconId>,
    /// Icons kept without answering Berth: sent only before Berth asked, or not sent since
    /// the restart by an owner window still alive.
    pub silent: Vec<IconId>,
    /// Names of the icons their application removed or hid during the sweep.
    pub left: Vec<String>,
    /// Names of the icons met during the sweep without a callback, which Berth does not
    /// list.
    pub unclickable: Vec<String>,
    /// Names of the icons held out of the list (see [`Sweep::hold`]).
    pub held: Vec<String>,
    /// Listed icons their application took away and did not send again, whose owner
    /// window lives: asked for once more, sorted by window then `uID`.
    pub retry: Vec<IconId>,
}

impl Swept {
    /// The owner windows of [`Swept::retry`], each once, in order.
    pub fn windows_to_ask(&self) -> Vec<isize> {
        let mut windows: Vec<isize> = self.retry.iter().map(|id| id.window).collect();
        windows.dedup();
        windows
    }
}

impl Sweep {
    /// Starts a sweep over `icons`, the icons known at the restart; `no_callback` are the
    /// identities of those without a callback. A sweep under way goes on with what it
    /// already marks. Icons still awaited from a second ask stay awaited: the new sweep
    /// asks for them again at its end, unless their application sends them.
    pub fn restart(
        &mut self,
        icons: impl IntoIterator<Item = IconId>,
        no_callback: impl IntoIterator<Item = String>,
    ) {
        if self.asked.is_none() {
            self.asked = Some(false);
            self.left_ids = self.retry.take().unwrap_or_default();
            self.known = icons.into_iter().collect();
            self.icons = self
                .known
                .iter()
                .filter(|id| !self.left_ids.contains(id))
                .map(|id| (*id, Seen::Before))
                .collect();
            self.no_callback = no_callback.into_iter().collect();
            self.left.clear();
            self.unclickable.clear();
            self.held.clear();
        }
    }

    /// Whether an icon of identity `identity`, named `name`, that just got `command` and
    /// now has a callback (`has_callback`) is held out of the list: a `NIM_ADD` during a
    /// restart, giving a callback to an icon known without one.
    pub fn hold(
        &mut self,
        identity: &str,
        command: TrayCommand,
        has_callback: bool,
        name: String,
    ) -> bool {
        let hold = self.asked.is_some()
            && command == TrayCommand::Add
            && has_callback
            && self.no_callback.contains(identity);
        if hold {
            push_once(&mut self.held, name);
        }
        hold
    }

    /// Whether a sweep is under way.
    pub fn active(&self) -> bool {
        self.asked.is_some()
    }

    /// Whether icons asked for once more are awaited (see [`Sweep::finish_retry`]).
    pub fn retrying(&self) -> bool {
        self.retry.is_some()
    }

    /// The phase a call for `id` falls in, or `None` when neither a sweep nor its final
    /// check is under way.
    ///
    /// Read it before [`Sweep::seen`] or [`Sweep::left`]: the first call for an icon,
    /// before Berth asks, is [`Phase::Before`]; a later call in that same stretch is
    /// [`Phase::AfterRestart`]; once Berth has asked, every call is [`Phase::AfterAsking`];
    /// after the sweep, until the final check, [`Phase::AfterAskingAgain`].
    pub fn phase(&self, id: IconId) -> Option<Phase> {
        match self.asked {
            None => self.retry.as_ref().map(|_| Phase::AfterAskingAgain),
            Some(true) => Some(Phase::AfterAsking),
            Some(false) => match self.icons.get(&id) {
                Some(Seen::AfterRestart | Seen::AfterAsking) => Some(Phase::AfterRestart),
                _ => Some(Phase::Before),
            },
        }
    }

    /// Berth asked the applications for their icons.
    pub fn asked(&mut self) {
        if self.asked.is_some() {
            self.asked = Some(true);
        }
    }

    /// An application sent icon `id`.
    pub fn seen(&mut self, id: IconId) {
        if let Some(retry) = &mut self.retry {
            retry.remove(&id);
        }
        self.left_ids.remove(&id);
        let now = match self.asked {
            None => return,
            Some(false) => Seen::AfterRestart,
            Some(true) => Seen::AfterAsking,
        };
        self.icons.insert(id, now);
    }

    /// Icon `id`, named `name`, was removed or hidden by its application; `listed` says
    /// whether Berth listed it just before (visible, with a callback, not held).
    ///
    /// Returns whether the caller keeps the icon listed: an icon listed and known at the
    /// restart is asked for once more when the sweep ends, unless its application sends it
    /// first; an icon already asked for once more stays listed until the final check.
    pub fn left(&mut self, id: IconId, name: String, listed: bool) -> bool {
        if self.asked.is_none() {
            return self.retry.as_ref().is_some_and(|retry| retry.contains(&id));
        }
        self.icons.remove(&id);
        push_once(&mut self.left, name);
        let keep = listed && self.known.contains(&id);
        if keep {
            self.left_ids.insert(id);
        } else {
            // Hidden while listed, then removed: the application meant it, ask nothing.
            self.left_ids.remove(&id);
        }
        keep
    }

    /// An icon named `name` was met for the first time without a callback.
    pub fn unclickable(&mut self, name: String) {
        if self.asked.is_some() {
            push_once(&mut self.unclickable, name);
        }
    }

    /// Ends the sweep; nothing outside one. `owner_alive` says whether an icon's owner
    /// window still exists.
    ///
    /// The icons that left and were not sent again are in [`Swept::retry`] when their
    /// owner window lives, in [`Swept::gone`] otherwise. A non-empty retry starts the final
    /// check: the caller asks those owners once more, then calls [`Sweep::finish_retry`].
    pub fn finish(&mut self, owner_alive: impl Fn(&IconId) -> bool) -> Swept {
        if self.asked.is_none() {
            return Swept::default();
        }
        self.asked = None;
        self.known.clear();
        let mut swept = Swept {
            left: std::mem::take(&mut self.left),
            unclickable: std::mem::take(&mut self.unclickable),
            held: std::mem::take(&mut self.held),
            ..Swept::default()
        };
        let icons = std::mem::take(&mut self.icons);
        let before = icons
            .iter()
            .filter_map(|(id, seen)| (*seen == Seen::Before).then_some(*id));
        swept.gone = stale(before, &owner_alive);
        let gone: HashSet<IconId> = swept.gone.iter().copied().collect();
        for (id, seen) in icons {
            if matches!(seen, Seen::Before | Seen::AfterRestart) && !gone.contains(&id) {
                swept.silent.push(id);
            }
        }
        swept.silent.sort_by_key(|id| (id.window, id.uid));
        let left_ids = std::mem::take(&mut self.left_ids);
        let (retry, left_gone): (Vec<IconId>, Vec<IconId>) =
            left_ids.into_iter().partition(&owner_alive);
        swept.gone.extend(left_gone);
        swept.gone.sort_by_key(|id| (id.window, id.uid));
        swept.retry = retry;
        swept.retry.sort_by_key(|id| (id.window, id.uid));
        if !swept.retry.is_empty() {
            self.retry = Some(swept.retry.iter().copied().collect());
        }
        swept
    }

    /// Ends the final check after the second ask: returns the icons asked for once more
    /// that their application did not send, sorted by window then `uID`, for the caller
    /// to drop. Nothing is asked again after it; empty outside a final check.
    pub fn finish_retry(&mut self) -> Vec<IconId> {
        let mut dropped: Vec<IconId> = self.retry.take().into_iter().flatten().collect();
        dropped.sort_by_key(|id| (id.window, id.uid));
        dropped
    }
}

/// Adds `name` to `names` unless it is there: an icon toggled in a loop is named once.
fn push_once(names: &mut Vec<String>, name: String) {
    if !names.contains(&name) {
        names.push(name);
    }
}

#[cfg(test)]
#[path = "sweep_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "sweep_retry_tests.rs"]
mod retry_tests;
