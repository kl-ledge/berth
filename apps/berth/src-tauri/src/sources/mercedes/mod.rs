//! The Mercedes widget's source: the battery and charge of the chosen car,
//! read every 5 minutes while a tile or the bar shows the widget, and the
//! preheat command on a click.
//!
//! The pace is `berth_core::mercedes::schedule` (5 minutes, doubled on 429 up
//! to an hour; nothing from midnight to 06:05, nor for 6 h 05 after the
//! websocket answered 429, but for the first reading of a new sign-in). The
//! last view is cached on disk (`cache.rs`) and shown at start; a refused login turns it into « Reconnecte-toi », cached as well,
//! and reading stops until [`signed_in`] hands over a new sign-in's access
//! token. A sign-out ([`wake`]) deletes the cache. The HTTP client is the
//! app's one [`MercedesHttp`] (Tauri state), shared with the sign-in, and the
//! device it speaks as is the settings' `mercedes.deviceId` ([`device_id`]). A reading (`reading.rs`) and a command (`preheat.rs`) share one
//! mutex, so they never overlap; the preheat state they publish is in
//! `shown.rs`.

mod cache;
mod key;
mod preheat;
mod reading;
mod shown;

use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use berth_core::layout::InstanceId;
use berth_core::mercedes::{next_delay, unset_view, MercedesCar, Session, READ_EVERY};
use tauri::{AppHandle, Manager};
use uuid::Uuid;

use self::reading::{Access, Failure, Link};
use self::shown::Shown;
use super::{Publisher, Source};
use crate::app::{self, Shared};
use crate::log;
use crate::mercedes_http::MercedesHttp;

/// The kind this source feeds.
const KIND: &str = "mercedes";
/// How often a wait looks at the settings, the tiles and the preheat state.
const STEP: Duration = Duration::from_secs(1);

/// What a sign-in or a sign-out leaves for the source: set by [`wake`] and
/// [`signed_in`], taken by the source's wait.
struct Wake {
    /// Whether the login changed since the source last looked.
    pending: bool,
    /// The sign-in's access token, for the first readings.
    access: Option<Access>,
}

static WAKE: (Mutex<Wake>, Condvar) = (
    Mutex::new(Wake {
        pending: false,
        access: None,
    }),
    Condvar::new(),
);

fn set_wake(access: Option<Access>) {
    let (wake, signal) = &WAKE;
    *wake.lock().unwrap_or_else(PoisonError::into_inner) = Wake {
        pending: true,
        access,
    };
    signal.notify_all();
}

/// Ends the source's wait at once, and makes it renew its access token from
/// the refresh token stored now: after a sign-out.
pub fn wake() {
    set_wake(None);
}

/// After a sign-in: ends the source's wait at once and hands it the
/// sign-in's access token, valid `expires_in_s` seconds, so that the first
/// readings use it and the first refresh comes when it runs out.
pub fn signed_in(access: String, expires_in_s: u64) {
    set_wake(Some(Access::new(access, expires_in_s, Instant::now())));
}

/// The device id the sign-in and the refresh send, from the settings; made
/// and saved at the first sign-in (spec, « Connexion »).
pub fn device_id(app: &AppHandle) -> String {
    if let Some(kept) = app.state::<Shared>().lock().mercedes_device() {
        return kept;
    }
    let fresh = || Uuid::new_v4().to_string();
    app::intent(app, |core| Ok(core.mercedes_device_id(fresh)))
        .unwrap_or_else(|_| Uuid::new_v4().to_string())
}

/// Deletes the cached view, for the sign-out command: the source clears it
/// itself only when a tile wants it.
pub fn clear_cache() {
    match cache::remove(&cache::path()) {
        Ok(()) => log::line("mercedes: sign-out -> cache deleted"),
        Err(e) => log::line(&format!("mercedes: cache not deleted -> {e}")),
    }
}

/// Takes what [`wake`] or [`signed_in`] left: `None` when neither came, else
/// the access token handed over, if any.
fn woken() -> Option<Option<Access>> {
    let mut wake = WAKE.0.lock().unwrap_or_else(PoisonError::into_inner);
    if !std::mem::take(&mut wake.pending) {
        return None;
    }
    Some(wake.access.take())
}

/// Feeds the `mercedes` widget; reads only while a tile or the bar shows it.
pub struct MercedesSource {
    /// The token and the car's state, held by a reading or a command.
    link: Mutex<Link>,
    /// The view and the preheat state; never held across the network.
    shown: Mutex<Shown>,
    /// The source's publisher, for the actions, set when it starts.
    publisher: OnceLock<Publisher>,
}

impl MercedesSource {
    /// A source; its HTTP client is the app's, reached once it runs.
    pub fn new() -> MercedesSource {
        MercedesSource {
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

    /// The app's Mercedes HTTP client; unavailable before the source runs.
    fn http(&self) -> Result<&MercedesHttp, Failure> {
        let app = self.publisher.get().ok_or(Failure::Unavailable)?.app();
        app.try_state::<MercedesHttp>()
            .map(|http| http.inner())
            .ok_or(Failure::Unavailable)
    }

    /// The HTTP client and the device id, for a refresh.
    fn http_and_device(&self) -> Result<(&MercedesHttp, String), Failure> {
        let http = self.http()?;
        let app = self.publisher.get().ok_or(Failure::Unavailable)?.app();
        Ok((http, device_id(app)))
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

    /// How long a reading due now must still wait, logged when it must.
    fn held(&self) -> Option<Duration> {
        let since_midnight = berth_shell::local_time_of_day();
        let held = self.link().held(Instant::now(), since_midnight)?;
        let minutes = held.as_secs().div_ceil(60);
        log::line(&format!("mercedes: reading held -> {minutes} min"));
        Some(held)
    }

    /// Waits until `until` (forever with `None`), the end of the wait being
    /// what the loop does next. Publishes meanwhile when the preheat state
    /// shown expires.
    fn wait(&self, publisher: &Publisher, until: Option<Instant>, used: &Used) -> Woke {
        let tiles = tile_count(publisher);
        loop {
            if let Some(handed) = woken() {
                return Woke::Renew(handed);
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
            let wake = WAKE.0.lock().unwrap_or_else(PoisonError::into_inner);
            if !wake.pending {
                drop(WAKE.1.wait_timeout(wake, step));
            }
        }
    }
}

/// How a wait ended.
enum Woke {
    /// Time to read: the delay ran out, the settings changed, or a tile
    /// appeared with the last reading older than 5 minutes.
    Due,
    /// [`wake`] or [`signed_in`]: the login changed; read with the token
    /// handed over, or a renewed one.
    Renew(Option<Access>),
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
            // A sign-in or a sign-out while nothing showed the widget: taken
            // now, so that it makes one reading, not two in a row.
            let renewed = woken().map(|handed| self.link().renew(handed)).is_some();
            // Nothing is read from disk while nothing shows the widget.
            if !loaded {
                loaded = true;
                self.shown().load(cache::load(&cache::path()));
            }
            // A new login's first reading goes at once, whatever the hour.
            let mut first = renewed;
            let mut due = renewed || next.is_none_or(|next| Instant::now() >= next);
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
                        {
                            let mut shown = self.shown();
                            shown.signed_in(&car.name);
                            shown.publish(&publisher, Instant::now());
                        }
                        if due {
                            let held = if first { None } else { self.held() };
                            first = false;
                            let pause = held.unwrap_or_else(|| {
                                delay = next_delay(self.reading(&publisher, car), delay);
                                delay
                            });
                            next = Some(Instant::now() + pause);
                        }
                        next
                    }
                };
                match self.wait(&publisher, until, &used) {
                    Woke::Unwanted => break,
                    Woke::Renew(handed) => {
                        self.link().renew(handed);
                        due = true;
                        first = true;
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
