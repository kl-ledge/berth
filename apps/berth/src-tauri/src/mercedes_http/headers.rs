//! The headers of each kind of Mercedes me request, copied from the script
//! that signed in on the owner's account (spec, « En-têtes »).
//!
//! Header names are lowercase, as HTTP/2 sends them anyway; the values are
//! the script's.

use reqwest::header::{HeaderMap, HeaderName, HeaderValue, AUTHORIZATION};
use uuid::Uuid;

use super::LOGIN;

const APP_NAME: &str = "mycar-store-ece";
const SDK_VERSION: &str = "4.20.1";
const OS_NAME: &str = "ios";
const OS_VERSION: &str = "26.3";
const APP_UA: &str = "Mercedes-Benz/3044 CFNetwork/3860.400.22 Darwin/25.3.0";
pub(super) const SAFARI_UA: &str = "Mozilla/5.0 (iPhone; CPU iPhone OS 15_8_3 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/15.6.6 Mobile/15E148 Safari/604.1";
/// The `accept` of the login page's JSON calls.
pub(super) const JSON_ACCEPT: &str = "application/json, text/plain, */*";
/// The `accept` of the login page's HTML calls.
pub(super) const HTML_ACCEPT: &str = "text/html,*/*;q=0.8";

/// The headers of the app's calls without a token: `/v1/config` and the token
/// requests (mbapi2020's `_get_header` and `apply_oauth_headers`).
pub(super) fn app_headers(version: &str, session: &str) -> HeaderMap {
    let mut headers = HeaderMap::new();
    put(&mut headers, "ris-os-name", OS_NAME);
    put(&mut headers, "ris-os-version", OS_VERSION);
    put(&mut headers, "ris-sdk-version", SDK_VERSION);
    put(&mut headers, "ris-application-version", version);
    put(&mut headers, "x-applicationname", APP_NAME);
    put(&mut headers, "x-locale", "en-GB");
    put(&mut headers, "x-trackingid", &Uuid::new_v4().to_string());
    put(&mut headers, "x-sessionid", session);
    put(&mut headers, "user-agent", APP_UA);
    put(&mut headers, "content-type", "application/json");
    put(&mut headers, "accept-language", "en-GB");
    headers
}

/// The headers of the app's API calls with the access token `token`.
pub(super) fn api_headers(token: &str, version: &str, session: &str) -> HeaderMap {
    let mut headers = HeaderMap::new();
    if let Ok(mut bearer) = HeaderValue::from_str(&format!("Bearer {token}")) {
        bearer.set_sensitive(true);
        headers.insert(AUTHORIZATION, bearer);
    }
    put(&mut headers, "x-sessionid", session);
    let tracking = Uuid::new_v4().to_string().to_uppercase();
    put(&mut headers, "x-trackingid", &tracking);
    put(&mut headers, "ris-os-name", OS_NAME);
    put(&mut headers, "ris-os-version", OS_VERSION);
    put(&mut headers, "x-locale", "fr-BE");
    put(
        &mut headers,
        "content-type",
        "application/json; charset=UTF-8",
    );
    put(&mut headers, "x-applicationname", APP_NAME);
    put(&mut headers, "ris-application-version", version);
    put(&mut headers, "ris-sdk-version", SDK_VERSION);
    put(&mut headers, "user-agent", APP_UA);
    headers
}

/// The headers of the app's websocket handshake: the access token `token` raw,
/// without « Bearer », and `session` twice (mbapi2020's
/// `_websocket_connection_headers` and `apply_websocket_headers`).
pub(crate) fn websocket_headers(token: &str, version: &str, session: &str) -> HeaderMap {
    let mut headers = HeaderMap::new();
    if let Ok(mut raw) = HeaderValue::from_str(token) {
        raw.set_sensitive(true);
        headers.insert(AUTHORIZATION, raw);
    }
    put(&mut headers, "app-session-id", session);
    put(&mut headers, "output-format", "PROTO");
    put(&mut headers, "x-sessionid", session);
    let tracking = Uuid::new_v4().to_string().to_uppercase();
    put(&mut headers, "x-trackingid", &tracking);
    put(&mut headers, "ris-os-name", OS_NAME);
    put(&mut headers, "ris-os-version", OS_VERSION);
    put(&mut headers, "ris-sdk-version", SDK_VERSION);
    put(&mut headers, "x-locale", "de-DE");
    put(&mut headers, "x-applicationname", APP_NAME);
    put(&mut headers, "ris-application-version", version);
    put(&mut headers, "user-agent", APP_UA);
    headers
}

/// The headers of the login page's own calls, as mobile Safari sends them.
pub(super) fn safari_headers(accept: &str, referer: bool) -> HeaderMap {
    let mut headers = HeaderMap::new();
    put(&mut headers, "accept", accept);
    put(&mut headers, "content-type", "application/json");
    put(&mut headers, "origin", LOGIN);
    put(&mut headers, "accept-language", "fr-BE,fr;q=0.9");
    put(&mut headers, "user-agent", SAFARI_UA);
    if referer {
        put(&mut headers, "referer", &format!("{LOGIN}/ciam/auth/login"));
    }
    headers
}

/// Sets header `name` (lowercase) to `value`. A value that cannot be a header
/// is left out.
pub(super) fn put(headers: &mut HeaderMap, name: &'static str, value: &str) {
    if let Ok(value) = HeaderValue::from_str(value) {
        headers.insert(HeaderName::from_static(name), value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_headers_carry_the_bearer_token_and_the_app_identity() {
        let headers = api_headers("t", "1.73.0", "session");
        let auth: Vec<_> = headers.get_all("authorization").iter().collect();
        assert_eq!(auth, ["Bearer t"]);
        assert_eq!(headers["ris-os-name"], "ios");
        assert_eq!(headers["ris-sdk-version"], "4.20.1");
        assert_eq!(headers["x-applicationname"], "mycar-store-ece");
    }

    #[test]
    fn websocket_headers_carry_the_raw_token_and_one_session() {
        let headers = websocket_headers("t", "1.73.0", "session");
        let auth: Vec<_> = headers.get_all("authorization").iter().collect();
        assert_eq!(auth, ["t"]);
        assert!(headers["authorization"].is_sensitive());
        assert_eq!(headers["app-session-id"], "session");
        assert_eq!(headers["x-sessionid"], "session");
        assert_eq!(headers["output-format"], "PROTO");
        assert_eq!(headers["x-locale"], "de-DE");
        assert_eq!(headers["ris-application-version"], "1.73.0");
        assert_eq!(
            headers["user-agent"],
            "Mercedes-Benz/3044 CFNetwork/3860.400.22 Darwin/25.3.0"
        );
        let tracking = headers["x-trackingid"].to_str().unwrap();
        assert_eq!(tracking, tracking.to_uppercase());
    }

    #[test]
    fn app_headers_carry_no_token() {
        let headers = app_headers("1.73.0", "session");
        assert!(headers.get("authorization").is_none());
        assert_eq!(headers["ris-application-version"], "1.73.0");
        assert_eq!(headers["x-sessionid"], "session");
    }

    #[test]
    fn safari_headers_name_the_login_page() {
        let headers = safari_headers(JSON_ACCEPT, true);
        assert_eq!(headers["origin"], "https://id.mercedes-benz.com");
        assert_eq!(
            headers["referer"],
            "https://id.mercedes-benz.com/ciam/auth/login"
        );
        assert!(safari_headers("*/*", false).get("referer").is_none());
    }
}
