//! The Mercedes widget's network: the Mercedes me sign-in, the token refresh,
//! the account's cars and their commands, and the app version Mercedes
//! expects in the headers.
//!
//! Blocking calls for the Mercedes source's thread and the settings commands,
//! each run on Tauri's async runtime: never call one from async code. Each
//! request copies the one the throwaway script made when it signed in on the
//! owner's account on 2026-12-18 (after ReneNulschDE/mbapi2020, MIT): same
//! URL, body and headers. The refresh, which the script never made, copies
//! mbapi2020's `async_refresh_access_token`. The answers are read by
//! `berth_core::mercedes`; nothing is parsed twice here.
//!
//! The password only goes into the two request bodies that need it. Nothing
//! here logs a password, a token, an e-mail address or a body: each step logs
//! `mercedes: <step> -> HTTP <status>`, with vehicle ids masked, and the
//! errors carry no detail of the request.

mod headers;
mod sign_in;

use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use berth_core::mercedes::{cars, mask_id, tokens, MercedesCar, Pkce, SignInError, Tokens};
use reqwest::header::{HeaderValue, CONTENT_TYPE, LOCATION};
use reqwest::{Client, RequestBuilder, Url};
use serde::Deserialize;
use uuid::Uuid;

pub(crate) use self::headers::websocket_headers;
use self::headers::{api_headers, app_headers, put};
use self::sign_in::Flow;
use crate::log;

const LOGIN: &str = "https://id.mercedes-benz.com";
const BFF: &str = "https://bff.emea-prod.mobilesdk.mercedes-benz.com";
const STORE_LOOKUP: &str = "https://itunes.apple.com/lookup";
/// The app version sent while `/v1/config` asks for nothing newer.
const DEFAULT_APP_VERSION: &str = "1.73.0";
const FORM: &str = "application/x-www-form-urlencoded";
/// The script's deadline, per request.
const TIMEOUT: Duration = Duration::from_secs(30);
/// The biggest answer read. The login pages and `/v2/vehicles` are tens of KiB;
/// the timeout bounds the time an answer takes, not its size.
const MAX_BODY: usize = 2 * 1024 * 1024;

/// Berth's session id, one per process, sent as `X-SessionId` by the HTTP
/// calls and the websocket, as the script sent one for its whole run.
pub(crate) fn session_id() -> &'static str {
    static SESSION: OnceLock<String> = OnceLock::new();
    SESSION.get_or_init(|| Uuid::new_v4().to_string())
}

/// Why a token refresh or a read with the access token failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefreshError {
    /// Mercedes refused the token: the user must sign in again.
    Refused,
    /// Too many requests (429): wait longer before the next try.
    Throttled,
    /// The network, a timeout, another status or an unreadable answer.
    Unavailable,
}

/// The Mercedes me HTTP client.
pub struct MercedesHttp {
    /// The client of the app's API and of the refresh. `None` when it could
    /// not be built: every call then fails.
    client: Option<Client>,
    /// Berth's session, sent as `X-SessionId`.
    session: String,
    /// The app version, once Mercedes answered which one to send.
    version: Mutex<Version>,
}

impl MercedesHttp {
    /// Builds the client, with a 30 s deadline per request and the process's
    /// session id. A client that cannot be built is logged. One client serves
    /// the sign-in command and the source (Tauri state), so that they share
    /// the app version read.
    pub fn new() -> MercedesHttp {
        let client = Client::builder()
            .timeout(TIMEOUT)
            .build()
            .map_err(|e| log::line(&format!("mercedes: no HTTP client: {}", e.without_url())))
            .ok();
        MercedesHttp {
            client,
            session: session_id().to_owned(),
            version: Mutex::new(Version::Unknown { asked: None }),
        }
    }

    /// The app version to send: 1.73.0, or the App Store's when `/v1/config`
    /// says `forceUpdate.status` is `FORCE` or `INFORM_ALWAYS`, as mbapi2020's
    /// `app_version.py` does. Kept for the process once settled; while
    /// `/v1/config` (or the store, when asked for) does not answer, 1.73.0 is
    /// sent and the next call asks again.
    pub fn app_version(&self) -> String {
        let now = Instant::now();
        {
            let mut kept = self.version.lock().unwrap_or_else(PoisonError::into_inner);
            match &*kept {
                Version::Settled(version) => return version.clone(),
                Version::Unknown { asked } if !ask_again(*asked, now) => {
                    return DEFAULT_APP_VERSION.to_owned();
                }
                Version::Unknown { .. } => *kept = Version::Unknown { asked: Some(now) },
            }
        }
        let Some(version) = self.read_version() else {
            return DEFAULT_APP_VERSION.to_owned();
        };
        *self.version.lock().unwrap_or_else(PoisonError::into_inner) =
            Version::Settled(version.clone());
        version
    }

    /// The version settled by `/v1/config` and the store, `None` when one of
    /// them did not answer.
    fn read_version(&self) -> Option<String> {
        let client = self.client.as_ref()?;
        let config = client
            .get(format!("{BFF}/v1/config"))
            .headers(app_headers(DEFAULT_APP_VERSION, &self.session));
        tauri::async_runtime::block_on(async {
            let answer = send("config", config).await;
            let id = match config_read(answer.as_ref().map(|a| (a.status, a.body.as_str()))) {
                ConfigRead::Unknown => return None,
                ConfigRead::Default => return Some(DEFAULT_APP_VERSION.to_owned()),
                ConfigRead::Lookup(id) => id,
            };
            let url =
                Url::parse_with_params(STORE_LOOKUP, [("id", id.as_str()), ("country", "de")])
                    .ok()?;
            let lookup = send("store version", client.get(url)).await?;
            let version = store_version(&lookup.body)?;
            log::line(&format!("mercedes: app version {version}"));
            Some(version)
        })
    }

    /// Signs in to Mercedes me like the phone app, as the device `device`
    /// (the `CIAM.DEVICE` cookie, kept in the settings), then reads the
    /// account's cars. The password goes into the request bodies only.
    ///
    /// # Errors
    ///
    /// The [`SignInError`] to show: the password refused, two-factor
    /// authentication, legal texts to accept, an account without a car, or
    /// Mercedes not answering as expected (429, network, unknown answer).
    pub fn sign_in(
        &self,
        device: &str,
        email: &str,
        password: &str,
    ) -> Result<(Tokens, Vec<MercedesCar>), SignInError> {
        // Before the runtime is entered: the version may make its own requests.
        let version = self.app_version();
        let flow = Flow::new(device, &version, &self.session).ok_or(SignInError::Unavailable)?;
        let pkce = Pkce::from_random(random().ok_or(SignInError::Unavailable)?);
        // The script's `secrets.token_urlsafe(24)`.
        let rid = URL_SAFE_NO_PAD.encode(random::<24>().ok_or(SignInError::Unavailable)?);
        tauri::async_runtime::block_on(async {
            let code = flow.code(email, password, &pkce, &rid).await?;
            let tokens = flow.tokens(&code, &pkce).await?;
            let cars = self
                .read_vehicles(&tokens.access, &version)
                .await
                .map_err(|_| SignInError::Unavailable)?;
            if cars.is_empty() {
                return Err(SignInError::NoCar);
            }
            Ok((tokens, cars))
        })
    }

    /// Renews the access token with `refresh_token`, as the device `device`
    /// (`X-Device-Id`, the sign-in's `CIAM.DEVICE`, as mbapi2020 sends its
    /// one `device_guid`). The answer may carry a new refresh token, to keep
    /// in place of the old one.
    ///
    /// # Errors
    ///
    /// [`RefreshError::Refused`] on 401, 403, or 400 with the OAuth error
    /// `invalid_grant`; [`RefreshError::Throttled`] on 429;
    /// [`RefreshError::Unavailable`] otherwise, another 400 included (the
    /// stored login is kept). A 4xx answer's OAuth `error` is logged,
    /// sanitized; its `error_description` never is.
    pub fn refresh(&self, device: &str, refresh_token: &str) -> Result<Tokens, RefreshError> {
        let Some(client) = &self.client else {
            return Err(RefreshError::Unavailable);
        };
        let version = self.app_version();
        // mbapi2020 reads /v1/config before each refresh, with the same headers.
        let config = client
            .get(format!("{BFF}/v1/config"))
            .headers(app_headers(&version, &self.session));
        let mut headers = app_headers(&version, &self.session);
        headers.insert(CONTENT_TYPE, HeaderValue::from_static(FORM));
        put(&mut headers, "x-device-id", device);
        put(&mut headers, "x-request-id", &Uuid::new_v4().to_string());
        let body = form(&[
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh_token),
        ]);
        let request = client
            .post(format!("{LOGIN}/as/token.oauth2"))
            .headers(headers)
            .body(body);
        tauri::async_runtime::block_on(async {
            let before = send("config before refresh", config)
                .await
                .ok_or(RefreshError::Unavailable)?;
            match before.status {
                429 => return Err(RefreshError::Throttled),
                500.. => return Err(RefreshError::Unavailable),
                _ => {}
            }
            let answer = send("refresh", request)
                .await
                .ok_or(RefreshError::Unavailable)?;
            if !(200..300).contains(&answer.status) {
                if (400..500).contains(&answer.status) {
                    let code = oauth_code(&answer.body);
                    let code = code.as_deref().unwrap_or("unreadable");
                    log::line(&format!("mercedes: refresh -> error {code}"));
                }
                return Err(refresh_error(answer.status, &answer.body));
            }
            tokens(&answer.body).ok_or(RefreshError::Unavailable)
        })
    }

    /// The cars of the account, from `/v2/vehicles`.
    ///
    /// # Errors
    ///
    /// [`RefreshError::Refused`] on 401 or 403, [`RefreshError::Throttled`]
    /// on 429, [`RefreshError::Unavailable`] otherwise.
    #[expect(dead_code, reason = "nothing refreshes the car list yet")]
    pub fn vehicles(&self, access: &str) -> Result<Vec<MercedesCar>, RefreshError> {
        let version = self.app_version();
        tauri::async_runtime::block_on(self.read_vehicles(access, &version))
    }

    async fn read_vehicles(
        &self,
        access: &str,
        version: &str,
    ) -> Result<Vec<MercedesCar>, RefreshError> {
        let Some(client) = &self.client else {
            return Err(RefreshError::Unavailable);
        };
        let request = client
            .get(format!("{BFF}/v2/vehicles"))
            .headers(api_headers(access, version, &self.session));
        let answer = send("vehicles", request)
            .await
            .ok_or(RefreshError::Unavailable)?;
        if !(200..300).contains(&answer.status) {
            return Err(api_error(answer.status));
        }
        // An answer that is not JSON at all is a failure, not an account
        // without a car.
        if serde_json::from_str::<serde_json::Value>(&answer.body).is_err() {
            return Err(RefreshError::Unavailable);
        }
        Ok(cars(&answer.body))
    }

    /// Whether the car `fin` offers pre-heating, from
    /// `/v1/vehicle/<FIN>/capabilities/commands`; `None` when that did not
    /// answer 2xx, to ask again at the next reading.
    pub fn preheat_available(&self, access: &str, fin: &str) -> Option<bool> {
        let client = self.client.as_ref()?;
        // The FIN goes into the path: letters and digits only.
        if fin.is_empty() || !fin.chars().all(|c| c.is_ascii_alphanumeric()) {
            return Some(false);
        }
        let version = self.app_version();
        let request = client
            .get(format!("{BFF}/v1/vehicle/{fin}/capabilities/commands"))
            .headers(api_headers(access, &version, &self.session));
        let step = format!("capabilities {}", mask_id(fin));
        let answer = tauri::async_runtime::block_on(send(&step, request));
        capability(answer.as_ref().map(|a| (a.status, a.body.as_str())))
    }
}

/// What a request answered, read whole.
struct Answer {
    status: u16,
    /// The final URL, after the redirects the client followed.
    url: String,
    location: Option<String>,
    body: String,
}

/// Sends `request` and logs `mercedes: <step> -> HTTP <status>`, or the error
/// without its URL. `None` when no whole answer came, or when it is over
/// [`MAX_BODY`].
async fn send(step: &str, request: RequestBuilder) -> Option<Answer> {
    let mut response = match request.send().await {
        Ok(response) => response,
        Err(e) => {
            let kind = network_kind(e.is_timeout(), e.is_connect());
            log::line(&format!("mercedes: {step} -> {kind}: {}", e.without_url()));
            return None;
        }
    };
    let status = response.status().as_u16();
    log::line(&format!("mercedes: {step} -> HTTP {status}"));
    let url = response.url().to_string();
    let location = response
        .headers()
        .get(LOCATION)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let too_large = || log::line(&format!("mercedes: {step} -> answer too large"));
    if declared_too_large(response.content_length(), MAX_BODY) {
        too_large();
        return None;
    }
    let mut body = Vec::new();
    loop {
        match response.chunk().await {
            Ok(Some(chunk)) => {
                if !append_capped(&mut body, &chunk, MAX_BODY) {
                    too_large();
                    return None;
                }
            }
            Ok(None) => break,
            Err(e) => {
                log::line(&format!("mercedes: {step} answer -> {}", e.without_url()));
                return None;
            }
        }
    }
    Some(Answer {
        status,
        url,
        location,
        body: String::from_utf8_lossy(&body).into_owned(),
    })
}

/// Whether a declared `Content-Length` is over `max`.
fn declared_too_large(length: Option<u64>, max: usize) -> bool {
    length.is_some_and(|n| n > u64::try_from(max).unwrap_or(u64::MAX))
}

/// Appends `chunk` to `body` if the whole stays within `max`; false, and
/// `body` unchanged, otherwise.
fn append_capped(body: &mut Vec<u8>, chunk: &[u8], max: usize) -> bool {
    if body.len() + chunk.len() > max {
        return false;
    }
    body.extend_from_slice(chunk);
    true
}

/// The word the log gives a request that got no answer.
fn network_kind(timeout: bool, connect: bool) -> &'static str {
    if timeout {
        "timeout"
    } else if connect {
        "connect"
    } else {
        "network"
    }
}

/// The longest OAuth error code logged.
const MAX_CODE: usize = 40;

#[derive(Deserialize)]
struct OAuthError {
    error: Option<String>,
}

/// The OAuth `error` of a refused request (RFC 6749, 5.2), when it is a
/// code of at most [`MAX_CODE`] lowercase letters and underscores: safe to
/// log. `error_description` is never read: it may quote what was sent.
fn oauth_code(body: &str) -> Option<String> {
    let code = serde_json::from_str::<OAuthError>(body).ok()?.error?;
    let safe = !code.is_empty()
        && code.len() <= MAX_CODE
        && code.chars().all(|c| c.is_ascii_lowercase() || c == '_');
    safe.then_some(code)
}

/// The error of a refresh answered with `status` and `body`. Only
/// `invalid_grant` says the refresh token itself is refused; another 400
/// (`invalid_request`, `invalid_client`, an unreadable body) is not a reason
/// to delete the only credential.
fn refresh_error(status: u16, body: &str) -> RefreshError {
    match status {
        401 | 403 => RefreshError::Refused,
        400 if oauth_code(body).as_deref() == Some("invalid_grant") => RefreshError::Refused,
        429 => RefreshError::Throttled,
        _ => RefreshError::Unavailable,
    }
}

/// The error of a call with the access token answered with `status`. A 400
/// there says nothing about the token.
fn api_error(status: u16) -> RefreshError {
    match status {
        401 | 403 => RefreshError::Refused,
        429 => RefreshError::Throttled,
        _ => RefreshError::Unavailable,
    }
}

/// The app version as far as Mercedes said.
enum Version {
    /// Not settled yet; asked last at `asked`.
    Unknown { asked: Option<Instant> },
    /// Settled for the process.
    Settled(String),
}

/// How long an unanswered `/v1/config` is not asked again: one reading
/// (refresh, then websocket) asks once, not at each of its calls.
const ASK_AGAIN: Duration = Duration::from_secs(60);

/// Whether to ask `/v1/config` again at `now`, after a try at `asked`.
fn ask_again(asked: Option<Instant>, now: Instant) -> bool {
    asked.is_none_or(|asked| now.saturating_duration_since(asked) >= ASK_AGAIN)
}

/// What a `/v1/config` answer, as `(status, body)`, says of the version.
#[derive(Debug, PartialEq, Eq)]
enum ConfigRead {
    /// No answer, or an error status: ask again later.
    Unknown,
    /// Nothing newer asked for: the default version, for good.
    Default,
    /// A newer app asked for: look its version up under this App Store id.
    Lookup(String),
}

fn config_read(answer: Option<(u16, &str)>) -> ConfigRead {
    match answer {
        Some((status, body)) if status < 400 => {
            store_id(body).map_or(ConfigRead::Default, ConfigRead::Lookup)
        }
        _ => ConfigRead::Unknown,
    }
}

/// The preheat capability in a capabilities answer `(status, body)`: known
/// on a 2xx only.
fn capability(answer: Option<(u16, &str)>) -> Option<bool> {
    let (status, body) = answer?;
    (200..300)
        .contains(&status)
        .then(|| berth_core::mercedes::preheat_available(body))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Config {
    force_update: Option<ForceUpdate>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ForceUpdate {
    status: Option<String>,
    store_url: Option<String>,
}

/// The App Store id to look the app version up with, when a `/v1/config`
/// answer asks for a newer app: the digits after the first `/id` of
/// `storeUrl` that has some, as mbapi2020's `/id(\d+)` finds them.
fn store_id(config: &str) -> Option<String> {
    let update = serde_json::from_str::<Config>(config).ok()?.force_update?;
    if !matches!(update.status.as_deref(), Some("FORCE" | "INFORM_ALWAYS")) {
        return None;
    }
    let url = update.store_url?;
    url.match_indices("/id").find_map(|(at, _)| {
        let digits: String = url[at + 3..]
            .chars()
            .take_while(char::is_ascii_digit)
            .collect();
        (!digits.is_empty()).then_some(digits)
    })
}

#[derive(Deserialize)]
struct Lookup {
    #[serde(default)]
    results: Vec<LookupResult>,
}

#[derive(Deserialize)]
struct LookupResult {
    version: Option<String>,
}

/// The version of the first result of an App Store lookup, if it is digits
/// and dots: it goes into a header.
fn store_version(lookup: &str) -> Option<String> {
    let version = serde_json::from_str::<Lookup>(lookup)
        .ok()?
        .results
        .into_iter()
        .next()?
        .version?;
    let valid = !version.is_empty() && version.chars().all(|c| c.is_ascii_digit() || c == '.');
    valid.then_some(version)
}

/// An `application/x-www-form-urlencoded` body.
fn form(pairs: &[(&str, &str)]) -> String {
    url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs(pairs)
        .finish()
}

/// `N` bytes from the system's random generator.
fn random<const N: usize>() -> Option<[u8; N]> {
    let mut bytes = [0u8; N];
    getrandom::fill(&mut bytes).ok()?;
    Some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_forced_update_gives_the_app_store_id() {
        let body = r#"{"forceUpdate":{"status":"FORCE","storeUrl":"https://apps.apple.com/de/app/mercedes-benz/id1530019248"}}"#;
        assert_eq!(store_id(body).as_deref(), Some("1530019248"));
        let inform = body.replace("FORCE", "INFORM_ALWAYS");
        assert_eq!(store_id(&inform).as_deref(), Some("1530019248"));
    }

    #[test]
    fn no_forced_update_keeps_the_default_version() {
        assert_eq!(
            store_id(r#"{"forceUpdate":{"status":"OK","storeUrl":"x/id1"}}"#),
            None
        );
        assert_eq!(
            store_id(r#"{"forceUpdate":{"status":"FORCE","storeUrl":"no id"}}"#),
            None
        );
        assert_eq!(store_id(r#"{}"#), None);
        assert_eq!(store_id("not json"), None);
    }

    #[test]
    fn only_an_answered_config_settles_the_version() {
        assert_eq!(config_read(None), ConfigRead::Unknown);
        for status in [429, 500, 503] {
            assert_eq!(config_read(Some((status, "{}"))), ConfigRead::Unknown);
        }
        let ok = r#"{"forceUpdate":{"status":"OK"}}"#;
        assert_eq!(config_read(Some((200, ok))), ConfigRead::Default);
        assert_eq!(config_read(Some((200, "{}"))), ConfigRead::Default);
        let force = r#"{"forceUpdate":{"status":"FORCE","storeUrl":"x/id15"}}"#;
        assert_eq!(
            config_read(Some((200, force))),
            ConfigRead::Lookup("15".to_owned())
        );
    }

    #[test]
    fn an_unanswered_config_is_asked_again_a_minute_later() {
        let now = Instant::now();
        assert!(ask_again(None, now));
        assert!(!ask_again(Some(now), now + Duration::from_secs(59)));
        assert!(ask_again(Some(now), now + ASK_AGAIN));
    }

    #[test]
    fn only_a_2xx_settles_the_preheat_capability() {
        assert_eq!(capability(None), None);
        assert_eq!(capability(Some((500, ""))), None);
        assert_eq!(capability(Some((429, ""))), None);
        assert_eq!(capability(Some((401, ""))), None);
        assert_eq!(capability(Some((200, "{}"))), Some(false));
    }

    #[test]
    fn the_store_version_is_the_first_result() {
        assert_eq!(
            store_version(r#"{"results":[{"version":"1.74.1"},{"version":"0.1"}]}"#).as_deref(),
            Some("1.74.1")
        );
        assert_eq!(store_version(r#"{"results":[]}"#), None);
        assert_eq!(store_version(r#"{"results":[{"version":""}]}"#), None);
    }

    #[test]
    fn a_refused_refresh_is_told_apart_from_a_busy_server() {
        let grant = r#"{"error":"invalid_grant","error_description":"token gone"}"#;
        assert_eq!(refresh_error(400, grant), RefreshError::Refused);
        for status in [401, 403] {
            assert_eq!(refresh_error(status, ""), RefreshError::Refused);
        }
        assert_eq!(refresh_error(429, grant), RefreshError::Throttled);
        for status in [404, 500, 502, 503] {
            assert_eq!(refresh_error(status, grant), RefreshError::Unavailable);
        }
    }

    #[test]
    fn another_400_keeps_the_login() {
        for body in [
            r#"{"error":"invalid_request"}"#,
            r#"{"error":"invalid_client"}"#,
            r#"{"error_description":"invalid_grant"}"#,
            "<html>Bad Request</html>",
            "",
        ] {
            assert_eq!(
                refresh_error(400, body),
                RefreshError::Unavailable,
                "{body}"
            );
        }
    }

    #[test]
    fn the_logged_oauth_code_is_sanitized() {
        let grant = r#"{"error":"invalid_grant","error_description":"Token abc123 revoked"}"#;
        assert_eq!(oauth_code(grant).as_deref(), Some("invalid_grant"));
        assert_eq!(oauth_code(r#"{"error":"Invalid-Grant"}"#), None);
        assert_eq!(oauth_code(r#"{"error":"a b"}"#), None);
        assert_eq!(oauth_code(r#"{"error":""}"#), None);
        assert_eq!(
            oauth_code(&format!(r#"{{"error":"{}"}}"#, "a".repeat(40))).map(|c| c.len()),
            Some(40)
        );
        assert_eq!(
            oauth_code(&format!(r#"{{"error":"{}"}}"#, "a".repeat(41))),
            None
        );
        assert_eq!(oauth_code(r#"{"error":7}"#), None);
        assert_eq!(oauth_code(r#"{"error_description":"invalid_grant"}"#), None);
        assert_eq!(oauth_code("not json"), None);
    }

    #[test]
    fn a_network_failure_is_named() {
        assert_eq!(network_kind(true, false), "timeout");
        assert_eq!(network_kind(false, true), "connect");
        assert_eq!(network_kind(true, true), "timeout");
        assert_eq!(network_kind(false, false), "network");
    }

    #[test]
    fn only_401_and_403_refuse_an_access_token() {
        assert_eq!(api_error(401), RefreshError::Refused);
        assert_eq!(api_error(403), RefreshError::Refused);
        assert_eq!(api_error(429), RefreshError::Throttled);
        assert_eq!(api_error(400), RefreshError::Unavailable);
        assert_eq!(api_error(500), RefreshError::Unavailable);
    }

    #[test]
    fn a_form_body_encodes_the_callback() {
        assert_eq!(
            form(&[("redirect_uri", "rismycar://login-callback"), ("a", "b c")]),
            "redirect_uri=rismycar%3A%2F%2Flogin-callback&a=b+c"
        );
    }

    #[test]
    fn an_answer_may_fill_the_cap_but_not_pass_it() {
        let mut body = Vec::new();
        assert!(append_capped(&mut body, b"abc", 5));
        assert!(append_capped(&mut body, b"de", 5));
        assert!(!append_capped(&mut body, b"f", 5));
        assert_eq!(body, b"abcde");
    }

    #[test]
    fn a_declared_length_over_the_cap_is_refused_before_reading() {
        assert!(!declared_too_large(None, 5));
        assert!(!declared_too_large(Some(5), 5));
        assert!(declared_too_large(Some(6), 5));
        assert!(declared_too_large(Some(u64::MAX), MAX_BODY));
    }
}
