//! The aircraft widget's network: adsb.lol positions around the house and
//! adsbdb.com routes by callsign, over HTTPS.
//!
//! Blocking calls for the source's own thread, each run on Tauri's async
//! runtime. The URLs come from `berth_core::aircraft`, which rounds the
//! house's position and refuses to build a route request for anything but an
//! airline callsign.

use std::time::Duration;

use reqwest::StatusCode;

const TIMEOUT: Duration = Duration::from_secs(10);

/// Why a request failed, with the server's `Retry-After` when it gave one.
#[derive(Debug)]
pub struct Failure {
    /// What went wrong, for the log.
    pub message: String,
    /// How long the server asked to wait (HTTP 429).
    pub retry_after: Option<Duration>,
}

/// The aircraft widget's HTTP client.
pub struct AircraftHttp {
    client: Option<reqwest::Client>,
}

impl AircraftHttp {
    /// Builds the client, with a 10 s deadline per request. A client that
    /// cannot be built is logged, and every request then fails.
    pub fn new() -> AircraftHttp {
        let client = reqwest::Client::builder()
            .timeout(TIMEOUT)
            .user_agent(concat!("Berth/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|e| crate::log::line(&format!("aircraft: no HTTP client: {e}")))
            .ok();
        AircraftHttp { client }
    }

    /// GETs `url`, with `key` as `x-api-key` when given. A 404 still returns
    /// its body: adsbdb answers an unknown callsign that way.
    ///
    /// # Errors
    ///
    /// A [`Failure`] when the request fails or the status is another error.
    pub fn get(&self, url: &str, key: Option<&str>) -> Result<String, Failure> {
        let Some(client) = &self.client else {
            return Err(failure("no HTTP client"));
        };
        let mut request = client.get(url);
        if let Some(key) = key {
            request = request.header("x-api-key", key);
        }
        tauri::async_runtime::block_on(async move {
            let response = request.send().await.map_err(|e| failure(&e.to_string()))?;
            let status = response.status();
            if status.is_success() || status == StatusCode::NOT_FOUND {
                return response.text().await.map_err(|e| failure(&e.to_string()));
            }
            Err(Failure {
                message: format!("HTTP {status}"),
                retry_after: retry_after(response.headers()),
            })
        })
    }
}

fn failure(message: &str) -> Failure {
    Failure {
        message: message.to_owned(),
        retry_after: None,
    }
}

/// `Retry-After` in seconds; the HTTP-date form is not used by adsb.lol.
fn retry_after(headers: &reqwest::header::HeaderMap) -> Option<Duration> {
    let value = headers.get(reqwest::header::RETRY_AFTER)?.to_str().ok()?;
    value.trim().parse().ok().map(Duration::from_secs)
}

#[cfg(test)]
mod tests {
    use reqwest::header::{HeaderMap, HeaderValue, RETRY_AFTER};

    use super::*;

    #[test]
    fn retry_after_reads_seconds_only() {
        let mut headers = HeaderMap::new();
        assert_eq!(retry_after(&headers), None);
        headers.insert(RETRY_AFTER, HeaderValue::from_static(" 120 "));
        assert_eq!(retry_after(&headers), Some(Duration::from_secs(120)));
        headers.insert(
            RETRY_AFTER,
            HeaderValue::from_static("Wed, 21 Oct 2026 07:28:00 GMT"),
        );
        assert_eq!(retry_after(&headers), None);
    }
}
