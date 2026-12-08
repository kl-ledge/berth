//! The adsb.lol `/v2/point` request and the reading of its answer.
//!
//! Every body is treated as untrusted: anything unexpected in the envelope is
//! an [`AircraftError`]; an aircraft that lacks a position or is on the ground
//! is skipped, never a panic.

use serde::Deserialize;

use super::geo::{bearing_deg, distance_km, round_coord};
use super::AircraftError;

const POINT_API: &str = "https://api.adsb.lol/v2/point";
const KM_PER_NM: f64 = 1.852;
const M_PER_FT: f64 = 0.3048;
/// Margin added to the radius asked for: the position sent is rounded to
/// 0.01°, up to about 0.7 km from the house, and the exact radius is applied
/// here, from the real position.
const MARGIN_KM: f64 = 1.0;
/// A position older than this is not shown as « en ce moment ».
const MAX_POSITION_AGE_S: f64 = 60.0;

/// An aircraft seen within the radius, before its route is known.
#[derive(Debug, Clone, PartialEq)]
pub struct Contact {
    /// Flight callsign, else registration, else the ICAO 24-bit address.
    pub callsign: String,
    /// Barometric altitude in metres, rounded to 10 m.
    pub altitude_m: i32,
    /// Ground speed in km/h, rounded to 10.
    pub speed_kmh: Option<u16>,
    /// Course over the ground, degrees from north.
    pub track: Option<u16>,
    /// Distance from the house in km, one decimal.
    pub distance_km: f64,
    /// Direction from the house, degrees from north.
    pub bearing: u16,
}

/// The request for aircraft within `radius_km` of the house at
/// (`lat`, `lon`). The position is rounded to 0.01° and the radius, in
/// nautical miles, is widened by the rounding margin.
pub fn point_url(lat: f64, lon: f64, radius_km: f64) -> String {
    let nm = ((radius_km + MARGIN_KM) / KM_PER_NM).ceil();
    format!(
        "{POINT_API}/{:.2}/{:.2}/{nm}",
        round_coord(lat),
        round_coord(lon)
    )
}

#[derive(Deserialize)]
struct PointBody {
    ac: Vec<serde_json::Value>,
}

#[derive(Deserialize)]
struct RawAircraft {
    hex: Option<String>,
    flight: Option<String>,
    r: Option<String>,
    alt_baro: Option<serde_json::Value>,
    alt_geom: Option<f64>,
    gs: Option<f64>,
    track: Option<f64>,
    true_heading: Option<f64>,
    lat: Option<f64>,
    lon: Option<f64>,
    seen_pos: Option<f64>,
}

/// The aircraft of an adsb.lol `/v2/point` body that are airborne and within
/// `radius_km` of the house at (`lat`, `lon`), nearest first.
///
/// # Errors
///
/// [`AircraftError`] when the body is not an object with an `ac` array.
pub fn parse_point(
    body: &str,
    lat: f64,
    lon: f64,
    radius_km: f64,
) -> Result<Vec<Contact>, AircraftError> {
    let value: serde_json::Value = serde_json::from_str(body)?;
    if !value.is_object() {
        return Err(AircraftError::Incomplete("body is not an object"));
    }
    let body: PointBody = serde_json::from_value(value)?;
    let mut contacts: Vec<Contact> = body
        .ac
        .into_iter()
        .filter_map(|raw| serde_json::from_value::<RawAircraft>(raw).ok())
        .filter_map(|raw| contact(raw, lat, lon))
        .filter(|c| c.distance_km <= radius_km)
        .collect();
    contacts.sort_by(|a, b| a.distance_km.total_cmp(&b.distance_km));
    Ok(contacts)
}

/// The altitude in feet, or `None` on the ground or when unknown.
fn altitude_ft(raw: &RawAircraft) -> Option<f64> {
    match &raw.alt_baro {
        Some(serde_json::Value::Number(n)) => n.as_f64(),
        Some(_) => None,
        None => raw.alt_geom,
    }
}

fn name(raw: &RawAircraft) -> Option<String> {
    [&raw.flight, &raw.r, &raw.hex]
        .into_iter()
        .flatten()
        .map(|s| s.trim())
        .find(|s| !s.is_empty())
        .map(str::to_uppercase)
}

fn degrees(value: f64) -> u16 {
    value.round().rem_euclid(360.0) as u16
}

fn contact(raw: RawAircraft, home_lat: f64, home_lon: f64) -> Option<Contact> {
    let (lat, lon) = (raw.lat?, raw.lon?);
    if raw.seen_pos.is_some_and(|s| s > MAX_POSITION_AGE_S) {
        return None;
    }
    let feet = altitude_ft(&raw)?;
    let distance = distance_km(home_lat, home_lon, lat, lon);
    Some(Contact {
        callsign: name(&raw)?,
        altitude_m: ((feet * M_PER_FT / 10.0).round() * 10.0) as i32,
        speed_kmh: raw
            .gs
            .map(|kt| ((kt * KM_PER_NM / 10.0).round() * 10.0) as u16),
        track: raw.track.or(raw.true_heading).map(degrees),
        distance_km: (distance * 10.0).round() / 10.0,
        bearing: degrees(bearing_deg(home_lat, home_lon, lat, lon)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOME: (f64, f64) = (50.90, 4.48);

    #[test]
    fn the_url_rounds_the_position_and_asks_in_nautical_miles() {
        assert_eq!(
            point_url(50.84567, 4.3449, 10.0),
            "https://api.adsb.lol/v2/point/50.85/4.34/6"
        );
        assert_eq!(
            point_url(-33.8688, 151.2093, 25.0),
            "https://api.adsb.lol/v2/point/-33.87/151.21/15"
        );
    }

    fn body(aircraft: &str) -> String {
        format!(r#"{{"ac":[{aircraft}],"msg":"No error","now":1,"total":1}}"#)
    }

    #[test]
    fn an_airborne_aircraft_is_converted_to_metric() {
        let json = body(
            r#"{"hex":"400f9a","flight":"BAW876  ","alt_baro":37000,"gs":475.0,"track":104.9,"lat":50.95,"lon":4.48,"seen_pos":0.4}"#,
        );
        let contacts = parse_point(&json, HOME.0, HOME.1, 10.0).unwrap();
        assert_eq!(
            contacts,
            vec![Contact {
                callsign: "BAW876".into(),
                altitude_m: 11_280,
                speed_kmh: Some(880),
                track: Some(105),
                distance_km: 5.6,
                bearing: 0,
            }]
        );
    }

    #[test]
    fn aircraft_on_the_ground_or_without_position_are_skipped() {
        let json = body(
            r#"{"hex":"44b0c3","r":"OO-LFC","alt_baro":"ground","lat":50.9,"lon":4.46},
               {"hex":"448171","flight":"BIRD395","alt_baro":2000},
               {"hex":"4952c4","flight":"OLD1","alt_baro":3000,"lat":50.91,"lon":4.48,"seen_pos":120}"#,
        );
        assert!(parse_point(&json, HOME.0, HOME.1, 10.0).unwrap().is_empty());
    }

    #[test]
    fn the_radius_is_applied_and_the_nearest_comes_first() {
        let json = body(
            r#"{"hex":"a","flight":"FAR","alt_baro":1000,"lat":51.0,"lon":4.48},
               {"hex":"b","flight":"OUT","alt_baro":1000,"lat":51.2,"lon":4.48},
               {"hex":"c","flight":"NEAR","alt_baro":1000,"lat":50.91,"lon":4.48}"#,
        );
        let names: Vec<_> = parse_point(&json, HOME.0, HOME.1, 15.0)
            .unwrap()
            .into_iter()
            .map(|c| c.callsign)
            .collect();
        assert_eq!(names, ["NEAR", "FAR"]);
    }

    #[test]
    fn the_name_falls_back_to_registration_then_address() {
        let json = body(
            r#"{"hex":"44ce77","r":"OO-ABC","flight":"  ","alt_baro":500,"lat":50.91,"lon":4.48},
               {"hex":"3490c5","alt_baro":500,"lat":50.92,"lon":4.48}"#,
        );
        let names: Vec<_> = parse_point(&json, HOME.0, HOME.1, 10.0)
            .unwrap()
            .into_iter()
            .map(|c| c.callsign)
            .collect();
        assert_eq!(names, ["OO-ABC", "3490C5"]);
    }

    #[test]
    fn geometric_altitude_and_true_heading_stand_in_when_alone() {
        let json = body(
            r#"{"hex":"a","flight":"X1","alt_geom":1000,"true_heading":-10,"lat":50.91,"lon":4.48}"#,
        );
        let contact = &parse_point(&json, HOME.0, HOME.1, 10.0).unwrap()[0];
        assert_eq!(contact.altitude_m, 300);
        assert_eq!(contact.track, Some(350));
        assert_eq!(contact.speed_kmh, None);
    }

    #[test]
    fn a_malformed_aircraft_is_skipped_but_a_malformed_body_is_an_error() {
        let json = body(r#"{"hex":"a","flight":"X1","alt_baro":1000,"lat":"north","lon":4.48}"#);
        assert!(parse_point(&json, HOME.0, HOME.1, 10.0).unwrap().is_empty());
        assert!(parse_point("[]", HOME.0, HOME.1, 10.0).is_err());
        assert!(parse_point(r#"{"msg":"x"}"#, HOME.0, HOME.1, 10.0).is_err());
        assert!(parse_point("<html>", HOME.0, HOME.1, 10.0).is_err());
    }
}
