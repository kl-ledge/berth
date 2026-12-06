//! Open-Meteo request URLs and response parsing.
//!
//! Every body is treated as untrusted: anything unexpected is a
//! [`WeatherError`], never a panic.

use serde::de::DeserializeOwned;
use serde::Deserialize;

use crate::settings::Place;

use super::{sky_from_wmo, Day, Forecast, WeatherError};

const FORECAST_API: &str = "https://api.open-meteo.com/v1/forecast";
const SEARCH_API: &str = "https://geocoding-api.open-meteo.com/v1/search";
/// Today and the five days the large tile lists.
const FORECAST_DAYS: usize = 6;

/// The forecast request for `place`: current temperature and sky, and six
/// days (today and the five after) of sky and temperature range, in the
/// place's own time zone.
pub fn forecast_url(place: &Place) -> String {
    format!(
        "{FORECAST_API}?latitude={}&longitude={}&current=temperature_2m,weather_code\
         &daily=weather_code,temperature_2m_max,temperature_2m_min&timezone=auto\
         &forecast_days={FORECAST_DAYS}",
        place.latitude, place.longitude
    )
}

/// The geocoding request for `query`, percent-encoded, in French, five results.
pub fn search_url(query: &str) -> String {
    format!(
        "{SEARCH_API}?name={}&count=5&language=fr&format=json",
        percent_encode(query)
    )
}

/// Encodes every byte but RFC 3986 unreserved characters.
fn percent_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// Parses a JSON object body. serde would also read a struct from an array,
/// so an empty `[]` would pass as a search without results.
fn object<T: DeserializeOwned>(json: &str) -> Result<T, WeatherError> {
    let value: serde_json::Value = serde_json::from_str(json)?;
    if !value.is_object() {
        return Err(WeatherError::Incomplete("body is not an object"));
    }
    Ok(serde_json::from_value(value)?)
}

#[derive(Deserialize)]
struct ForecastBody {
    current: Current,
    daily: Daily,
}

#[derive(Deserialize)]
struct Current {
    temperature_2m: f64,
    weather_code: u16,
}

#[derive(Deserialize)]
struct Daily {
    time: Vec<String>,
    weather_code: Vec<u16>,
    temperature_2m_max: Vec<f64>,
    temperature_2m_min: Vec<f64>,
}

/// Rounds to the degree, half away from zero; out-of-range values saturate.
fn degrees(celsius: f64) -> i16 {
    celsius.round() as i16
}

/// Day of the week of an ISO `YYYY-MM-DD` date, 0 = Monday.
fn weekday(date: &str) -> Option<u8> {
    let mut parts = date.splitn(3, '-').map(str::parse::<i64>);
    let (y, m, d) = (
        parts.next()?.ok()?,
        parts.next()?.ok()?,
        parts.next()?.ok()?,
    );
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    // Days since 1970-01-01 (a Thursday), after Howard Hinnant's days_from_civil.
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    u8::try_from((days + 3).rem_euclid(7)).ok()
}

/// Reads a forecast response received at `now_ms`.
///
/// # Errors
///
/// [`WeatherError`] when the body is not the expected JSON, when the daily
/// series differ in length or lack today, or when a date is malformed.
pub fn parse_forecast(json: &str, now_ms: u64) -> Result<Forecast, WeatherError> {
    let body: ForecastBody = object(json)?;
    let daily = &body.daily;
    let len = daily.time.len();
    if [
        daily.weather_code.len(),
        daily.temperature_2m_max.len(),
        daily.temperature_2m_min.len(),
    ]
    .iter()
    .any(|&n| n != len)
    {
        return Err(WeatherError::Incomplete("daily series differ in length"));
    }
    if len == 0 {
        return Err(WeatherError::Incomplete("no daily values"));
    }
    let days = (1..len.min(FORECAST_DAYS))
        .map(|i| {
            Ok(Day {
                weekday: weekday(&daily.time[i]).ok_or(WeatherError::Incomplete("bad date"))?,
                min: degrees(daily.temperature_2m_min[i]),
                max: degrees(daily.temperature_2m_max[i]),
                sky: sky_from_wmo(daily.weather_code[i]),
            })
        })
        .collect::<Result<Vec<_>, WeatherError>>()?;
    Ok(Forecast {
        temperature: degrees(body.current.temperature_2m),
        sky: sky_from_wmo(body.current.weather_code),
        today_min: degrees(daily.temperature_2m_min[0]),
        today_max: degrees(daily.temperature_2m_max[0]),
        days,
        fetched_at_ms: now_ms,
    })
}

#[derive(Deserialize)]
struct SearchBody {
    #[serde(default)]
    results: Vec<SearchHit>,
}

#[derive(Deserialize)]
struct SearchHit {
    name: String,
    latitude: f64,
    longitude: f64,
    #[serde(default)]
    admin1: Option<String>,
    #[serde(default)]
    country: Option<String>,
}

/// Reads a geocoding response; no `results` key means no match. The region
/// joins the first administrative area and the country, so that places of
/// the same name can be told apart.
///
/// # Errors
///
/// [`WeatherError`] when the body is not the expected JSON object.
pub fn parse_places(json: &str) -> Result<Vec<Place>, WeatherError> {
    let body: SearchBody = object(json)?;
    Ok(body
        .results
        .into_iter()
        .map(|hit| Place {
            region: [hit.admin1, hit.country]
                .into_iter()
                .flatten()
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
                .join(", "),
            name: hit.name,
            latitude: hit.latitude,
            longitude: hit.longitude,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::weather::{Day, Sky};

    const FORECAST: &str = include_str!("../../tests/fixtures/openmeteo-forecast.json");
    const SEARCH: &str = include_str!("../../tests/fixtures/openmeteo-search.json");

    #[test]
    fn parses_recorded_forecast() {
        let f = parse_forecast(FORECAST, 42).unwrap();
        assert_eq!((f.temperature, f.sky), (5, Sky::Cloudy));
        assert_eq!((f.today_min, f.today_max), (2, 5));
        assert_eq!(f.fetched_at_ms, 42);
        assert_eq!(
            f.days,
            vec![
                Day {
                    weekday: 0,
                    min: 0,
                    max: 3,
                    sky: Sky::Fog
                },
                Day {
                    weekday: 1,
                    min: 0,
                    max: 3,
                    sky: Sky::Cloudy
                },
                Day {
                    weekday: 2,
                    min: 3,
                    max: 12,
                    sky: Sky::Cloudy
                },
                Day {
                    weekday: 3,
                    min: 7,
                    max: 11,
                    sky: Sky::Rain
                },
                Day {
                    weekday: 4,
                    min: 3,
                    max: 11,
                    sky: Sky::Cloudy
                },
            ]
        );
    }

    #[test]
    fn parses_recorded_search_results() {
        let places = parse_places(SEARCH).unwrap();
        assert_eq!(places.len(), 5);
        assert_eq!(
            places[0],
            Place {
                name: "Paris".into(),
                region: "Île-de-France, France".into(),
                latitude: 48.85341,
                longitude: 2.3488,
            }
        );
        assert_eq!(places[1].region, "Texas, États-Unis");
    }

    #[test]
    fn search_with_no_results_is_empty() {
        assert_eq!(
            parse_places(r#"{"generationtime_ms":0.11944771}"#).unwrap(),
            vec![]
        );
    }

    #[test]
    fn unexpected_json_is_an_error_not_a_panic() {
        for body in ["{}", "[]", "<html>", "", r#"{"daily":{"time":[]}}"#] {
            assert!(parse_forecast(body, 0).is_err(), "forecast {body:?}");
        }
        for body in ["[]", "<html>", "", r#"{"results":[{"name":"x"}]}"#] {
            assert!(parse_places(body).is_err(), "places {body:?}");
        }
        let no_today = FORECAST.replace("\"2026-12-06\",", "");
        assert!(parse_forecast(&no_today, 0).is_err());
    }

    #[test]
    fn search_url_percent_encodes_the_query() {
        assert_eq!(
            search_url("Saint-Étienne"),
            "https://geocoding-api.open-meteo.com/v1/search?name=Saint-%C3%89tienne&count=5&language=fr&format=json"
        );
        assert!(search_url("a b&c").contains("name=a%20b%26c&"));
    }

    #[test]
    fn forecast_url_names_the_variables() {
        let place = Place {
            name: "Paris".into(),
            region: String::new(),
            latitude: 48.85341,
            longitude: 2.3488,
        };
        assert_eq!(
            forecast_url(&place),
            "https://api.open-meteo.com/v1/forecast?latitude=48.85341&longitude=2.3488&current=temperature_2m,weather_code&daily=weather_code,temperature_2m_max,temperature_2m_min&timezone=auto&forecast_days=6"
        );
    }
}
