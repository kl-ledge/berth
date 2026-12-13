//! The League widget's network: the League client's local HTTPS API and the
//! running game's Live Client Data API on port 2999.
//!
//! Blocking calls for the source's own threads, each run on Tauri's async
//! runtime. Requests go to `https://127.0.0.1:{port}{path}` only, with `GET`
//! only, and the answer is size-capped.

use std::time::Duration;

use berth_core::lol::{Lockfile, LIVE_PORT};

const TIMEOUT: Duration = Duration::from_secs(5);
/// Shorter deadline for the live game endpoint so a closed port never stalls the 1 s loop.
const LIVE_TIMEOUT: Duration = Duration::from_secs(2);
/// The biggest answer a profile or live route may give.
pub const MAX_BODY: usize = 4 * 1024 * 1024;
/// The biggest icon the client may serve.
pub const MAX_IMAGE: usize = 1024 * 1024;
/// The biggest champion splash art the client may serve.
pub const MAX_SPLASH: usize = 2 * 1024 * 1024;

/// The League widget's HTTP client.
pub struct LolHttp {
    client: Option<reqwest::Client>,
}

impl LolHttp {
    /// Builds the client: 5 s deadline, no redirect, no proxy. A client that
    /// cannot be built is logged, and every request then fails.
    pub fn new() -> LolHttp {
        let client = reqwest::Client::builder()
            .timeout(TIMEOUT)
            .redirect(reqwest::redirect::Policy::none())
            // The password must never reach a proxy, and 127.0.0.1 is never remote.
            .no_proxy()
            // Accepting an invalid certificate is acceptable on this dedicated
            // client only: it talks to the loopback address alone, and the
            // League client signs its own certificate, which no store knows.
            .danger_accept_invalid_certs(true)
            .user_agent(concat!("Berth/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|e| crate::log::line(&format!("lol: no HTTP client: {}", e.without_url())))
            .ok();
        LolHttp { client }
    }

    /// GETs `path` from the client of `lock`, answer capped at [`MAX_BODY`].
    ///
    /// # Errors
    ///
    /// A refused path, the HTTP status, or the request error without its URL.
    pub fn get(&self, lock: &Lockfile, path: &str) -> Result<Vec<u8>, String> {
        self.get_limited(lock, path, MAX_BODY)
    }

    /// Like [`LolHttp::get`], with the answer capped at `max` bytes.
    ///
    /// # Errors
    ///
    /// As [`LolHttp::get`], and an answer over `max`.
    pub fn get_limited(&self, lock: &Lockfile, path: &str, max: usize) -> Result<Vec<u8>, String> {
        if !valid_path(path) {
            return Err("refused path".into());
        }
        let Some(client) = &self.client else {
            return Err("no HTTP client".into());
        };
        // The host is a literal: nothing from the caller can redirect the request.
        let url = format!("https://127.0.0.1:{}{path}", lock.port);
        let request = client.get(url).basic_auth("riot", Some(&lock.password));
        send_limited(request, max)
    }

    /// GETs `path` from the running game's Live Client Data API on `127.0.0.1:2999`
    /// (unauthenticated, 2 s deadline), answer capped at [`MAX_BODY`].
    ///
    /// # Errors
    ///
    /// A refused path, the HTTP status, or the request error without its URL.
    pub fn get_live(&self, path: &str) -> Result<Vec<u8>, String> {
        if !valid_path(path) {
            return Err("refused path".into());
        }
        let Some(client) = &self.client else {
            return Err("no HTTP client".into());
        };
        let url = format!("https://127.0.0.1:{LIVE_PORT}{path}");
        let request = client.get(url).timeout(LIVE_TIMEOUT);
        send_limited(request, MAX_BODY)
    }
}

fn send_limited(request: reqwest::RequestBuilder, max: usize) -> Result<Vec<u8>, String> {
    tauri::async_runtime::block_on(async move {
        let mut response = request
            .send()
            .await
            .map_err(|e| e.without_url().to_string())?;
        let status = response.status();
        if !status.is_success() {
            return Err(format!("HTTP {status}"));
        }
        if response
            .content_length()
            .is_some_and(|n| n > u64::try_from(max).unwrap_or(u64::MAX))
        {
            return Err("answer too large".into());
        }
        let mut body = Vec::new();
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|e| e.without_url().to_string())?
        {
            if body.len() + chunk.len() > max {
                return Err("answer too large".into());
            }
            body.extend_from_slice(&chunk);
        }
        Ok(body)
    })
}

/// Whether `error`, as [`LolHttp::get`] words it, is an HTTP status: the client
/// answered, as opposed to a connection that failed or timed out.
pub fn is_http_status(error: &str) -> bool {
    error.starts_with("HTTP ")
}

/// A path of the client's own API: starts with a single `/`, and carries
/// nothing that could turn it into another URL.
fn valid_path(path: &str) -> bool {
    path.starts_with('/')
        && !path.starts_with("//")
        && !path.contains("://")
        && !path.contains('@')
        && !path.contains('\\')
        && !path.chars().any(char::is_whitespace)
}

#[cfg(test)]
mod tests {
    use berth_core::lol::parse_lockfile;

    use super::*;

    #[test]
    fn lol_http_refuses_a_path_without_a_slash() {
        let lock = parse_lockfile("LeagueClient:1:9:secret:https").unwrap();
        let http = LolHttp::new();
        assert!(http.get(&lock, "evil.example/x").is_err());
        assert!(http.get(&lock, "").is_err());
        assert!(http.get_live("evil.example/x").is_err());
    }

    #[test]
    fn is_http_status_tells_an_answer_from_no_answer() {
        assert!(is_http_status("HTTP 404 Not Found"));
        assert!(!is_http_status("error sending request"));
        assert!(!is_http_status("connection refused"));
    }

    #[test]
    fn valid_path_refuses_anything_that_could_change_the_host() {
        assert!(valid_path("/lol-summoner/v1/current-summoner"));
        assert!(valid_path("/a?begIndex=0&endIndex=20"));
        for bad in [
            "x",
            "//evil.example/x",
            "/x://y",
            "/@evil.example",
            "/a b",
            "/a\tb",
            "/a\\b",
            "/a\nb",
        ] {
            assert!(!valid_path(bad), "{bad:?}");
        }
    }
}
