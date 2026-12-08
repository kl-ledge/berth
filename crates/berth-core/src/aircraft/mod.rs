//! The aircraft widget's data and settings, and the pure half of its two clients: the
//! adsb.lol positions around the house and the adsbdb.com routes by callsign.
//!
//! Nothing here touches the network; the app fetches the URLs built here,
//! hands the bodies to the parsers, and paces itself with [`schedule`].

mod adsb;
mod cities;
mod config;
mod geo;
mod route;
pub mod schedule;

use serde::{Deserialize, Serialize};

pub use adsb::{parse_point, point_url, Contact};
pub use cities::city_fr;
pub use config::{
    clean_key, AircraftSettings, AircraftSettingsView, Coords, Home, DEFAULT_RADIUS_KM,
    RADIUS_KM_MAX, RADIUS_KM_MIN,
};
pub use geo::{bearing_deg, distance_km, round_coord};
pub use route::{airline_prefix, airline_url, parse_airline, parse_route, route_url, Route};

/// How many aircraft the widget receives, nearest first; the large tile
/// shows the most on its radar.
pub const SHOWN: usize = 8;

/// One aircraft as the widget draws it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Plane {
    /// Flight callsign, else registration, else the ICAO 24-bit address.
    pub callsign: String,
    /// Airline name, when known.
    pub airline: Option<String>,
    /// Departure city, when the route is known.
    pub origin: Option<String>,
    /// Arrival city, when the route is known.
    pub destination: Option<String>,
    /// Barometric altitude, in metres, rounded to 10 m.
    pub altitude_m: i32,
    /// Ground speed in km/h, rounded to 10, when sent.
    pub speed_kmh: Option<u16>,
    /// Course over the ground in degrees from north, when sent.
    pub track: Option<u16>,
    /// Distance from the house in km, one decimal.
    pub distance_km: f64,
    /// Direction from the house to the aircraft, degrees from north.
    pub bearing: u16,
}

/// What the aircraft widget shows.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum AircraftView {
    /// The settings give no position: no weather place to follow, or no house entered.
    Unset,
    /// The first answer is on its way.
    Loading,
    /// The sky around the house.
    #[serde(rename_all = "camelCase")]
    Ready {
        /// Radius searched, in km.
        radius_km: f64,
        /// Aircraft within the radius, nearest first, at most [`SHOWN`].
        aircraft: Vec<Plane>,
        /// How many aircraft are within the radius, shown or not.
        total: usize,
    },
    /// The last fetch failed; a list is never shown as current after a failure.
    #[serde(rename_all = "camelCase")]
    Unavailable {
        /// When the next attempt is due, in milliseconds since the Unix epoch.
        retry_at_ms: u64,
    },
}

/// The view of `contacts` (within `radius_km`, nearest first): the first
/// [`SHOWN`] with their route from `route_of` and, when the route is unknown or
/// lacks it, the airline from `airline_of` (both keyed by callsign; only
/// airline flights are asked).
pub fn ready(
    contacts: &[Contact],
    radius_km: f64,
    route_of: impl Fn(&str) -> Option<Route>,
    airline_of: impl Fn(&str) -> Option<String>,
) -> AircraftView {
    let aircraft = contacts
        .iter()
        .take(SHOWN)
        .map(|c| {
            let route = airline_prefix(&c.callsign).and_then(|_| route_of(&c.callsign));
            let airline = route
                .as_ref()
                .and_then(|r| r.airline.clone())
                .or_else(|| airline_prefix(&c.callsign).and_then(&airline_of));
            Plane {
                callsign: c.callsign.clone(),
                airline,
                origin: route.as_ref().map(|r| r.origin.clone()),
                destination: route.map(|r| r.destination),
                altitude_m: c.altitude_m,
                speed_kmh: c.speed_kmh,
                track: c.track,
                distance_km: c.distance_km,
                bearing: c.bearing,
            }
        })
        .collect();
    AircraftView::Ready {
        radius_km,
        aircraft,
        total: contacts.len(),
    }
}

/// Why an adsb.lol or adsbdb.com response could not be read.
#[derive(Debug, thiserror::Error)]
pub enum AircraftError {
    /// The body is not the JSON shape expected.
    #[error("unexpected aircraft response: {0}")]
    Json(#[from] serde_json::Error),
    /// The body parsed but lacks a value that is needed.
    #[error("incomplete aircraft response: {0}")]
    Incomplete(&'static str),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn contact(callsign: &str, distance_km: f64) -> Contact {
        Contact {
            callsign: callsign.into(),
            altitude_m: 3000,
            speed_kmh: Some(500),
            track: Some(90),
            distance_km,
            bearing: 10,
        }
    }

    #[test]
    fn ready_joins_routes_and_falls_back_to_the_airline() {
        let contacts = [
            contact("BAW876", 1.0),
            contact("EJU52QP", 2.0),
            contact("OO-ABC", 3.0),
        ];
        let asked = std::cell::RefCell::new(Vec::new());
        let view = ready(
            &contacts,
            10.0,
            |callsign| {
                asked.borrow_mut().push(callsign.to_owned());
                (callsign == "BAW876").then(|| Route {
                    airline: Some("British Airways".into()),
                    origin: "Bruxelles".into(),
                    destination: "Londres".into(),
                })
            },
            |prefix| (prefix == "EJU").then(|| "easyJet Europe".to_owned()),
        );
        let AircraftView::Ready {
            aircraft, total, ..
        } = view
        else {
            panic!("not ready");
        };
        assert_eq!(total, 3);
        assert_eq!(*asked.borrow(), ["BAW876", "EJU52QP"]);
        assert_eq!(aircraft[0].origin.as_deref(), Some("Bruxelles"));
        assert_eq!(aircraft[0].airline.as_deref(), Some("British Airways"));
        assert_eq!(aircraft[1].origin, None);
        assert_eq!(aircraft[1].airline.as_deref(), Some("easyJet Europe"));
        assert_eq!(aircraft[2].airline, None);
    }

    #[test]
    fn ready_sends_at_most_the_shown_count_but_counts_all() {
        let contacts: Vec<_> = (0..12).map(|i| contact("OO-ABC", f64::from(i))).collect();
        let AircraftView::Ready {
            aircraft, total, ..
        } = ready(&contacts, 10.0, |_| None, |_| None)
        else {
            panic!("not ready");
        };
        assert_eq!((aircraft.len(), total), (SHOWN, 12));
    }

    #[test]
    fn wire_format_matches_the_typescript_mirror() {
        let view = AircraftView::Ready {
            radius_km: 10.0,
            aircraft: vec![Plane {
                callsign: "BAW876".into(),
                airline: Some("British Airways".into()),
                origin: Some("Bruxelles".into()),
                destination: None,
                altitude_m: 11_300,
                speed_kmh: Some(880),
                track: Some(105),
                distance_km: 2.4,
                bearing: 40,
            }],
            total: 4,
        };
        assert_eq!(
            serde_json::to_value(&view).unwrap(),
            serde_json::json!({
                "state": "ready",
                "radiusKm": 10.0,
                "aircraft": [{
                    "callsign": "BAW876",
                    "airline": "British Airways",
                    "origin": "Bruxelles",
                    "destination": null,
                    "altitudeM": 11300,
                    "speedKmh": 880,
                    "track": 105,
                    "distanceKm": 2.4,
                    "bearing": 40
                }],
                "total": 4
            })
        );
        assert_eq!(
            serde_json::to_value(AircraftView::Unavailable { retry_at_ms: 5 }).unwrap(),
            serde_json::json!({ "state": "unavailable", "retryAtMs": 5 })
        );
        assert_eq!(
            serde_json::to_value(AircraftView::Unset).unwrap(),
            serde_json::json!({ "state": "unset" })
        );
    }
}
