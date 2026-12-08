//! The widget's own configuration, `aircraft.json` next to `settings.json`,
//! and the position it searches around.
//!
//! Every field is optional. Without a position in the file the weather place
//! stands in; a value out of range is ignored, never a panic.

use serde::Deserialize;

use crate::settings::Place;

/// Radius searched when the file does not set one, in km.
pub const DEFAULT_RADIUS_KM: f64 = 10.0;
const RADIUS_KM: std::ops::RangeInclusive<f64> = 1.0..=50.0;
/// Requests a day without a key: adsb.lol allows 500 per IP, some are kept
/// for a restart of Berth that forgets the count.
const DEFAULT_DAILY_QUOTA: u32 = 450;
const DAILY_QUOTA: std::ops::RangeInclusive<u32> = 50..=360_000;

/// What `aircraft.json` may set.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AircraftConfig {
    /// Latitude of the house, in degrees.
    pub latitude: Option<f64>,
    /// Longitude of the house, in degrees.
    pub longitude: Option<f64>,
    /// Radius in km, within `1..=50`.
    pub radius_km: Option<f64>,
    /// adsb.lol API key, sent as `x-api-key`.
    pub api_key: Option<String>,
    /// Requests a day the key allows, within `50..=360000`.
    pub daily_quota: Option<u32>,
}

/// Where and how far to look, and how much the quota allows.
#[derive(Debug, Clone, PartialEq)]
pub struct Home {
    /// Latitude in degrees.
    pub latitude: f64,
    /// Longitude in degrees.
    pub longitude: f64,
    /// Radius in km.
    pub radius_km: f64,
    /// Requests a day.
    pub daily_quota: u32,
}

impl AircraftConfig {
    /// Reads the file's text. A file that does not parse is the empty
    /// configuration, so the weather place still applies.
    pub fn parse(text: &str) -> AircraftConfig {
        serde_json::from_str(text).unwrap_or_default()
    }

    /// The key to send, when one is set and not blank.
    pub fn key(&self) -> Option<&str> {
        self.api_key.as_deref().map(str::trim).filter(|k| !k.is_empty())
    }

    /// The position and limits to use: the file's position when it has a valid
    /// one, else `place`'s; `None` when neither gives one.
    pub fn home(&self, place: Option<&Place>) -> Option<Home> {
        let own = match (self.latitude, self.longitude) {
            (Some(lat), Some(lon)) if valid(lat, lon) => Some((lat, lon)),
            _ => None,
        };
        let (latitude, longitude) =
            own.or_else(|| place.map(|p| (p.latitude, p.longitude)).filter(|&(a, o)| valid(a, o)))?;
        let radius_km = self
            .radius_km
            .filter(|r| RADIUS_KM.contains(r))
            .unwrap_or(DEFAULT_RADIUS_KM);
        let daily_quota = self
            .daily_quota
            .filter(|q| self.key().is_some() && DAILY_QUOTA.contains(q))
            .unwrap_or(DEFAULT_DAILY_QUOTA);
        Some(Home {
            latitude,
            longitude,
            radius_km,
            daily_quota,
        })
    }
}

fn valid(lat: f64, lon: f64) -> bool {
    (-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lon)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place() -> Place {
        Place {
            name: "Bruxelles".into(),
            region: "Belgique".into(),
            latitude: 50.85,
            longitude: 4.35,
        }
    }

    #[test]
    fn the_file_position_wins_over_the_weather_place() {
        let config = AircraftConfig::parse(r#"{"latitude": 50.9, "longitude": 4.48, "radiusKm": 5}"#);
        assert_eq!(
            config.home(Some(&place())),
            Some(Home {
                latitude: 50.9,
                longitude: 4.48,
                radius_km: 5.0,
                daily_quota: 450,
            })
        );
    }

    #[test]
    fn without_a_file_the_weather_place_and_ten_km_apply() {
        let home = AircraftConfig::default().home(Some(&place())).unwrap();
        assert_eq!((home.latitude, home.longitude, home.radius_km), (50.85, 4.35, 10.0));
    }

    #[test]
    fn without_a_file_or_a_place_there_is_no_home() {
        assert_eq!(AircraftConfig::default().home(None), None);
    }

    #[test]
    fn a_broken_file_or_bad_values_fall_back() {
        assert_eq!(AircraftConfig::parse("{oops"), AircraftConfig::default());
        let config = AircraftConfig::parse(r#"{"latitude": 95, "longitude": 4, "radiusKm": 500}"#);
        let home = config.home(Some(&place())).unwrap();
        assert_eq!((home.latitude, home.radius_km), (50.85, 10.0));
        assert_eq!(AircraftConfig::parse(r#"{"latitude": 50.9}"#).home(None), None);
    }

    #[test]
    fn the_quota_rises_only_with_a_key() {
        let without = AircraftConfig::parse(r#"{"dailyQuota": 7200}"#);
        assert_eq!(without.home(Some(&place())).unwrap().daily_quota, 450);
        let with = AircraftConfig::parse(r#"{"apiKey": " k ", "dailyQuota": 7200}"#);
        assert_eq!(with.key(), Some("k"));
        assert_eq!(with.home(Some(&place())).unwrap().daily_quota, 7200);
        let blank = AircraftConfig::parse(r#"{"apiKey": "  ", "dailyQuota": 7200}"#);
        assert_eq!(blank.key(), None);
        assert_eq!(blank.home(Some(&place())).unwrap().daily_quota, 450);
    }
}
