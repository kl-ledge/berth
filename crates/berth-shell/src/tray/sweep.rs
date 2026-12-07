//! Which icons an Explorer restart left behind: marked at the restart, seen again when
//! their application sends them, dropped when still unseen after the icons were asked for
//! and their owner window is gone.
//!
//! The applications answer Explorer's own `TaskbarCreated` first, then Berth's. Some answer
//! only the first (integration bench 2: 12 hidden icons, then 11 after a forget-all), so an
//! icon seen since the restart is kept even when it does not answer Berth. An application
//! alive but slow, or one that never answers, keeps its icon too: only a gone owner window
//! proves the icon dead. Pure: the caller says which owners are alive.

use std::collections::HashMap;

use super::TrayIconId;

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
pub(super) struct Sweep {
    /// `None` outside a sweep.
    asked: Option<bool>,
    icons: HashMap<TrayIconId, Seen>,
}

/// What a finished sweep found.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Swept {
    /// Icons not sent since the restart whose owner window is gone.
    pub gone: Vec<TrayIconId>,
    /// Icons kept without answering Berth: sent only before Berth asked, or not sent since
    /// the restart by an owner window still alive.
    pub silent: Vec<TrayIconId>,
}

impl Sweep {
    /// Starts a sweep over `icons`, the icons known at the restart. A sweep under way goes
    /// on with the icons it already marks.
    pub(super) fn restart(&mut self, icons: impl IntoIterator<Item = TrayIconId>) {
        if self.asked.is_none() {
            self.asked = Some(false);
            self.icons = icons.into_iter().map(|id| (id, Seen::Before)).collect();
        }
    }

    /// Berth asked the applications for their icons.
    pub(super) fn asked(&mut self) {
        if self.asked.is_some() {
            self.asked = Some(true);
        }
    }

    /// An application sent icon `id`.
    pub(super) fn seen(&mut self, id: TrayIconId) {
        let now = match self.asked {
            None => return,
            Some(false) => Seen::AfterRestart,
            Some(true) => Seen::AfterAsking,
        };
        self.icons.insert(id, now);
    }

    /// Icon `id` was removed by its application.
    pub(super) fn removed(&mut self, id: TrayIconId) {
        self.icons.remove(&id);
    }

    /// Ends the sweep; nothing outside one. `owner_alive` says whether an icon's owner
    /// window still exists.
    pub(super) fn finish(&mut self, owner_alive: impl Fn(&TrayIconId) -> bool) -> Swept {
        self.asked = None;
        let mut swept = Swept::default();
        for (id, seen) in self.icons.drain() {
            match seen {
                Seen::Before if !owner_alive(&id) => swept.gone.push(id),
                Seen::Before | Seen::AfterRestart => swept.silent.push(id),
                Seen::AfterAsking => {}
            }
        }
        swept.gone.sort_by_key(|id| (id.window, id.uid));
        swept.silent.sort_by_key(|id| (id.window, id.uid));
        swept
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(uid: u32) -> TrayIconId {
        TrayIconId { window: 1, uid }
    }

    fn all_gone(_: &TrayIconId) -> bool {
        false
    }

    #[test]
    fn an_icon_sent_only_to_explorer_after_the_restart_is_kept() {
        let mut sweep = Sweep::default();
        sweep.restart([id(1), id(2), id(3)]);
        sweep.seen(id(1));
        sweep.asked();
        sweep.seen(id(2));
        assert_eq!(
            sweep.finish(all_gone),
            Swept {
                gone: vec![id(3)],
                silent: vec![id(1)]
            }
        );
    }

    #[test]
    fn an_unanswered_icon_is_kept_while_its_owner_window_lives() {
        let mut sweep = Sweep::default();
        sweep.restart([id(1), TrayIconId { window: 2, uid: 1 }]);
        sweep.asked();
        let alive = |icon: &TrayIconId| icon.window == 1;
        assert_eq!(
            sweep.finish(alive),
            Swept {
                gone: vec![TrayIconId { window: 2, uid: 1 }],
                silent: vec![id(1)]
            }
        );
    }

    #[test]
    fn an_icon_new_since_the_restart_is_never_gone() {
        let mut sweep = Sweep::default();
        sweep.restart([]);
        sweep.seen(id(7));
        sweep.asked();
        assert_eq!(sweep.finish(all_gone).gone, vec![]);
    }

    #[test]
    fn a_removed_icon_is_not_reported() {
        let mut sweep = Sweep::default();
        sweep.restart([id(1)]);
        sweep.removed(id(1));
        sweep.asked();
        assert_eq!(sweep.finish(all_gone), Swept::default());
    }

    #[test]
    fn nothing_is_swept_outside_a_restart() {
        let mut sweep = Sweep::default();
        sweep.seen(id(1));
        assert_eq!(sweep.finish(all_gone), Swept::default());
        sweep.restart([id(1)]);
        sweep.asked();
        assert_eq!(sweep.finish(all_gone).gone, vec![id(1)]);
        assert_eq!(sweep.finish(all_gone), Swept::default());
    }
}
