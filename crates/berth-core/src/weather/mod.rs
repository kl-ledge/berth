//! Weather data published to the views, and the pure half of the Open-Meteo
//! client: request URLs, response parsing and WMO code mapping.
//!
//! Nothing here touches the network; the app fetches the URLs built here and
//! hands the bodies to the parsers.

mod parse;
mod schedule;
mod wmo;

use serde::{Deserialize, Serialize};

pub use parse::{forecast_url, parse_forecast, parse_places, search_url};
pub use schedule::next_refresh_delay;
pub use wmo::{sky_from_wmo, sky_label};

/// The kind of sky a forecast shows, one pictogram each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Sky {
    /// Clear sky.
    Clear,
    /// Mainly clear or partly cloudy.
    PartlyCloudy,
    /// Overcast.
    Cloudy,
    /// Fog or rime fog.
    Fog,
    /// Drizzle, freezing included.
    Drizzle,
    /// Rain, freezing included.
    Rain,
    /// Snow fall or snow grains.
    Snow,
    /// Rain or snow showers.
    Showers,
    /// Thunderstorm, with or without hail.
    Thunder,
}

/// One of the days after today.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Day {
    /// Day of the week, 0 = Monday.
    pub weekday: u8,
    /// Lowest temperature, rounded to the degree Celsius.
    pub min: i16,
    /// Highest temperature, rounded to the degree Celsius.
    pub max: i16,
    /// The day's sky.
    pub sky: Sky,
}

/// The weather now, today's range and the five following days.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Forecast {
    /// Current temperature, rounded to the degree Celsius.
    pub temperature: i16,
    /// Current sky.
    pub sky: Sky,
    /// Today's lowest temperature.
    pub today_min: i16,
    /// Today's highest temperature.
    pub today_max: i16,
    /// Up to five days after today, in order.
    pub days: Vec<Day>,
    /// When the forecast was received, in milliseconds since the Unix epoch.
    pub fetched_at_ms: u64,
}

/// What the weather widget shows.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum WeatherView {
    /// No place chosen.
    Unset,
    /// A place is chosen and its first forecast is on its way.
    Loading {
        /// Name of the place.
        place: String,
    },
    /// A forecast is known for the place.
    Ready {
        /// Name of the place.
        place: String,
        /// The last forecast received.
        forecast: Forecast,
        /// Whether the last refresh failed, so the forecast is getting old.
        stale: bool,
    },
    /// No forecast could be fetched for the place.
    Unavailable {
        /// Name of the place.
        place: String,
    },
}

/// Why an Open-Meteo response could not be read.
#[derive(Debug, thiserror::Error)]
pub enum WeatherError {
    /// The body is not the JSON shape expected.
    #[error("unexpected weather response: {0}")]
    Json(#[from] serde_json::Error),
    /// The body parsed but lacks a value the forecast needs.
    #[error("incomplete weather response: {0}")]
    Incomplete(&'static str),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wire_format_matches_the_typescript_mirror() {
        let view = WeatherView::Ready {
            place: "Paris".into(),
            forecast: Forecast {
                temperature: 12,
                sky: Sky::PartlyCloudy,
                today_min: 7,
                today_max: 13,
                days: vec![Day {
                    weekday: 0,
                    min: 6,
                    max: 11,
                    sky: Sky::Rain,
                }],
                fetched_at_ms: 1,
            },
            stale: true,
        };
        assert_eq!(
            serde_json::to_value(&view).unwrap(),
            serde_json::json!({
                "state": "ready",
                "place": "Paris",
                "forecast": {
                    "temperature": 12,
                    "sky": "partlyCloudy",
                    "todayMin": 7,
                    "todayMax": 13,
                    "days": [{ "weekday": 0, "min": 6, "max": 11, "sky": "rain" }],
                    "fetchedAtMs": 1
                },
                "stale": true
            })
        );
        assert_eq!(
            serde_json::to_value(WeatherView::Loading {
                place: "Paris".into()
            })
            .unwrap(),
            serde_json::json!({ "state": "loading", "place": "Paris" })
        );
    }
}
