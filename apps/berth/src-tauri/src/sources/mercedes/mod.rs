//! The Mercedes widget's source: the battery and charge of the chosen car,
//! read every 5 minutes while a tile or the bar shows the widget, and the
//! preheat command on a click.
//!
//! The pace is `berth_core::mercedes::schedule` (5 minutes, doubled on 429 up
//! to an hour). The last view is cached on disk (`cache.rs`) and shown at
//! start; a refused login turns it into « Reconnecte-toi », cached as well,
//! and reading stops until [`wake`] after a new sign-in. A sign-out deletes
//! the cache. A reading (`reading.rs`) and a command (`preheat.rs`) share one
//! mutex, so they never overlap; the preheat state they publish is in
//! `shown.rs`.

mod cache;
mod preheat;
mod reading;
mod shown;

use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use berth_core::layout::InstanceId;
use berth_core::mercedes::{next_delay, unset_view, MercedesCar, Session, READ_EVERY};
use tauri::Manager;

use self::reading::Link;
use self::shown::Shown;
use super::{Publisher, Source};
use crate::app::Shared;
use crate::log;
use crate::mercedes_http::MercedesHttp;

/// The kind this source feeds.
const KIND: &str = "mercedes";
/// How often a wait looks at the settings, the tiles and the preheat state.
const STEP: Duration = Duration::from_secs(1);

/// Set by [`wake`], taken by the source's wait.
static WAKE: (Mutex<bool>, Condvar) = (Mutex::new(false), Condvar::new());

/// Ends the source's wait at once, and makes it renew its access token from
/// the refresh token stored now: after a sign-in or a sign-out.
pub fn wake() {
    let (flag, signal) = &WAKE;
    *flag.lock().unwrap_or_else(PoisonError::into_inner) = true;
    signal.notify_all();
}

/// Deletes the cached view, for the sign-out command: the source clears it
/// itself only when a tile wants it.
pub fn clear_cache() {
    match cache::remove(&cache::path()) {
        Ok(()) => log::line("mercedes: sign-out -> cache deleted"),
        Err(e) => log::line(&format!("mercedes: cache not deleted -> {e}")),
    }
}

/// Takes the flag [`wake`] sets.
fn woken() -> bool {
    std::mem::take(&mut *WAKE.0.lock().unwrap_or_else(PoisonError::into_inner))
}

/// Feeds the `mercedes` widget; reads only while a tile or the bar shows it.
pub struct MercedesSource {
    http: MercedesHttp,
    /// The token and the car's state, held by a reading or a command.
    link: Mutex<Link>,
    /// The view and the preheat state; never held across the network.
    shown: Mutex<Shown>,
    /// The source's publisher, for the actions, set when it starts.
    publisher: OnceLock<Publisher>,
}

impl MercedesSource {
    /// A source with its own HTTP client.
    pub fn new() -> MercedesSource {
        MercedesSource {
            http: MercedesHttp::new(),
            link: Mutex::new(Link::default()),
            shown: Mutex::new(Shown::default()),
            publisher: OnceLock::new(),
        }
    }

    fn link(&self) -> MutexGuard<'_, Link> {
        self.link.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn shown(&self) -> MutexGuard<'_, Shown> {
        self.shown.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The action of a tile or of the bar's menu.
    fn act(&self, name: &str, payload: &serde_json::Value) -> Result<serde_json::Value, String> {
        match name {
            "preheat" => self.preheat(payload),
            _ => Err(format!("unknown action {name}")),
        }
    }

    /// Signed out: no view but « Pas connecté », no cache, nothing of the
    /// account kept.
    fn signed_out(&self, publisher: &Publisher) {
        {
            let mut shown = self.shown();
            let path = cache::path();
            if path.exists() {
                match cache::remove(&path) {
                    Ok(()) => log::line("mercedes: signed out -> cache deleted"),
                    Err(e) => log::line(&format!("mercedes: cache not deleted -> {e}")),
                }
            }
            shown.base = Some(unset_view());
            shown.preheat = None;
            shown.last_read = None;
            shown.publish(publisher, Instant::now());
        }
        self.link().forget_all();
    }

    /// Waits until `until` (forever with `None`), the end of the wait being
    /// what the loop does next. Publishes meanwhile when the preheat state
    /// shown expires.
    fn wait(&self, publisher: &Publisher, until: Option<Instant>, used: &Used) -> Woke {
        let tiles = tile_count(publisher);
        loop {
            if woken() {
                return Woke::Renew;
            }
            if !publisher.wanted() {
                return Woke::Unwanted;
            }
            let now = Instant::now();
            if until.is_some_and(|until| now >= until) || settings(publisher) != *used {
                return Woke::Due;
            }
            let stale = self
                .shown()
                .last_read
                .is_none_or(|at| at.elapsed() >= READ_EVERY);
            if stale && tile_count(publisher) > tiles {
                return Woke::Due;
            }
            self.shown().publish(publisher, now);
            let step = until.map_or(STEP, |until| STEP.min(until - now));
            let flag = WAKE.0.lock().unwrap_or_else(PoisonError::into_inner);
            if !*flag {
                drop(WAKE.1.wait_timeout(flag, step));
            }
        }
    }
}

/// How a wait ended.
enum Woke {
    /// Time to read: the delay ran out, the settings changed, or a tile
    /// appeared with the last reading older than 5 minutes.
    Due,
    /// [`wake`]: the login changed; read with a renewed token.
    Renew,
    /// Neither a tile nor the bar shows the widget any more.
    Unwanted,
}

/// The settings a reading depends on.
type Used = (Session, Option<MercedesCar>);

fn settings(publisher: &Publisher) -> Used {
    let core = publisher.app().state::<Shared>();
    let core = core.lock();
    (core.mercedes_session(), core.mercedes_car())
}

/// The Mercedes tiles placed.
fn tile_count(publisher: &Publisher) -> usize {
    let core = publisher.app().state::<Shared>();
    let core = core.lock();
    core.settings()
        .instances
        .iter()
        .filter(|i| i.kind.as_str() == KIND)
        .count()
}

impl Source for MercedesSource {
    fn kind(&self) -> &'static str {
        KIND
    }

    fn run(self: Arc<Self>, publisher: Publisher) {
        let _ = self.publisher.set(publisher.clone());
        let mut delay = READ_EVERY;
        let mut next: Option<Instant> = None;
        let mut loaded = false;
        loop {
            publisher.wait_wanted();
            // Nothing is read from disk while nothing shows the widget.
            if !loaded {
                loaded = true;
                self.shown().base = Some(cache::load(&cache::path()).unwrap_or_else(unset_view));
            }
            let mut due = next.is_none_or(|next| Instant::now() >= next);
            loop {
                let used = settings(&publisher);
                let until = match &used {
                    (Session::None, _) | (Session::Active, None) => {
                        self.signed_out(&publisher);
                        None
                    }
                    (Session::Refused, _) => {
                        self.show_reauth(&publisher);
                        None
                    }
                    (Session::Active, Some(car)) => {
                        self.shown().publish(&publisher, Instant::now());
                        if due {
                            delay = next_delay(self.reading(&publisher, car), delay);
                            next = Some(Instant::now() + delay);
                        }
                        next
                    }
                };
                match self.wait(&publisher, until, &used) {
                    Woke::Unwanted => break,
                    Woke::Renew => {
                        self.link().forget_access();
                        due = true;
                    }
                    Woke::Due => due = true,
                }
            }
            self.shown().forget_published();
        }
    }

    fn action(
        &self,
        _tile: InstanceId,
        name: &str,
        payload: serde_json::Value,
    ) -> Result<serde_json::Value, String> {
        self.act(name, &payload)
    }

    fn bar_action(
        &self,
        name: &str,
        payload: serde_json::Value,
    ) -> Result<serde_json::Value, String> {
        self.act(name, &payload)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_kind_is_mercedes() {
        assert_eq!(MercedesSource::new().kind(), "mercedes");
    }

    #[test]
    fn an_unknown_action_is_refused() {
        let source = MercedesSource::new();
        let answer = source.bar_action("honk", serde_json::json!({}));
        assert_eq!(answer, Err("unknown action honk".to_string()));
    }

    #[test]
    fn a_bad_preheat_payload_is_refused_before_anything_else() {
        let source = MercedesSource::new();
        assert!(source
            .action(InstanceId(1), "preheat", serde_json::json!({ "on": "yes" }))
            .is_err());
    }
}
