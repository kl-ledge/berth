//! What the Mercedes tile shows: the view of the last reading (or of the
//! disk cache), and the preheat state Berth knows better than the car while a
//! command is on its way or has just ended.

use std::time::{Duration, Instant};

use berth_core::mercedes::{waiting_view, MercedesView, Preheat, ViewState};

use crate::sources::Publisher;

/// How long `sending` stays after the car finished a command, waiting for a
/// reading that shows the new state (spec, « Préchauffage »).
pub(super) const SENDING_HOLD: Duration = Duration::from_secs(60);
/// How long `failed` stays when no click comes first.
pub(super) const FAILED_HOLD: Duration = Duration::from_secs(5 * 60);

/// The preheat state to show in place of the car's, from the override set at
/// some instant: `failed` for [`FAILED_HOLD`], `sending` for [`SENDING_HOLD`],
/// then `None` (the car's own value).
pub(super) fn preheat_shown(
    override_set_at: Option<(Preheat, Instant)>,
    now: Instant,
) -> Option<Preheat> {
    let (preheat, at) = override_set_at?;
    let hold = match preheat {
        Preheat::Sending => SENDING_HOLD,
        Preheat::Failed => FAILED_HOLD,
        Preheat::Off | Preheat::On => return Some(preheat),
    };
    (now.saturating_duration_since(at) < hold).then_some(preheat)
}

/// The tile's view as the source knows it.
#[derive(Default)]
pub(super) struct Shown {
    /// The view of the last reading, of the cache, or the unset or reauth
    /// one; `None` until the source first runs.
    pub base: Option<MercedesView>,
    /// The preheat state set by the last command, and when.
    pub preheat: Option<(Preheat, Instant)>,
    /// Whether a command is on its way: `sending`, with no time limit but
    /// the command's own deadlines.
    pub in_flight: bool,
    /// When the car was last read.
    pub last_read: Option<Instant>,
    /// The view last published, so that the same one is not sent again.
    published: Option<MercedesView>,
}

impl Shown {
    /// The view to publish at `now`: the base, with the preheat override when
    /// the values can be shown.
    pub fn view(&self, now: Instant) -> Option<MercedesView> {
        let mut view = self.base.clone()?;
        if view.state == ViewState::Ready {
            let known = if self.in_flight {
                Some(Preheat::Sending)
            } else {
                preheat_shown(self.preheat, now)
            };
            if known.is_some() {
                view.preheat = known;
            }
        }
        Some(view)
    }

    /// Publishes the view at `now` when it differs from the last one published.
    pub fn publish(&mut self, publisher: &Publisher, now: Instant) {
        let Some(view) = self.view(now) else {
            return;
        };
        if self.published.as_ref() == Some(&view) {
            return;
        }
        if let Ok(value) = serde_json::to_value(&view) {
            publisher.publish(value);
            self.published = Some(view);
        }
    }

    /// The view of the disk cache, or the unset one. The preheat state it
    /// was saved with is dropped: an « on » of before the restart may be long
    /// over, and the next reading gives the car's own.
    pub fn load(&mut self, cached: Option<MercedesView>) {
        self.base = Some(
            cached.map_or_else(berth_core::mercedes::unset_view, |view| MercedesView {
                preheat: None,
                ..view
            }),
        );
    }

    /// Signed in with `car` chosen: a « Reconnecte-toi » left from before
    /// the new sign-in shows its values as ready, so that a failed first
    /// reading does not ask to sign in again; with no values yet, « Relevé en
    /// attente » for that car.
    pub fn signed_in(&mut self, car: &str) {
        let Some(base) = self.base.as_mut() else {
            return;
        };
        match base.state {
            ViewState::Reauth => base.state = ViewState::Ready,
            ViewState::Unset => *base = waiting_view(car),
            ViewState::Waiting if base.car != car => base.car = car.to_owned(),
            ViewState::Waiting | ViewState::Ready => {}
        }
    }

    /// A reading failed: while still waiting for values, « Pas de réponse »;
    /// values already shown stay as they are.
    pub fn read_failed(&mut self) {
        if let Some(base) = self.base.as_mut().filter(|b| b.state == ViewState::Waiting) {
            base.unreachable = true;
        }
    }

    /// Forgets the view last published, so that the next one goes out even
    /// when it is the same (no view wanted it meanwhile).
    pub fn forget_published(&mut self) {
        self.published = None;
    }
}

#[cfg(test)]
mod tests {
    use berth_core::mercedes::{reauth, unset_view, waiting_view};

    use super::*;

    fn ready() -> MercedesView {
        MercedesView {
            state: ViewState::Ready,
            soc: Some(72),
            preheat: Some(Preheat::Off),
            preheat_available: true,
            ..unset_view()
        }
    }

    #[test]
    fn preheat_shown() {
        let now = Instant::now() + Duration::from_secs(3600);
        let ago = |s: u64| now - Duration::from_secs(s);
        assert_eq!(
            super::preheat_shown(Some((Preheat::Failed, ago(4 * 60))), now),
            Some(Preheat::Failed)
        );
        assert_eq!(
            super::preheat_shown(Some((Preheat::Failed, ago(6 * 60))), now),
            None
        );
        assert_eq!(
            super::preheat_shown(Some((Preheat::Sending, ago(70))), now),
            None
        );
        assert_eq!(
            super::preheat_shown(Some((Preheat::Sending, ago(30))), now),
            Some(Preheat::Sending)
        );
        assert_eq!(super::preheat_shown(None, now), None);
    }

    #[test]
    fn a_command_on_its_way_shows_sending_however_long_it_takes() {
        let now = Instant::now() + Duration::from_secs(3600);
        let shown = Shown {
            base: Some(ready()),
            preheat: Some((Preheat::Failed, now - Duration::from_secs(10 * 60))),
            in_flight: true,
            ..Shown::default()
        };
        assert_eq!(shown.view(now).unwrap().preheat, Some(Preheat::Sending));
    }

    #[test]
    fn the_override_wins_over_the_car_then_the_car_comes_back() {
        let now = Instant::now() + Duration::from_secs(3600);
        let mut shown = Shown {
            base: Some(ready()),
            preheat: Some((Preheat::Failed, now - Duration::from_secs(60))),
            ..Shown::default()
        };
        assert_eq!(shown.view(now).unwrap().preheat, Some(Preheat::Failed));
        shown.preheat = Some((Preheat::Failed, now - Duration::from_secs(6 * 60)));
        assert_eq!(shown.view(now).unwrap().preheat, Some(Preheat::Off));
    }

    #[test]
    fn a_signed_in_account_never_shows_reconnect() {
        let now = Instant::now();
        let mut shown = Shown {
            base: Some(reauth(ready())),
            ..Shown::default()
        };
        shown.signed_in("EQA 250+");
        let view = shown.view(now).unwrap();
        assert_eq!((view.state, view.soc), (ViewState::Ready, Some(72)));
        let mut unset = Shown {
            base: Some(unset_view()),
            ..Shown::default()
        };
        unset.signed_in("EQA 250+");
        let waiting = unset.view(now).unwrap();
        assert_eq!(
            (waiting.state, waiting.car.as_str()),
            (ViewState::Waiting, "EQA 250+")
        );
    }

    #[test]
    fn waiting_follows_the_chosen_car_and_keeps_its_failure() {
        let mut shown = Shown {
            base: Some(waiting_view("EQA 250+")),
            ..Shown::default()
        };
        shown.read_failed();
        shown.signed_in("EQE 300");
        let view = shown.view(Instant::now()).unwrap();
        assert_eq!((view.car.as_str(), view.unreachable), ("EQE 300", true));
    }

    #[test]
    fn a_failed_reading_marks_only_a_waiting_view() {
        let mut waiting = Shown {
            base: Some(waiting_view("EQA 250+")),
            ..Shown::default()
        };
        waiting.read_failed();
        assert!(waiting.view(Instant::now()).unwrap().unreachable);
        let mut ready_one = Shown {
            base: Some(ready()),
            ..Shown::default()
        };
        ready_one.read_failed();
        assert_eq!(ready_one.view(Instant::now()).unwrap(), ready());
    }

    #[test]
    fn a_cached_view_shows_no_preheat_state() {
        let mut shown = Shown::default();
        shown.load(Some(ready()));
        let view = shown.view(Instant::now()).unwrap();
        assert_eq!((view.preheat, view.soc), (None, Some(72)));
        shown.load(None);
        assert_eq!(shown.view(Instant::now()).unwrap(), unset_view());
    }

    #[test]
    fn no_preheat_without_values() {
        let now = Instant::now();
        for base in [unset_view(), waiting_view("EQA 250+"), reauth(ready())] {
            let shown = Shown {
                base: Some(base),
                preheat: Some((Preheat::Failed, now)),
                in_flight: true,
                ..Shown::default()
            };
            assert_eq!(shown.view(now).unwrap().preheat, None);
        }
        assert_eq!(Shown::default().view(now), None);
    }
}
