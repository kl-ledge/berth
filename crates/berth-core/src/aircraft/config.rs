//! The aircraft widget's settings, kept in `settings.json` and set from its
//! settings page, and the position they search around.
//!
//! A value out of range is clamped or dropped as the settings are read, never
//! a panic. The adsb.lol key never leaves the core for the views: the snapshot
//! only says whether one is set ([`AircraftSettingsView`]).

use serde::{Deserialize, Serialize};

use crate::settings::Place;

/// Radius searched by default, in km.
pub const DEFAULT_RADIUS_KM: u16 = 10;
/// Smallest radius the settings page offers, in km.
pub const RADIUS_KM_MIN: u16 = 2;
/// Largest radius the settings page offers, in km.
pub const RADIUS_KM_MAX: u16 = 30;
/// Requests a day without a key: adsb.lol allows 500 per IP, some are kept
/// for a restart of Berth, which forgets the count.
const QUOTA_WITHOUT_KEY: u32 = 450;
/// Requests a day with a free adsb.lol key (1 000), with the same margin.
const QUOTA_WITH_KEY: u32 = 950;

/// A point on the Earth, in degrees.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Coords {
    /// Latitude, within `-90..=90`.
    pub latitude: f64,
    /// Longitude, within `-180..=180`.
    pub longitude: f64,
}

impl Coords {
    /// Whether both values are finite and in range.
    pub fn is_valid(self) -> bool {
        (-90.0..=90.0).contains(&self.latitude) && (-180.0..=180.0).contains(&self.longitude)
    }
}

/// What the aircraft settings page sets.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AircraftSettings {
    /// Whether to search around the weather place instead of [`Self::position`].
    pub follow_weather: bool,
    /// The house, kept while the weather place is followed so it comes back.
    pub position: Option<Coords>,
    /// Radius in km, within [`RADIUS_KM_MIN`]`..=`[`RADIUS_KM_MAX`].
    pub radius_km: u16,
    /// adsb.lol API key, sent as `x-api-key`; never blank.
    pub api_key: Option<String>,
}

impl Default for AircraftSettings {
    fn default() -> Self {
        AircraftSettings {
            follow_weather: true,
            position: None,
            radius_km: DEFAULT_RADIUS_KM,
            api_key: None,
        }
    }
}

/// The aircraft settings as the snapshot shows them: the key reduced to
/// whether one is set.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AircraftSettingsView {
    /// Whether the weather place is followed.
    pub follow_weather: bool,
    /// The house's position, when entered.
    pub position: Option<Coords>,
    /// Radius in km.
    pub radius_km: u16,
    /// Whether an adsb.lol key is set.
    pub has_key: bool,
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

/// A key trimmed, or `None` when blank.
pub fn clean_key(key: Option<String>) -> Option<String> {
    key.map(|k| k.trim().to_owned()).filter(|k| !k.is_empty())
}

impl AircraftSettings {
    /// The settings with the radius in range, an invalid position dropped and a
    /// blank key removed.
    pub fn clamped(mut self) -> AircraftSettings {
        self.radius_km = self.radius_km.clamp(RADIUS_KM_MIN, RADIUS_KM_MAX);
        self.position = self.position.filter(|p| p.is_valid());
        self.api_key = clean_key(self.api_key);
        self
    }

    /// What the snapshot shows of these settings.
    pub fn view(&self) -> AircraftSettingsView {
        AircraftSettingsView {
            follow_weather: self.follow_weather,
            position: self.position,
            radius_km: self.radius_km,
            has_key: self.api_key.is_some(),
        }
    }

    /// The position and limits to use: `place` while the weather place is
    /// followed, else the house's position; `None` when that one is missing.
    pub fn home(&self, place: Option<&Place>) -> Option<Home> {
        let at = if self.follow_weather {
            place.map(|p| Coords {
                latitude: p.latitude,
                longitude: p.longitude,
            })
        } else {
            self.position
        };
        let at = at.filter(|p| p.is_valid())?;
        Some(Home {
            latitude: at.latitude,
            longitude: at.longitude,
            radius_km: f64::from(self.radius_km),
            daily_quota: if self.api_key.is_some() {
                QUOTA_WITH_KEY
            } else {
                QUOTA_WITHOUT_KEY
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place() -> Place {
        Place {
            name: "Lyon".into(),
            region: "Auvergne-Rhône-Alpes".into(),
            latitude: 45.76,
            longitude: 4.84,
        }
    }

    const HOUSE: Coords = Coords {
        latitude: 45.7,
        longitude: 4.9,
    };

    #[test]
    fn by_default_the_weather_place_and_ten_km_apply() {
        let home = AircraftSettings::default().home(Some(&place())).unwrap();
        assert_eq!(
            home,
            Home {
                latitude: 45.76,
                longitude: 4.84,
                radius_km: 10.0,
                daily_quota: 450,
            }
        );
        assert_eq!(AircraftSettings::default().home(None), None);
    }

    #[test]
    fn the_house_is_used_once_the_weather_place_is_not_followed() {
        let settings = AircraftSettings {
            follow_weather: false,
            position: Some(HOUSE),
            ..AircraftSettings::default()
        };
        let home = settings.home(Some(&place())).unwrap();
        assert_eq!((home.latitude, home.longitude), (45.7, 4.9));
        let unset = AircraftSettings {
            follow_weather: false,
            ..AircraftSettings::default()
        };
        assert_eq!(unset.home(Some(&place())), None);
    }

    #[test]
    fn a_key_raises_the_quota() {
        let settings = AircraftSettings {
            api_key: Some("k".into()),
            ..AircraftSettings::default()
        };
        assert_eq!(settings.home(Some(&place())).unwrap().daily_quota, 950);
    }

    #[test]
    fn clamping_fixes_the_radius_the_position_and_the_key() {
        let settings = AircraftSettings {
            follow_weather: false,
            position: Some(Coords {
                latitude: 95.0,
                longitude: 4.0,
            }),
            radius_km: 99,
            api_key: Some("   ".into()),
        }
        .clamped();
        assert_eq!(settings.radius_km, 30);
        assert_eq!(settings.position, None);
        assert_eq!(settings.api_key, None);
        assert_eq!(
            AircraftSettings {
                radius_km: 0,
                ..AircraftSettings::default()
            }
            .clamped()
            .radius_km,
            2
        );
        assert_eq!(clean_key(Some(" abc ".into())).as_deref(), Some("abc"));
    }

    #[test]
    fn the_view_hides_the_key() {
        let settings = AircraftSettings {
            api_key: Some("secret".into()),
            ..AircraftSettings::default()
        };
        let json = serde_json::to_value(settings.view()).unwrap();
        assert_eq!(
            json,
            serde_json::json!({
                "followWeather": true,
                "position": null,
                "radiusKm": 10,
                "hasKey": true
            })
        );
    }
}
