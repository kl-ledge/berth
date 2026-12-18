//! The pure steps of the Mercedes me sign-in: PKCE, the authorize query and
//! the parsing of each answer. The HTTP calls are made elsewhere.
//!
//! Nothing here logs, and no error or `Debug` output carries a token or password.

use std::fmt;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use serde::Deserialize;
use sha2::{Digest, Sha256};

const CLIENT_ID: &str = "62778dc4-1de3-44f4-af95-115f06a3a008";
const REDIRECT_URI: &str = "rismycar://login-callback";
const SCOPE: &str = "email profile ciam-uid phone openid offline_access";

/// A PKCE (RFC 7636) verifier and its S256 challenge.
#[derive(Clone, PartialEq, Eq)]
pub struct Pkce {
    /// Sent with the token request.
    pub verifier: String,
    /// Sent with the authorize request.
    pub challenge: String,
}

impl fmt::Debug for Pkce {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Pkce")
            .field("verifier", &"<redacted>")
            .field("challenge", &self.challenge)
            .finish()
    }
}

impl Pkce {
    /// Derives the pair from 32 random bytes.
    pub fn from_random(bytes: [u8; 32]) -> Pkce {
        let verifier = URL_SAFE_NO_PAD.encode(bytes);
        let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
        Pkce {
            verifier,
            challenge,
        }
    }
}

/// The query of `GET /as/authorization.oauth2`.
pub fn authorize_query(challenge: &str, state: &str) -> Vec<(&'static str, String)> {
    vec![
        ("response_type", "code".to_owned()),
        ("client_id", CLIENT_ID.to_owned()),
        ("redirect_uri", REDIRECT_URI.to_owned()),
        ("scope", SCOPE.to_owned()),
        ("code_challenge", challenge.to_owned()),
        ("code_challenge_method", "S256".to_owned()),
        ("state", state.to_owned()),
    ]
}

/// The value of query parameter `name` in `url`, percent-decoded.
fn query_param(url: &str, name: &str) -> Option<String> {
    let query = url.split_once('?')?.1;
    let query = query.split('#').next().unwrap_or(query);
    query.split('&').find_map(|pair| {
        let (key, value) = pair.split_once('=')?;
        (key == name).then(|| percent_decode(value))
    })
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' if i + 2 < bytes.len()
                && hex(bytes[i + 1]).is_some()
                && hex(bytes[i + 2]).is_some() =>
            {
                out.push(hex(bytes[i + 1]).unwrap_or(0) << 4 | hex(bytes[i + 2]).unwrap_or(0));
                i += 3;
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex(b: u8) -> Option<u8> {
    (b as char).to_digit(16).map(|d| d as u8)
}

/// The `resume` parameter of the final URL of the authorize request. It is a
/// path, returned as found.
pub fn resume_from_url(url: &str) -> Option<String> {
    query_param(url, "resume").filter(|r| !r.is_empty())
}

/// The authorization code of a `rismycar://login-callback?code=…` location.
pub fn code_from_location(location: &str) -> Option<String> {
    query_param(location, "code").filter(|c| !c.is_empty())
}

/// What the password step answered.
#[derive(Clone, PartialEq, Eq)]
pub enum PassStep {
    /// Signed in: post `token` to the resume path.
    Resume {
        /// The resume token.
        token: String,
    },
    /// The account asks for a one-time code.
    Otp,
    /// Mercedes asks to accept new legal texts first.
    LegalTexts,
    /// Mercedes proposes a passkey, which must be declined first.
    PasskeyDemo,
    /// The e-mail or password was refused.
    Refused,
    /// A success status with an answer this code does not know.
    Unexpected,
}

impl fmt::Debug for PassStep {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PassStep::Resume { .. } => f.write_str("Resume { token: <redacted> }"),
            PassStep::Otp => f.write_str("Otp"),
            PassStep::LegalTexts => f.write_str("LegalTexts"),
            PassStep::PasskeyDemo => f.write_str("PasskeyDemo"),
            PassStep::Refused => f.write_str("Refused"),
            PassStep::Unexpected => f.write_str("Unexpected"),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PassAnswer {
    result: Option<String>,
    token: Option<String>,
    #[serde(default)]
    passkey_demo_enabled: bool,
}

/// Reads the answer of `POST /ciam/auth/login/pass`. The passkey proposal is
/// checked before `result`.
pub fn pass_step(status: u16, body: &str) -> PassStep {
    if (400..500).contains(&status) {
        return PassStep::Refused;
    }
    if !(200..300).contains(&status) {
        return PassStep::Unexpected;
    }
    let Ok(answer) = serde_json::from_str::<PassAnswer>(body) else {
        return PassStep::Unexpected;
    };
    if answer.passkey_demo_enabled {
        return PassStep::PasskeyDemo;
    }
    match (answer.result.as_deref(), answer.token) {
        (Some("RESUME2OIDCP"), Some(token)) if !token.is_empty() => PassStep::Resume { token },
        (Some("GOTO_LOGIN_OTP"), _) => PassStep::Otp,
        (Some("GOTO_LOGIN_LEGAL_TEXTS"), _) => PassStep::LegalTexts,
        _ => PassStep::Unexpected,
    }
}

/// The tokens of `POST /as/token.oauth2`.
#[derive(Clone, PartialEq, Eq)]
pub struct Tokens {
    /// The bearer token.
    pub access: String,
    /// The token that renews `access`.
    pub refresh: Option<String>,
    /// The lifetime of `access`, in seconds.
    pub expires_in_s: u64,
}

impl fmt::Debug for Tokens {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Tokens")
            .field("access", &"<redacted>")
            .field("refresh", &self.refresh.as_ref().map(|_| "<redacted>"))
            .field("expires_in_s", &self.expires_in_s)
            .finish()
    }
}

#[derive(Deserialize)]
struct TokenAnswer {
    access_token: String,
    refresh_token: Option<String>,
    #[serde(default)]
    expires_in: u64,
}

/// Reads a token answer; `None` if it carries no access token.
pub fn tokens(body: &str) -> Option<Tokens> {
    let t: TokenAnswer = serde_json::from_str(body).ok()?;
    Some(Tokens {
        access: t.access_token,
        refresh: t.refresh_token,
        expires_in_s: t.expires_in,
    })
}

/// Why a sign-in did not complete.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignInError {
    /// The e-mail or password was refused.
    Refused,
    /// The account has two-factor authentication.
    TwoFactor,
    /// New legal texts must be accepted in the Mercedes app.
    LegalTexts,
    /// The account has no car.
    NoCar,
    /// Mercedes did not answer as expected.
    Unavailable,
}

impl SignInError {
    /// The text shown to the user.
    pub fn message(&self) -> &'static str {
        match self {
            SignInError::Refused => "E-mail ou mot de passe refusé.",
            SignInError::TwoFactor => {
                "Ce compte a la double authentification, que Berth ne gère pas."
            }
            SignInError::LegalTexts => {
                "Mercedes demande d'accepter de nouvelles conditions : ouvre l'app Mercedes, accepte-les, puis réessaie."
            }
            SignInError::NoCar => "Aucune voiture sur ce compte.",
            SignInError::Unavailable => "Mercedes ne répond pas, réessaie plus tard.",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pkce_matches_rfc7636() {
        let bytes = [
            116, 24, 223, 180, 151, 153, 224, 37, 79, 250, 96, 125, 216, 173, 187, 186, 22, 212,
            37, 77, 105, 214, 191, 240, 91, 88, 5, 88, 83, 132, 141, 121,
        ];
        let p = Pkce::from_random(bytes);
        assert_eq!(p.verifier, "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk");
        assert_eq!(p.challenge, "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
        assert!(!format!("{p:?}").contains(&p.verifier));
    }

    #[test]
    fn authorize_has_the_fixed_values() {
        let q = authorize_query("ch", "st");
        assert!(q.contains(&("client_id", CLIENT_ID.to_owned())));
        assert!(q.contains(&("code_challenge_method", "S256".to_owned())));
        assert!(q.contains(&("state", "st".to_owned())));
    }

    #[test]
    fn resume_is_read() {
        let url = "https://id.mercedes-benz.com/ciam/auth/login?resume=%2Fas%2Fabc%2Fresume%2Fas%2Fauthorization.ping&x=1";
        assert_eq!(
            resume_from_url(url).as_deref(),
            Some("/as/abc/resume/as/authorization.ping")
        );
        assert_eq!(resume_from_url("https://x/y?a=1"), None);
    }

    #[test]
    fn pass_steps() {
        let resume = r#"{"result":"RESUME2OIDCP","token":"t0"}"#;
        assert_eq!(
            pass_step(200, resume),
            PassStep::Resume { token: "t0".into() }
        );
        assert_eq!(
            pass_step(200, r#"{"result":"GOTO_LOGIN_OTP"}"#),
            PassStep::Otp
        );
        assert_eq!(
            pass_step(200, r#"{"result":"GOTO_LOGIN_LEGAL_TEXTS"}"#),
            PassStep::LegalTexts
        );
        assert_eq!(
            pass_step(
                200,
                r#"{"passkeyDemoEnabled":true,"result":"RESUME2OIDCP","token":"t"}"#
            ),
            PassStep::PasskeyDemo
        );
        assert_eq!(pass_step(401, "{}"), PassStep::Refused);
        assert_eq!(
            pass_step(200, r#"{"result":"SOMETHING"}"#),
            PassStep::Unexpected
        );
        assert_eq!(pass_step(200, "<html>"), PassStep::Unexpected);
        assert_eq!(pass_step(503, ""), PassStep::Unexpected);
        assert!(!format!("{:?}", pass_step(200, resume)).contains("t0"));
    }

    #[test]
    fn code_is_read() {
        assert_eq!(
            code_from_location("rismycar://login-callback?code=abc&state=x").as_deref(),
            Some("abc")
        );
        assert_eq!(
            code_from_location("rismycar://login-callback?error=x"),
            None
        );
    }

    #[test]
    fn tokens_parse() {
        let t = tokens(r#"{"access_token":"a","refresh_token":"r","expires_in":14399}"#).unwrap();
        assert_eq!(t.access, "a");
        assert_eq!(t.refresh.as_deref(), Some("r"));
        assert_eq!(t.expires_in_s, 14399);
        let shown = format!("{t:?}");
        assert!(!shown.contains("\"a\"") && !shown.contains("\"r\""));
        assert!(tokens("{}").is_none());
    }

    #[test]
    fn messages_are_french() {
        assert_eq!(
            SignInError::Refused.message(),
            "E-mail ou mot de passe refusé."
        );
    }
}
