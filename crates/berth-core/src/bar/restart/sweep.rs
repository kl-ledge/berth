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
}

impl Sweep {
    /// Starts a sweep over `icons`, the icons known at the restart; `no_callback` are the
    /// identities of those without a callback. A sweep under way goes on with what it
    /// already marks.
    pub fn restart(
        &mut self,
        icons: impl IntoIterator<Item = IconId>,
        no_callback: impl IntoIterator<Item = String>,
    ) {
        if self.asked.is_none() {
            self.asked = Some(false);
            self.icons = icons.into_iter().map(|id| (id, Seen::Before)).collect();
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

    /// The icons among `known` (id, identity, clickable) re-added with a callback before
    /// the restart was seen: clickable, and sharing their identity with an unclickable one.
    pub fn early_re_adds(known: &[(IconId, String, bool)]) -> Vec<IconId> {
        known
            .iter()
            .filter(|(_, identity, clickable)| {
                *clickable
                    && known
                        .iter()
                        .any(|(_, other, other_clickable)| !other_clickable && other == identity)
            })
            .map(|(id, _, _)| *id)
            .collect()
    }

    /// Whether a sweep is under way.
    pub fn active(&self) -> bool {
        self.asked.is_some()
    }

    /// The phase a call for `id` falls in, or `None` when no sweep is under way.
    ///
    /// Read it before [`Sweep::seen`] or [`Sweep::left`]: the first call for an icon,
    /// before Berth asks, is [`Phase::Before`]; a later call in that same stretch is
    /// [`Phase::AfterRestart`]; once Berth has asked, every call is [`Phase::AfterAsking`].
    pub fn phase(&self, id: IconId) -> Option<Phase> {
        match self.asked {
            None => None,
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
        let now = match self.asked {
            None => return,
            Some(false) => Seen::AfterRestart,
            Some(true) => Seen::AfterAsking,
        };
        self.icons.insert(id, now);
    }

    /// Icon `id`, named `name`, was removed or hidden by its application.
    pub fn left(&mut self, id: IconId, name: String) {
        if self.asked.is_some() {
            self.icons.remove(&id);
            push_once(&mut self.left, name);
        }
    }

    /// An icon named `name` was met for the first time without a callback.
    pub fn unclickable(&mut self, name: String) {
        if self.asked.is_some() {
            push_once(&mut self.unclickable, name);
        }
    }

    /// Ends the sweep; nothing outside one. `owner_alive` says whether an icon's owner
    /// window still exists.
    pub fn finish(&mut self, owner_alive: impl Fn(&IconId) -> bool) -> Swept {
        self.asked = None;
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
        swept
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
