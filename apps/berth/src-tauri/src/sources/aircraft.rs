//! The Aircraft widget's source: the aircraft within the radius of the house,
//! with their routes, while a tile of it is placed.
//!
//! The position, radius and key come from the settings (the aircraft settings
//! page, or the weather place it follows); a change there is applied within a
//! second. The pace is
//! `berth_core::aircraft::schedule`: a minute with aircraft near, three
//! without, within the daily quota. Nothing is sent while no tile exists.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use berth_core::aircraft::schedule::{next_delay, Budget};
use berth_core::aircraft::{
    airline_prefix, airline_url, parse_airline, parse_point, parse_route, point_url, ready,
    route_url, AircraftView, Contact, Home, Route, SHOWN,
};
use tauri::Manager;

use super::{Publisher, Source};
use crate::aircraft_http::{AircraftHttp, Failure};
use crate::app::Shared;
use crate::log;

/// How often a tile without a position looks again for one.
const UNSET_STEP: Duration = Duration::from_secs(30);
/// Entries kept per cache before it is emptied.
const CACHE_MAX: usize = 1000;

/// Feeds the `aircraft` widget; asks only while a tile of it is placed.
pub struct AircraftSource;

/// Routes and airlines already asked for, by callsign and by airline code;
/// `None` is an answer too (unknown), so it is not asked again.
#[derive(Default)]
struct Lookups {
    routes: HashMap<String, Option<Route>>,
    airlines: HashMap<String, Option<String>>,
}

impl Lookups {
    /// Asks adsbdb for the routes (and, when unknown, the airlines) of the
    /// contacts the tile shows that are not known yet. Stops at the first
    /// failure, logged, and tries again at the next refresh.
    fn fill(&mut self, http: &AircraftHttp, contacts: &[Contact]) {
        if self.routes.len() > CACHE_MAX || self.airlines.len() > CACHE_MAX {
            *self = Lookups::default();
        }
        for contact in contacts.iter().take(SHOWN) {
            let callsign = contact.callsign.as_str();
            if let Some(url) = route_url(callsign).filter(|_| !self.routes.contains_key(callsign)) {
                match http.get(&url, None).map(|body| parse_route(&body)) {
                    Ok(Ok(route)) => {
                        self.routes.insert(callsign.to_owned(), route);
                    }
                    Ok(Err(e)) => return log::line(&format!("aircraft: route: {e}")),
                    Err(e) => return log::line(&format!("aircraft: route: {}", e.message)),
                }
            }
            let known = self.routes.get(callsign).and_then(|r| r.as_ref());
            if known.is_some_and(|r| r.airline.is_some()) {
                continue;
            }
            let Some(prefix) = airline_prefix(callsign) else {
                continue;
            };
            if self.airlines.contains_key(prefix) {
                continue;
            }
            match http
                .get(&airline_url(prefix), None)
                .map(|body| parse_airline(&body))
            {
                Ok(Ok(name)) => {
                    self.airlines.insert(prefix.to_owned(), name);
                }
                Ok(Err(e)) => return log::line(&format!("aircraft: airline: {e}")),
                Err(e) => return log::line(&format!("aircraft: airline: {}", e.message)),
            }
        }
    }

    fn view(&self, contacts: &[Contact], radius_km: f64) -> AircraftView {
        ready(
            contacts,
            radius_km,
            |callsign| self.routes.get(callsign).cloned().flatten(),
            |prefix| self.airlines.get(prefix).cloned().flatten(),
        )
    }
}

/// The position, radius and quota to use, and the adsb.lol key.
fn settings(publisher: &Publisher) -> (Option<Home>, Option<String>) {
    let core = publisher.app().state::<Shared>();
    let core = core.lock();
    (core.aircraft_home(), core.aircraft_key())
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

/// Sleeps up to `delay`, a second at a time, and returns early when the last
/// tile goes or the settings change.
fn sleep_while_wanted(
    publisher: &Publisher,
    delay: Duration,
    used: &(Option<Home>, Option<String>),
) {
    let until = Instant::now() + delay;
    while publisher.wanted() && Instant::now() < until && settings(publisher) == *used {
        std::thread::sleep(
            Duration::from_secs(1).min(until.saturating_duration_since(Instant::now())),
        );
    }
}

fn publish(publisher: &Publisher, view: &AircraftView) {
    if let Ok(value) = serde_json::to_value(view) {
        publisher.publish(value);
    }
}

/// The refresh loop's state across tiles coming and going.
struct Pace {
    started: Instant,
    budget: Option<(u32, Budget)>,
    failures: u32,
    near: bool,
}

impl Pace {
    fn seconds(&self) -> f64 {
        self.started.elapsed().as_secs_f64()
    }

    /// The budget for `daily`, made anew when the quota changed.
    fn budget(&mut self, daily: u32) -> &mut Budget {
        let now = self.seconds();
        if self
            .budget
            .as_ref()
            .is_none_or(|(quota, _)| *quota != daily)
        {
            self.budget = Some((daily, Budget::new(daily, now)));
        }
        &mut self.budget.as_mut().expect("just set").1
    }
}

/// One refresh for `home`: fetch, publish, and return the delay before the next.
fn refresh(
    publisher: &Publisher,
    http: &AircraftHttp,
    lookups: &mut Lookups,
    pace: &mut Pace,
    home: &Home,
    key: Option<&str>,
) -> Duration {
    let now = pace.seconds();
    let mut retry_after = None;
    if pace.budget(home.daily_quota).take(now) {
        let url = point_url(home.latitude, home.longitude, home.radius_km);
        let contacts = http.get(&url, key).and_then(|body| {
            parse_point(&body, home.latitude, home.longitude, home.radius_km).map_err(|e| Failure {
                message: e.to_string(),
                retry_after: None,
            })
        });
        match contacts {
            Ok(contacts) => {
                pace.failures = 0;
                pace.near = !contacts.is_empty();
                lookups.fill(http, &contacts);
                publish(publisher, &lookups.view(&contacts, home.radius_km));
            }
            Err(e) => {
                pace.failures += 1;
                retry_after = e.retry_after;
                log::line(&format!("aircraft: {}", e.message));
            }
        }
    }
    let after = pace.seconds();
    let wait = pace.budget(home.daily_quota).wait(after);
    let delay = next_delay(pace.near, pace.failures, retry_after, wait);
    if pace.failures > 0 {
        let retry_at_ms = now_ms().saturating_add(u64::try_from(delay.as_millis()).unwrap_or(0));
        publish(publisher, &AircraftView::Unavailable { retry_at_ms });
    }
    delay
}

impl Source for AircraftSource {
    fn kind(&self) -> &'static str {
        "aircraft"
    }

    fn run(self: Arc<Self>, publisher: Publisher) {
        let http = AircraftHttp::new();
        let mut lookups = Lookups::default();
        let mut pace = Pace {
            started: Instant::now(),
            budget: None,
            failures: 0,
            near: false,
        };
        let mut shown_any = false;
        loop {
            publisher.wait_wanted();
            while publisher.wanted() {
                let used = settings(&publisher);
                let Some(home) = used.0.clone() else {
                    publish(&publisher, &AircraftView::Unset);
                    sleep_while_wanted(&publisher, UNSET_STEP, &used);
                    continue;
                };
                if !shown_any {
                    publish(&publisher, &AircraftView::Loading);
                    shown_any = true;
                }
                let delay = refresh(
                    &publisher,
                    &http,
                    &mut lookups,
                    &mut pace,
                    &home,
                    used.1.as_deref(),
                );
                sleep_while_wanted(&publisher, delay, &used);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_kind_is_aircraft() {
        assert_eq!(AircraftSource.kind(), "aircraft");
    }
}
