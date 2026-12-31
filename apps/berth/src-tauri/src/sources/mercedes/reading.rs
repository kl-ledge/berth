//! Reading the car: the access token, renewed from the refresh token kept in
//! the Credential Manager, then one websocket connection that waits for the
//! car's status push.
//!
//! The access token and its expiry live in [`Link`] only: never in a log, the
//! cache, an error or a `Debug`. The refresh token is read from the
//! Credential Manager when needed, and the rotated one written back.

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use berth_core::mercedes::{
    hold, mask_id, reauth, unset_view, view, CarState, MercedesCar, MercedesView, Outcome, Session,
    ViewContext, QUIET,
};
use berth_shell::credentials;

use super::key::is_still_kept;
use super::{cache, settings, MercedesSource};
use crate::app;
use crate::log;
use crate::mercedes_http::RefreshError;
use crate::mercedes_socket::{CarSocket, SocketError, READ_TIMEOUT};
use crate::sources::Publisher;

/// The Credential Manager target of the refresh token.
pub(super) const TARGET: &str = "Berth/mercedes";
/// The access token is renewed when less than this is left (spec, « Relevé »).
const REFRESH_MARGIN: Duration = Duration::from_secs(60);
/// The longest lifetime believed, whatever the answer says: an `Instant`
/// cannot hold any number of seconds.
const LONGEST_TOKEN: Duration = Duration::from_secs(24 * 3600);

/// The access token and the instant it expires. Deliberately not `Debug`.
pub(super) struct Access {
    token: String,
    until: Instant,
}

impl Access {
    /// The token `token`, valid `expires_in_s` seconds from `now` (24 h at
    /// most).
    pub fn new(token: String, expires_in_s: u64, now: Instant) -> Access {
        let lifetime = Duration::from_secs(expires_in_s).min(LONGEST_TOKEN);
        Access {
            token,
            until: now + lifetime,
        }
    }
}

/// What a reading and a command share, behind the source's one mutex: so a
/// reading and a command never overlap.
#[derive(Default)]
pub(super) struct Link {
    access: Option<Access>,
    /// The login key last read to renew it, `None` when there was none.
    key: Option<String>,
    /// The car whose state is kept, by FIN.
    fin: Option<String>,
    /// The car's state, merged from its pushes.
    pub state: CarState,
    /// Whether `state` holds a status push of the car `fin`.
    pub has_state: bool,
    /// Whether the car offers preheating, kept once a 2xx said so, per
    /// process and car.
    preheat: Option<(String, bool)>,
    /// Until when no reading connects, after the websocket answered 429.
    quiet_until: Option<Instant>,
}

impl Link {
    /// Forgets the access token, so that the next use renews it from the
    /// refresh token stored now.
    pub fn forget_access(&mut self) {
        self.access = None;
    }

    /// After a sign-in or a sign-out: the sign-in's access token, used until
    /// it needs renewing, or none (renewed from the refresh token stored now).
    /// Mercedes counts per login: a new one starts without the silence.
    pub fn renew(&mut self, handed: Option<Access>) {
        self.access = handed;
        self.quiet_until = None;
    }

    /// Forgets everything of the account: after a sign-out.
    pub fn forget_all(&mut self) {
        *self = Link::default();
    }

    /// How long a reading due at `now`, `since_midnight` on the local clock,
    /// must still wait: the silence after a 429, or the night's pause.
    pub fn held(&self, now: Instant, since_midnight: Duration) -> Option<Duration> {
        let quiet = self
            .quiet_until
            .map(|until| until.saturating_duration_since(now));
        hold(quiet, since_midnight)
    }

    /// Whether the preheat capability of the car `fin` is known.
    fn knows_preheat(&self, fin: &str) -> bool {
        self.preheat.as_ref().is_some_and(|(known, _)| known == fin)
    }

    /// Keeps the preheat capability of the car `fin` when Mercedes gave it;
    /// `None` (no answer) leaves it to be asked again.
    fn remember_preheat(&mut self, fin: &str, available: Option<bool>) {
        if let Some(available) = available {
            self.preheat = Some((fin.to_owned(), available));
        }
    }

    /// Keeps the state of the car `fin`, starting afresh for another car.
    pub fn follow(&mut self, fin: &str) {
        if self.fin.as_deref() != Some(fin) {
            self.fin = Some(fin.to_owned());
            self.state = CarState::default();
            self.has_state = false;
        }
    }
}

/// Why a reading or a command could not go on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Failure {
    /// Mercedes refused the stored login, or there is none: sign in again.
    Refused,
    /// Too many requests.
    Throttled,
    /// The network, a timeout, an unreadable answer.
    Unavailable,
}

impl Failure {
    /// The code an action answers with.
    pub fn code(self) -> &'static str {
        match self {
            Failure::Refused => "REFUSED",
            Failure::Throttled => "THROTTLED",
            Failure::Unavailable => "UNAVAILABLE",
        }
    }
}

/// Whether an access token valid until `until` can still be used at `now`:
/// a minute at least is left.
fn fresh(until: Instant, now: Instant) -> bool {
    until.saturating_duration_since(now) >= REFRESH_MARGIN
}

/// The schedule's outcome of a reading that ended with `failure`.
fn outcome(failure: Failure) -> Outcome {
    match failure {
        Failure::Throttled => Outcome::Throttled,
        Failure::Refused | Failure::Unavailable => Outcome::Failed,
    }
}

fn refresh_failure(error: RefreshError) -> Failure {
    match error {
        RefreshError::Refused => Failure::Refused,
        RefreshError::Throttled => Failure::Throttled,
        RefreshError::Unavailable => Failure::Unavailable,
    }
}

/// The failure of a websocket error; a refused handshake drops the access
/// token, renewed at the next try, and a 429, to a reading or to a click,
/// starts the silence again.
pub(super) fn socket_failure(link: &mut Link, error: &SocketError) -> Failure {
    match error {
        SocketError::Unauthorized => {
            link.access = None;
            Failure::Unavailable
        }
        SocketError::Throttled => {
            link.quiet_until = Some(Instant::now() + QUIET);
            Failure::Throttled
        }
        SocketError::Io(_) | SocketError::Timeout => Failure::Unavailable,
    }
}

pub(super) fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

impl MercedesSource {
    /// The access token, renewed with the stored refresh token when less than
    /// a minute is left; a rotated refresh token is stored in place of the old.
    pub(super) fn access(&self, link: &mut Link) -> Result<String, Failure> {
        let now = Instant::now();
        if let Some(access) = link.access.as_ref().filter(|a| fresh(a.until, now)) {
            return Ok(access.token.clone());
        }
        link.access = None;
        let secret = match credentials::read(TARGET) {
            Ok(Some(secret)) => {
                link.key = Some(secret.clone());
                secret
            }
            Ok(None) => {
                link.key = None;
                log::line("mercedes: login key -> none");
                return Err(Failure::Refused);
            }
            Err(e) => {
                log::line(&format!("mercedes: login key -> {e}"));
                return Err(Failure::Unavailable);
            }
        };
        let (http, device) = self.http_and_device()?;
        let tokens = http.refresh(&device, &secret).map_err(refresh_failure)?;
        if let Some(rotated) = tokens.refresh.as_deref().filter(|r| *r != secret) {
            if let Err(e) = credentials::write(TARGET, rotated) {
                log::line(&format!("mercedes: login key not saved -> {e}"));
            }
        }
        link.access = Some(Access::new(tokens.access.clone(), tokens.expires_in_s, now));
        Ok(tokens.access)
    }

    /// Reads the car once: token, websocket, first status push of the car,
    /// and its preheat capability until Mercedes has given it.
    fn read(&self, link: &mut Link, car: &MercedesCar) -> Result<MercedesView, Failure> {
        link.follow(&car.fin);
        let access = self.access(link)?;
        let http = self.http()?;
        let mut socket = CarSocket::connect(&access, &http.app_version())
            .map_err(|e| socket_failure(link, &e))?;
        socket
            .read_state(&[&car.fin, &car.vin], &mut link.state, READ_TIMEOUT)
            .map_err(|e| socket_failure(link, &e))?;
        drop(socket);
        link.has_state = true;
        if !link.knows_preheat(&car.fin) {
            let available = http.preheat_available(&access, &car.fin);
            link.remember_preheat(&car.fin, available);
        }
        Ok(car_view(link, car))
    }

    /// One reading for the loop: publishes and caches the view, or on a
    /// refused login switches to reauth. The outcome sets the next delay.
    pub(super) fn reading(&self, publisher: &Publisher, car: &MercedesCar) -> Outcome {
        let mut link = self.link();
        let read = self.read(&mut link, car);
        let masked = mask_id(&car.fin);
        match read {
            Ok(view) => {
                log::line(&format!("mercedes: read {masked} -> ok"));
                self.show_reading(publisher, view);
                Outcome::Ok
            }
            Err(failure) => {
                log::line(&format!("mercedes: read {masked} -> {}", failure.code()));
                if failure == Failure::Refused {
                    self.refused(&mut link, publisher);
                } else {
                    let mut shown = self.shown();
                    shown.read_failed();
                    shown.publish(publisher, Instant::now());
                }
                outcome(failure)
            }
        }
    }

    /// Keeps, caches and publishes the view of a reading, unless the account
    /// was signed out or refused while it ran.
    pub(super) fn show_reading(&self, publisher: &Publisher, view: MercedesView) {
        if settings(publisher).0 != Session::Active {
            return;
        }
        if let Err(e) = cache::save(&cache::path(), &view) {
            log::line(&format!("mercedes: cache not written -> {e}"));
        }
        let now = Instant::now();
        let mut shown = self.shown();
        shown.base = Some(view);
        shown.last_read = Some(now);
        shown.publish(publisher, now);
    }

    /// Mercedes refused the login key it was sent: unless a sign-in or a
    /// sign-out replaced that key since, the session is marked refused (saved
    /// and published like any intent), the last values shown and cached as
    /// « Reconnecte-toi » until a new sign-in, and the secret deleted. Last,
    /// since that may wait.
    pub(super) fn refused(&self, link: &mut Link, publisher: &Publisher) {
        link.forget_access();
        let sent = link.key.take();
        let is_still_kept = || is_still_kept(credentials::read(TARGET), sent.as_deref());
        if !is_still_kept() {
            log::line("mercedes: refused login key -> replaced since");
            return;
        }
        // A sign-out or a new sign-in meanwhile wins over this refusal.
        let marked = app::intent(publisher.app(), |core| {
            if core.mercedes_session() == Session::Active {
                core.set_mercedes_session(Session::Refused);
            }
            Ok(())
        });
        if let Err(e) = marked {
            log::line(&format!("mercedes: session not marked refused -> {e:?}"));
        }
        self.show_reauth(publisher);
        if !is_still_kept() {
            return;
        }
        if let Err(e) = credentials::delete(TARGET) {
            log::line(&format!("mercedes: login key not deleted -> {e}"));
        }
    }

    /// Shows the last values as « Reconnecte-toi », cached so that a restart
    /// shows the same; nothing is written when it is already so.
    pub(super) fn show_reauth(&self, publisher: &Publisher) {
        let mut shown = self.shown();
        let base = shown.base.take().unwrap_or_else(unset_view);
        let changed = base.state != berth_core::mercedes::ViewState::Reauth;
        let view = reauth(base);
        if changed {
            if let Err(e) = cache::save(&cache::path(), &view) {
                log::line(&format!("mercedes: cache not written -> {e}"));
            }
        }
        shown.base = Some(view);
        shown.preheat = None;
        shown.publish(publisher, Instant::now());
    }
}

/// The view of the car's state as last read.
pub(super) fn car_view(link: &Link, car: &MercedesCar) -> MercedesView {
    let preheat_available = link
        .preheat
        .as_ref()
        .is_some_and(|(fin, available)| *fin == car.fin && *available);
    view(
        &link.state,
        &ViewContext {
            car: car.name.clone(),
            fetched_at_ms: now_ms(),
            today_weekday: i64::from(berth_shell::local_weekday()),
            preheat_available,
            preheat_override: None,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_token_is_renewed_a_minute_before_it_expires() {
        let now = Instant::now();
        assert!(fresh(now + Duration::from_secs(61), now));
        assert!(fresh(now + Duration::from_secs(60), now));
        assert!(!fresh(now + Duration::from_secs(59), now));
        assert!(!fresh(now, now + Duration::from_secs(5)));
    }

    #[test]
    fn only_throttling_slows_the_readings() {
        assert_eq!(outcome(Failure::Throttled), Outcome::Throttled);
        assert_eq!(outcome(Failure::Unavailable), Outcome::Failed);
        assert_eq!(outcome(Failure::Refused), Outcome::Failed);
    }

    #[test]
    fn a_refused_handshake_renews_the_token_next_time() {
        let mut link = Link {
            access: Some(Access {
                token: "t".to_owned(),
                until: Instant::now() + Duration::from_secs(3600),
            }),
            ..Link::default()
        };
        assert_eq!(
            socket_failure(&mut link, &SocketError::Timeout),
            Failure::Unavailable
        );
        assert!(link.access.is_some());
        assert_eq!(
            socket_failure(&mut link, &SocketError::Unauthorized),
            Failure::Unavailable
        );
        assert!(link.access.is_none());
        assert_eq!(
            socket_failure(&mut link, &SocketError::Throttled),
            Failure::Throttled
        );
    }

    #[test]
    fn a_throttled_socket_is_left_alone_until_a_new_login() {
        let noon = Duration::from_secs(12 * 3600);
        let mut link = Link::default();
        assert_eq!(link.held(Instant::now(), noon), None);
        socket_failure(&mut link, &SocketError::Timeout);
        assert_eq!(link.held(Instant::now(), noon), None);
        socket_failure(&mut link, &SocketError::Throttled);
        let now = Instant::now();
        assert!(link.held(now, noon).is_some());
        assert_eq!(link.held(now + QUIET, noon), None);
        link.renew(None);
        assert_eq!(link.held(now, noon), None);
    }

    #[test]
    fn a_handed_token_is_used_until_it_needs_renewing() {
        let now = Instant::now();
        let mut link = Link::default();
        link.renew(Some(Access::new("t".to_owned(), 14_399, now)));
        let access = link.access.as_ref().map(|a| a.until);
        assert_eq!(access, Some(now + Duration::from_secs(14_399)));
        assert!(fresh(now + Duration::from_secs(14_399), now));
        link.renew(Some(Access::new("t".to_owned(), u64::MAX, now)));
        assert_eq!(
            link.access.as_ref().map(|a| a.until),
            Some(now + LONGEST_TOKEN)
        );
        link.renew(None);
        assert!(link.access.is_none());
    }

    #[test]
    fn an_unknown_capability_is_asked_again() {
        let mut link = Link::default();
        assert!(!link.knows_preheat("F1"));
        link.remember_preheat("F1", None);
        assert!(!link.knows_preheat("F1"));
        link.remember_preheat("F1", Some(true));
        assert!(link.knows_preheat("F1"));
        assert!(!link.knows_preheat("F2"));
        link.remember_preheat("F1", None);
        assert!(link.knows_preheat("F1"));
    }

    #[test]
    fn another_car_starts_afresh() {
        let mut link = Link::default();
        link.follow("F1");
        link.has_state = true;
        link.follow("F1");
        assert!(link.has_state);
        link.follow("F2");
        assert!(!link.has_state);
    }
}
