//! The adsbdb.com route and airline requests, and the reading of their answers.
//!
//! Only airline flights are looked up: a callsign of three letters followed
//! by a digit (`BAW876`). A private aircraft flies under its registration,
//! which is not sent anywhere.

use serde::Deserialize;

use super::cities::city_fr;
use super::AircraftError;

const API: &str = "https://api.adsbdb.com/v0";

/// Where a flight comes from and goes to, by callsign.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route {
    /// Airline name, when the database knows it.
    pub airline: Option<String>,
    /// Departure city, in French when Berth knows the name.
    pub origin: String,
    /// Arrival city, in French when Berth knows the name.
    pub destination: String,
}

/// The ICAO airline code of `callsign`: its three letters when a digit
/// follows them, else `None`.
pub fn airline_prefix(callsign: &str) -> Option<&str> {
    let bytes = callsign.as_bytes();
    let airline = bytes.len() > 3
        && bytes[..3].iter().all(u8::is_ascii_uppercase)
        && bytes[3].is_ascii_digit();
    if airline {
        Some(&callsign[..3])
    } else {
        None
    }
}

/// The route request for `callsign`, or `None` when it is not an airline
/// flight and must not be sent.
pub fn route_url(callsign: &str) -> Option<String> {
    airline_prefix(callsign)?;
    callsign
        .bytes()
        .all(|b| b.is_ascii_alphanumeric())
        .then(|| format!("{API}/callsign/{callsign}"))
}

/// The airline request for the ICAO code `prefix`.
pub fn airline_url(prefix: &str) -> String {
    format!("{API}/airline/{prefix}")
}

#[derive(Deserialize)]
struct Envelope {
    response: serde_json::Value,
}

#[derive(Deserialize)]
struct RouteBody {
    flightroute: FlightRoute,
}

#[derive(Deserialize)]
struct FlightRoute {
    airline: Option<Named>,
    origin: Airport,
    destination: Airport,
}

#[derive(Deserialize)]
struct Named {
    name: String,
}

#[derive(Deserialize)]
struct Airport {
    municipality: Option<String>,
    name: String,
}

impl Airport {
    fn city(&self) -> String {
        city_fr(self.municipality.as_deref().unwrap_or(&self.name))
    }
}

/// Reads a route answer. adsbdb answers a callsign it does not know with a
/// text `response` (and HTTP 404), which is `Ok(None)`: the flight has no
/// known route.
///
/// # Errors
///
/// [`AircraftError`] when the body is neither shape.
pub fn parse_route(body: &str) -> Result<Option<Route>, AircraftError> {
    let envelope: Envelope = serde_json::from_str(body)?;
    if envelope.response.is_string() {
        return Ok(None);
    }
    let route: RouteBody = serde_json::from_value(envelope.response)?;
    let flight = route.flightroute;
    Ok(Some(Route {
        airline: flight.airline.map(|a| a.name),
        origin: flight.origin.city(),
        destination: flight.destination.city(),
    }))
}

/// Reads an airline answer: the first airline's name, `None` when unknown.
///
/// # Errors
///
/// [`AircraftError`] when the body is not JSON with a `response`.
pub fn parse_airline(body: &str) -> Result<Option<String>, AircraftError> {
    let envelope: Envelope = serde_json::from_str(body)?;
    let first = envelope.response.as_array().and_then(|list| list.first());
    Ok(first
        .and_then(|airline| airline.get("name"))
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_airline_callsigns_have_a_prefix() {
        assert_eq!(airline_prefix("BAW876"), Some("BAW"));
        assert_eq!(airline_prefix("EJU52QP"), Some("EJU"));
        assert_eq!(airline_prefix("OOAMR"), None);
        assert_eq!(airline_prefix("OO-ABC"), None);
        assert_eq!(airline_prefix("3490C5"), None);
        assert_eq!(airline_prefix("BAW"), None);
        assert_eq!(airline_prefix("é"), None);
    }

    #[test]
    fn a_route_is_asked_only_for_an_airline_flight() {
        assert_eq!(
            route_url("BAW393R").as_deref(),
            Some("https://api.adsbdb.com/v0/callsign/BAW393R")
        );
        assert_eq!(route_url("OO-ABC"), None);
        assert_eq!(route_url("BAW1/../x"), None);
        assert_eq!(airline_url("EJU"), "https://api.adsbdb.com/v0/airline/EJU");
    }

    const BAW393R: &str = r#"{"response":{"flightroute":{"callsign":"BAW393R",
        "airline":{"name":"British Airways","icao":"BAW"},
        "origin":{"iata_code":"BRU","municipality":"Brussels","name":"Brussels Airport"},
        "destination":{"iata_code":"LHR","municipality":"London","name":"London Heathrow Airport"}}}}"#;

    #[test]
    fn a_known_route_gives_french_cities_and_the_airline() {
        assert_eq!(
            parse_route(BAW393R).unwrap(),
            Some(Route {
                airline: Some("British Airways".into()),
                origin: "Bruxelles".into(),
                destination: "Londres".into(),
            })
        );
    }

    #[test]
    fn an_unknown_city_stays_as_given_and_a_missing_one_takes_the_airport() {
        let json = r#"{"response":{"flightroute":{
            "origin":{"municipality":"Rabat","name":"Rabat-Salé Airport"},
            "destination":{"name":"Somewhere Field"}}}}"#;
        assert_eq!(
            parse_route(json).unwrap(),
            Some(Route {
                airline: None,
                origin: "Rabat".into(),
                destination: "Somewhere Field".into(),
            })
        );
    }

    #[test]
    fn an_unknown_callsign_has_no_route() {
        assert_eq!(
            parse_route(r#"{"response":"unknown callsign"}"#).unwrap(),
            None
        );
        assert!(parse_route(r#"{"response":{"other":1}}"#).is_err());
        assert!(parse_route("<html>").is_err());
    }

    #[test]
    fn an_airline_answer_gives_its_name() {
        let json = r#"{"response":[{"name":"easyJet Europe","icao":"EJU"}]}"#;
        assert_eq!(
            parse_airline(json).unwrap().as_deref(),
            Some("easyJet Europe")
        );
        assert_eq!(
            parse_airline(r#"{"response":"unknown airline"}"#).unwrap(),
            None
        );
        assert!(parse_airline("nope").is_err());
    }
}
