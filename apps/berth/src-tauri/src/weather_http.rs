//! The only code that touches the network: Open-Meteo forecast and place
//! search over HTTPS, and the refresh loop that keeps the forecast current.
//!
//! The loop fetches at startup when a place is set, again whenever
//! [`WeatherHttp::wake`] is called (a place change), then after the delay
//! [`next_refresh_delay`] picks: 30 minutes, or sooner after a failure. When
//! no HTTP client could be built every fetch fails, so the tile shows the
//! place unavailable instead of loading forever. The core lock is never held across a request: the loop takes the request,
//! releases the lock, fetches, then reports the result with its generation so
//! that a late answer for a previous place is discarded by the core.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use berth_core::settings::Place;
use berth_core::weather::{
    forecast_url, next_refresh_delay, parse_forecast, parse_places, search_url, Forecast,
};
use tauri::{AppHandle, Manager};
use tokio::sync::Notify;

use crate::app::{sync_and_publish_later, Shared};
use crate::log;

const TIMEOUT: Duration = Duration::from_secs(10);

/// The shared HTTP client, if one could be built, and the signal that wakes
/// the refresh loop.
pub struct WeatherHttp {
    client: Option<reqwest::Client>,
    wake: Notify,
}

impl WeatherHttp {
    /// Builds the client, with a 10 s deadline per request. A client that
    /// cannot be built (TLS backend failing to start) is logged, and every
    /// request then fails.
    pub fn new() -> WeatherHttp {
        let client = reqwest::Client::builder()
            .timeout(TIMEOUT)
            .user_agent(concat!("Berth/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|e| log::line(&format!("weather: no HTTP client: {e}")))
            .ok();
        WeatherHttp {
            client,
            wake: Notify::new(),
        }
    }

    /// Asks the refresh loop to fetch now. A wake sent while a fetch runs is
    /// kept, so the loop fetches again right after.
    pub fn wake(&self) {
        self.wake.notify_one();
    }

    async fn get(&self, url: &str) -> Result<String, String> {
        let client = self.client.as_ref().ok_or("no HTTP client")?;
        let response = client.get(url).send().await.map_err(|e| e.to_string())?;
        let response = response.error_for_status().map_err(|e| e.to_string())?;
        response.text().await.map_err(|e| e.to_string())
    }

    /// Looks up places matching `query`.
    ///
    /// # Errors
    ///
    /// A message when the request fails or the answer cannot be read.
    pub async fn search(&self, query: &str) -> Result<Vec<Place>, String> {
        let body = self.get(&search_url(query)).await?;
        parse_places(&body).map_err(|e| e.to_string())
    }

    async fn forecast(&self, place: &Place) -> Result<Forecast, String> {
        let body = self.get(&forecast_url(place)).await?;
        parse_forecast(&body, now_ms()).map_err(|e| e.to_string())
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

/// Runs the refresh loop on Tauri's async runtime for the life of the app.
pub fn spawn_refresh(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let mut failures = 0;
        let mut generation = None;
        loop {
            match refresh_once(&app).await {
                Some(Fetch { generation: g, ok }) => {
                    // A new place starts its own count of failures.
                    if generation != Some(g) {
                        failures = 0;
                    }
                    generation = Some(g);
                    failures = if ok { 0 } else { failures + 1 };
                }
                None => failures = 0,
            }
            let http = app.state::<WeatherHttp>();
            tokio::select! {
                () = http.wake.notified() => {}
                () = tokio::time::sleep(next_refresh_delay(failures)) => {}
            }
        }
    });
}

/// The outcome of a fetch the core accepted.
struct Fetch {
    generation: u64,
    ok: bool,
}

/// Fetches the forecast for the current place, if any, and publishes it.
/// Returns `None` when there is no place or the place changed meanwhile.
async fn refresh_once(app: &AppHandle) -> Option<Fetch> {
    let request = app.state::<Shared>().lock().weather_request()?;
    let result = app.state::<WeatherHttp>().forecast(&request.place).await;
    if let Err(e) = &result {
        log::line(&format!("weather: {e}"));
    }
    let ok = result.is_ok();
    let applied = app
        .state::<Shared>()
        .lock()
        .weather_fetched(request.generation, result.ok());
    if !applied {
        return None;
    }
    sync_and_publish_later(app);
    Some(Fetch {
        generation: request.generation,
        ok,
    })
}
