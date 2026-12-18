//! The sign-in steps on `id.mercedes-benz.com`, from the authorize request to
//! the tokens, in the order the owner's script made them (spec, « Connexion »).

use std::sync::Arc;

use berth_core::mercedes::{
    authorize_query, code_from_location, pass_step, resume_from_url, tokens, PassStep, Pkce,
    SignInError, Tokens,
};
use reqwest::cookie::Jar;
use reqwest::header::{HeaderMap, HeaderValue, CONTENT_TYPE};
use reqwest::redirect::Policy;
use reqwest::{Client, Url};
use serde_json::json;

use super::headers::{app_headers, put, safari_headers, HTML_ACCEPT, JSON_ACCEPT, SAFARI_UA};
use super::{form, send, Answer, FORM, LOGIN, TIMEOUT};
use crate::log;

const LOGIN_HOST: &str = "id.mercedes-benz.com";
/// The app's OAuth client and callback, as in `berth_core::mercedes::login`,
/// which keeps them private to its authorize query.
const CLIENT_ID: &str = "62778dc4-1de3-44f4-af95-115f06a3a008";
const REDIRECT_URI: &str = "rismycar://login-callback";

/// The two clients of one sign-in. They share a new cookie jar that holds
/// `CIAM.DEVICE`, like the script's fresh session: `follow` follows
/// redirects, as that session did; `stay` does not, for the resume step,
/// whose redirect to `rismycar://` carries the code and cannot be followed.
pub(super) struct Flow<'a> {
    follow: Client,
    stay: Client,
    version: &'a str,
    session: &'a str,
}

impl<'a> Flow<'a> {
    /// The clients of a new sign-in; `None` (logged) if they cannot be built.
    pub(super) fn new(device: &str, version: &'a str, session: &'a str) -> Option<Flow<'a>> {
        let jar = Arc::new(Jar::default());
        let url = Url::parse(LOGIN).ok()?;
        jar.add_cookie_str(&format!("CIAM.DEVICE={device}"), &url);
        let build = |policy| {
            Client::builder()
                .timeout(TIMEOUT)
                .cookie_provider(Arc::clone(&jar))
                .redirect(policy)
                .build()
        };
        match (build(Policy::default()), build(Policy::none())) {
            (Ok(follow), Ok(stay)) => Some(Flow {
                follow,
                stay,
                version,
                session,
            }),
            (Err(e), _) | (_, Err(e)) => {
                log::line(&format!("mercedes: no sign-in client: {}", e.without_url()));
                None
            }
        }
    }

    /// From the authorize request to the authorization code. `rid` is the
    /// password step's random request id.
    pub(super) async fn code(
        &self,
        email: &str,
        password: &str,
        pkce: &Pkce,
        rid: &str,
    ) -> Result<String, SignInError> {
        let unavailable = SignInError::Unavailable;
        let resume = self.authorize(pkce).await?;

        let ua =
            json!({"browserName": "Mobile Safari", "browserVersion": "15.6.6", "osName": "iOS"});
        let request = self
            .follow
            .post(format!("{LOGIN}/ciam/auth/ua"))
            .headers(safari_headers("*/*", false))
            .body(ua.to_string());
        send("user agent", request).await.ok_or(unavailable)?;

        let request = self
            .follow
            .post(format!("{LOGIN}/ciam/auth/login/user"))
            .headers(safari_headers(JSON_ACCEPT, true))
            .body(json!({ "username": email }).to_string());
        let answer = send("login user", request).await.ok_or(unavailable)?;
        user_step(answer.status)?;

        let mut body = json!({
            "username": email,
            "password": password,
            "rememberMe": false,
            "rid": rid,
        });
        let request = self
            .follow
            .post(format!("{LOGIN}/ciam/auth/login/pass"))
            .headers(safari_headers(JSON_ACCEPT, true))
            .body(body.to_string());
        let mut step = pass_answer(send("login pass", request).await)?;
        if step == PassStep::PasskeyDemo {
            // Declined as mbapi2020 does: the same body, plus the refusal.
            body["disablePasskeyDemo"] = json!(true);
            let request = self
                .follow
                .post(format!("{LOGIN}/ciam/auth/disablePasskeyDemo"))
                .headers(safari_headers(JSON_ACCEPT, true))
                .body(body.to_string());
            step = pass_answer(send("disable passkey demo", request).await)?;
        }
        drop(body);
        // `PassStep`'s Debug hides the resume token.
        log::line(&format!("mercedes: login pass result {step:?}"));
        let token = resume_token(step)?;

        let mut headers = safari_headers(HTML_ACCEPT, true);
        headers.insert(CONTENT_TYPE, HeaderValue::from_static(FORM));
        let request = self
            .stay
            .post(resume)
            .headers(headers)
            .body(form(&[("token", token.as_str())]));
        let answer = send("resume", request).await.ok_or(unavailable)?;
        let code = answer.location.as_deref().and_then(code_from_location);
        if code.is_none() {
            log::line("mercedes: resume -> no authorization code");
        }
        code.ok_or(unavailable)
    }

    /// The authorize request, redirects followed; the resume URL of where it ended.
    async fn authorize(&self, pkce: &Pkce) -> Result<Url, SignInError> {
        // The script sent no `state`, and nothing checks one on the way back.
        let query: Vec<_> = authorize_query(&pkce.challenge, "")
            .into_iter()
            .filter(|(key, _)| *key != "state")
            .collect();
        let url = Url::parse_with_params(&format!("{LOGIN}/as/authorization.oauth2"), &query)
            .map_err(|_| SignInError::Unavailable)?;
        let mut headers = HeaderMap::new();
        put(&mut headers, "user-agent", SAFARI_UA);
        put(&mut headers, "accept", HTML_ACCEPT);
        put(&mut headers, "accept-language", "fr-BE,fr;q=0.9");
        let answer = send("authorize", self.follow.get(url).headers(headers))
            .await
            .ok_or(SignInError::Unavailable)?;
        resume_from_url(&answer.url)
            .and_then(|path| resume_url(&path))
            .ok_or_else(|| {
                log::line("mercedes: authorize -> no resume path");
                SignInError::Unavailable
            })
    }

    /// Exchanges the authorization code for the tokens.
    pub(super) async fn tokens(&self, code: &str, pkce: &Pkce) -> Result<Tokens, SignInError> {
        let mut headers = app_headers(self.version, self.session);
        headers.insert(CONTENT_TYPE, HeaderValue::from_static(FORM));
        let body = form(&[
            ("client_id", CLIENT_ID),
            ("code", code),
            ("code_verifier", pkce.verifier.as_str()),
            ("grant_type", "authorization_code"),
            ("redirect_uri", REDIRECT_URI),
        ]);
        let request = self
            .follow
            .post(format!("{LOGIN}/as/token.oauth2"))
            .headers(headers)
            .body(body);
        let answer = send("token", request)
            .await
            .ok_or(SignInError::Unavailable)?;
        if answer.status >= 400 {
            return Err(SignInError::Unavailable);
        }
        tokens(&answer.body).ok_or(SignInError::Unavailable)
    }
}

/// The password step's answer. A 429 is a busy server, not the refused
/// password `pass_step` makes of any 4xx.
fn pass_answer(answer: Option<Answer>) -> Result<PassStep, SignInError> {
    let answer = answer.ok_or(SignInError::Unavailable)?;
    if answer.status == 429 {
        return Err(SignInError::Unavailable);
    }
    Ok(pass_step(answer.status, &answer.body))
}

/// The e-mail step: a 4xx refuses the address; a 429 or a 5xx is Mercedes
/// not answering.
fn user_step(status: u16) -> Result<(), SignInError> {
    match status {
        429 | 500.. => Err(SignInError::Unavailable),
        400..=499 => Err(SignInError::Refused),
        _ => Ok(()),
    }
}

/// The resume token of the password step, or the error it stands for. A
/// passkey proposal still there after it was declined is unexpected.
fn resume_token(step: PassStep) -> Result<String, SignInError> {
    match step {
        PassStep::Resume { token } => Ok(token),
        PassStep::Otp => Err(SignInError::TwoFactor),
        PassStep::LegalTexts => Err(SignInError::LegalTexts),
        PassStep::Refused => Err(SignInError::Refused),
        PassStep::PasskeyDemo | PassStep::Unexpected => Err(SignInError::Unavailable),
    }
}

/// The URL of a resume path, which must stay on the login host: the resume
/// token is posted there.
fn resume_url(path: &str) -> Option<Url> {
    if !path.starts_with('/') || path.starts_with("//") {
        return None;
    }
    let url = Url::parse(&format!("{LOGIN}{path}")).ok()?;
    (url.host_str() == Some(LOGIN_HOST)).then_some(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_e_mail_step_refuses_on_4xx_but_not_on_429() {
        assert_eq!(user_step(200), Ok(()));
        assert_eq!(user_step(400), Err(SignInError::Refused));
        assert_eq!(user_step(404), Err(SignInError::Refused));
        assert_eq!(user_step(429), Err(SignInError::Unavailable));
        assert_eq!(user_step(500), Err(SignInError::Unavailable));
    }

    #[test]
    fn a_429_on_the_password_step_is_not_a_refused_password() {
        let answer = |status| Answer {
            status,
            url: String::new(),
            location: None,
            body: String::new(),
        };
        assert_eq!(
            pass_answer(Some(answer(429))),
            Err(SignInError::Unavailable)
        );
        assert_eq!(pass_answer(Some(answer(401))), Ok(PassStep::Refused));
        assert_eq!(pass_answer(None), Err(SignInError::Unavailable));
    }

    #[test]
    fn each_password_answer_maps_to_its_error() {
        let resume = PassStep::Resume { token: "r".into() };
        assert_eq!(resume_token(resume), Ok("r".to_owned()));
        assert_eq!(resume_token(PassStep::Otp), Err(SignInError::TwoFactor));
        assert_eq!(
            resume_token(PassStep::LegalTexts),
            Err(SignInError::LegalTexts)
        );
        assert_eq!(resume_token(PassStep::Refused), Err(SignInError::Refused));
        assert_eq!(
            resume_token(PassStep::Unexpected),
            Err(SignInError::Unavailable)
        );
        assert_eq!(
            resume_token(PassStep::PasskeyDemo),
            Err(SignInError::Unavailable)
        );
    }

    #[test]
    fn the_resume_path_stays_on_the_login_host() {
        assert_eq!(
            resume_url("/as/abc/resume/as/authorization.ping").map(|u| u.to_string()),
            Some("https://id.mercedes-benz.com/as/abc/resume/as/authorization.ping".to_owned())
        );
        assert_eq!(resume_url("@evil.example/x"), None);
        assert_eq!(resume_url("//evil.example/x"), None);
        assert_eq!(resume_url("https://evil.example/x"), None);
    }
}
