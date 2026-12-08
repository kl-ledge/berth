//! The weather refresh cycle as the core sees it: which place to fetch, and
//! what a fetch result turns the published state into.
//!
//! Each place change starts a new generation, so a response for an earlier
//! place that lands late is discarded.

use crate::settings::Place;
use crate::weather::{Forecast, WeatherView};

use super::Core;

/// A forecast fetch to run: the place, and the generation to report it with.
#[derive(Debug, Clone, PartialEq)]
pub struct WeatherRequest {
    /// Generation the result must be reported with.
    pub generation: u64,
    /// Place to fetch the forecast for.
    pub place: Place,
}

impl Core {
    /// Chooses the weather location, or clears it with `None`. The previous
    /// forecast is dropped: the view shows the new place loading, or unset.
    pub fn set_place(&mut self, place: Option<Place>) {
        self.weather_generation += 1;
        self.weather = match &place {
            Some(p) => WeatherView::Loading {
                place: p.name.clone(),
            },
            None => WeatherView::Unset,
        };
        self.settings.place = place;
    }

    /// The fetch the app should run now, if a place is chosen.
    pub fn weather_request(&self) -> Option<WeatherRequest> {
        self.settings.place.clone().map(|place| WeatherRequest {
            generation: self.weather_generation,
            place,
        })
    }

    /// Applies the outcome of the fetch made for `generation`: a forecast, or
    /// `None` when the fetch failed. A failure keeps the last forecast marked
    /// stale, or shows the place unavailable when there is none.
    ///
    /// Returns `false`, changing nothing, when the place changed since the
    /// request was made.
    pub fn weather_fetched(&mut self, generation: u64, forecast: Option<Forecast>) -> bool {
        let Some(place) = self.settings.place.as_ref().map(|p| p.name.clone()) else {
            return false;
        };
        if generation != self.weather_generation {
            return false;
        }
        let last = match &self.weather {
            WeatherView::Ready { forecast, .. } => Some(forecast.clone()),
            _ => None,
        };
        self.weather = match (forecast, last) {
            (Some(forecast), _) => WeatherView::Ready {
                place,
                forecast,
                stale: false,
            },
            (None, Some(forecast)) => WeatherView::Ready {
                place,
                forecast,
                stale: true,
            },
            (None, None) => WeatherView::Unavailable { place },
        };
        true
    }
}

#[cfg(test)]
mod tests {
    use crate::core::Core;
    use crate::layout::{MonitorId, MonitorInfo, Rect};
    use crate::settings::{Place, Settings};
    use crate::weather::{Forecast, Sky, WeatherView};

    fn place(name: &str) -> Place {
        Place {
            name: name.into(),
            region: "Île-de-France, France".into(),
            latitude: 48.85,
            longitude: 2.35,
        }
    }

    fn forecast(temperature: i16) -> Forecast {
        Forecast {
            temperature,
            sky: Sky::PartlyCloudy,
            today_min: 7,
            today_max: 13,
            days: vec![],
            fetched_at_ms: 1,
        }
    }

    fn core(place: Option<Place>) -> Core {
        let monitor = MonitorInfo {
            id: MonitorId("a".into()),
            bounds: Rect {
                x: 0,
                y: 0,
                w: 1920,
                h: 1000,
            },
            work: Rect {
                x: 0,
                y: 0,
                w: 1920,
                h: 1000,
            },
            dpi_scale: 1.0,
            primary: true,
        };
        let settings = Settings {
            place,
            ..Settings::default()
        };
        Core::new(settings, vec![monitor], "0.1.0")
    }

    fn weather(c: &Core) -> WeatherView {
        c.snapshot().weather
    }

    #[test]
    fn a_place_at_startup_is_loading_and_requested() {
        let c = core(Some(place("Paris")));
        assert_eq!(
            weather(&c),
            WeatherView::Loading {
                place: "Paris".into()
            }
        );
        assert_eq!(c.weather_request().unwrap().place, place("Paris"));
    }

    #[test]
    fn successful_refresh_is_ready() {
        let mut c = core(Some(place("Paris")));
        let generation = c.weather_request().unwrap().generation;
        assert!(c.weather_fetched(generation, Some(forecast(12))));
        assert_eq!(
            weather(&c),
            WeatherView::Ready {
                place: "Paris".into(),
                forecast: forecast(12),
                stale: false
            }
        );
    }

    #[test]
    fn failed_refresh_keeps_last_forecast_as_stale() {
        let mut c = core(Some(place("Paris")));
        let generation = c.weather_request().unwrap().generation;
        c.weather_fetched(generation, Some(forecast(12)));
        assert!(c.weather_fetched(generation, None));
        assert_eq!(
            weather(&c),
            WeatherView::Ready {
                place: "Paris".into(),
                forecast: forecast(12),
                stale: true
            }
        );
        c.weather_fetched(generation, Some(forecast(9)));
        assert_eq!(
            weather(&c),
            WeatherView::Ready {
                place: "Paris".into(),
                forecast: forecast(9),
                stale: false
            }
        );
    }

    #[test]
    fn failed_first_refresh_is_unavailable() {
        let mut c = core(Some(place("Paris")));
        let generation = c.weather_request().unwrap().generation;
        c.weather_fetched(generation, None);
        assert_eq!(
            weather(&c),
            WeatherView::Unavailable {
                place: "Paris".into()
            }
        );
    }

    #[test]
    fn clearing_the_place_is_unset() {
        let mut c = core(Some(place("Paris")));
        let generation = c.weather_request().unwrap().generation;
        c.weather_fetched(generation, Some(forecast(12)));
        c.set_place(None);
        assert_eq!(weather(&c), WeatherView::Unset);
        assert!(c.weather_request().is_none());
        assert!(c.settings().place.is_none());
    }

    #[test]
    fn changing_place_drops_the_old_forecast_and_late_results() {
        let mut c = core(Some(place("Paris")));
        let old = c.weather_request().unwrap().generation;
        c.weather_fetched(old, Some(forecast(12)));
        c.set_place(Some(place("Bordeaux")));
        assert_eq!(
            weather(&c),
            WeatherView::Loading {
                place: "Bordeaux".into()
            }
        );
        assert_eq!(c.settings().place, Some(place("Bordeaux")));
        assert!(!c.weather_fetched(old, Some(forecast(3))));
        assert_eq!(
            weather(&c),
            WeatherView::Loading {
                place: "Bordeaux".into()
            }
        );
        // A failure for Bordeaux finds no Bordeaux forecast: Paris's is not reused.
        let new = c.weather_request().unwrap().generation;
        assert_ne!(new, old);
        c.weather_fetched(new, None);
        assert_eq!(
            weather(&c),
            WeatherView::Unavailable {
                place: "Bordeaux".into()
            }
        );
    }

    #[test]
    fn no_place_is_unset() {
        let c = core(None);
        assert_eq!(weather(&c), WeatherView::Unset);
        assert!(c.weather_request().is_none());
    }

    #[test]
    fn unreachable_service_makes_each_new_place_unavailable() {
        // Without an HTTP client the app reports every request as failed.
        let mut c = core(Some(place("Paris")));
        let request = c.weather_request().unwrap();
        c.weather_fetched(request.generation, None);
        assert_eq!(
            weather(&c),
            WeatherView::Unavailable {
                place: "Paris".into()
            }
        );
        c.set_place(Some(place("Bordeaux")));
        let request = c.weather_request().unwrap();
        assert!(c.weather_fetched(request.generation, None));
        assert_eq!(
            weather(&c),
            WeatherView::Unavailable {
                place: "Bordeaux".into()
            }
        );
    }
}
