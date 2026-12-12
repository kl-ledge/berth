//! How the League source reads the profile: the four routes asked in turn,
//! and what their failure says about the client (gone, or refusing a route).
//!
//! It takes the requests as a function, so the tests never reach a client.

use std::collections::HashMap;

use berth_core::lol::{
    build, parse_champions, parse_matches, parse_ranked, parse_summoner, LolView, CHAMPIONS_PATH,
    MATCHES_PATH, RANKED_PATH, SUMMONER_PATH,
};

use super::lol_link::Seen;
use crate::lol_http::is_http_status;

/// What a route gives: its body, or why it could not be fetched.
pub(super) type Fetch<'a> = &'a dyn Fn(&str) -> Result<Vec<u8>, String>;

/// Why a refresh gave nothing.
#[derive(Debug, PartialEq)]
enum Fail {
    /// A request got no answer (refused, timed out): the client is not there.
    Gone(String),
    /// The client answered, but a route gave an HTTP error status or a body
    /// that does not parse.
    Route {
        /// The route's name.
        route: &'static str,
        /// What went wrong, starting with the route's name.
        message: String,
    },
}

impl std::fmt::Display for Fail {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Fail::Gone(message) | Fail::Route { message, .. } => f.write_str(message),
        }
    }
}

/// Reads the body of `path` as text, tagging a failure with `route`.
fn read(fetch: Fetch, path: &str, route: &'static str) -> Result<String, Fail> {
    let body = fetch(path).map_err(|e| {
        let message = format!("{route}: {e}");
        if is_http_status(&e) {
            Fail::Route { route, message }
        } else {
            Fail::Gone(message)
        }
    })?;
    String::from_utf8(body).map_err(|_| Fail::Route {
        route,
        message: format!("{route}: not UTF-8"),
    })
}

/// Reads the profile through `fetch`: the champions once (kept in `champions`),
/// then the player, the ranks and the games. Stops at the first route that
/// fails, so a dead client costs one request.
///
/// # Errors
///
/// A [`Fail`] whose message names the route that failed or did not parse.
fn refresh(
    fetch: Fetch,
    champions: &mut Option<HashMap<u32, String>>,
    now_ms: u64,
) -> Result<LolView, Fail> {
    let shape = |route: &'static str| {
        move |e: String| Fail::Route {
            route,
            message: format!("{route}: {e}"),
        }
    };
    if champions.is_none() {
        let body = read(fetch, CHAMPIONS_PATH, "champions")?;
        *champions = Some(parse_champions(&body).map_err(shape("champions"))?);
    }
    let names = champions.as_ref().ok_or_else(|| Fail::Route {
        route: "champions",
        message: "champions: missing".to_string(),
    })?;
    let player =
        parse_summoner(&read(fetch, SUMMONER_PATH, "summoner")?).map_err(shape("summoner"))?;
    let ranks = parse_ranked(&read(fetch, RANKED_PATH, "ranked")?).map_err(shape("ranked"))?;
    let games = parse_matches(&read(fetch, MATCHES_PATH, "matches")?, &player.puuid, names)
        .map_err(shape("matches"))?;
    Ok(build(&player, ranks, &games, now_ms))
}

/// Reads the profile through `fetch` and says what that tells of the client:
/// the verdict, and the new profile when one was read.
pub(super) fn read_profile(
    fetch: Fetch,
    champions: &mut Option<HashMap<u32, String>>,
    now_ms: u64,
) -> (Seen, Option<LolView>) {
    classify(refresh(fetch, champions, now_ms))
}

/// What a refresh says about the client.
fn classify(result: Result<LolView, Fail>) -> (Seen, Option<LolView>) {
    match result {
        Ok(view) => (Seen::Answered, Some(view)),
        Err(Fail::Gone(_)) => (Seen::Gone, None),
        Err(Fail::Route { route, .. }) => (Seen::Refused(route), None),
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use berth_core::lol::LolState;

    use super::*;

    const SUMMONER: &str =
        include_str!("../../../../../crates/berth-core/tests/fixtures/lol/summoner.json");
    const RANKED: &str =
        include_str!("../../../../../crates/berth-core/tests/fixtures/lol/ranked.json");
    const MATCHES: &str =
        include_str!("../../../../../crates/berth-core/tests/fixtures/lol/matches.json");
    const CHAMPIONS: &str =
        include_str!("../../../../../crates/berth-core/tests/fixtures/lol/champions.json");

    fn serve(path: &str) -> Result<Vec<u8>, String> {
        let body = match path {
            SUMMONER_PATH => SUMMONER,
            RANKED_PATH => RANKED,
            MATCHES_PATH => MATCHES,
            CHAMPIONS_PATH => CHAMPIONS,
            other => return Err(format!("unexpected {other}")),
        };
        Ok(body.as_bytes().to_vec())
    }

    #[test]
    fn refresh_builds_the_profile_from_the_four_routes() {
        let mut champions = None;
        let view = refresh(&serve, &mut champions, 1000).unwrap();
        assert_eq!(view.state, LolState::Profile);
        assert!(view.live);
        assert_eq!(view.player.as_deref(), Some("Joueur1"));
        assert!(champions.is_some());
    }

    #[test]
    fn refresh_fails_when_the_client_refuses() {
        let refuse = |_: &str| Err("connection refused".to_string());
        assert!(refresh(&refuse, &mut None, 0).is_err());
    }

    #[test]
    fn refresh_fails_on_a_route_that_changed_shape() {
        let changed = |path: &str| {
            if path == RANKED_PATH {
                Ok(b"{}".to_vec())
            } else {
                serve(path)
            }
        };
        let error = refresh(&changed, &mut None, 0).unwrap_err();
        assert!(error.to_string().starts_with("ranked"), "{error}");
        assert_eq!(classify(Err(error)), (Seen::Refused("ranked"), None));
    }

    #[test]
    fn a_refused_connection_is_a_gone_client_and_costs_one_request() {
        let calls = Cell::new(0);
        let refuse = |_: &str| {
            calls.set(calls.get() + 1);
            Err("error sending request".to_string())
        };
        let result = refresh(&refuse, &mut None, 0);
        assert_eq!(calls.get(), 1);
        assert_eq!(classify(result), (Seen::Gone, None));
    }

    #[test]
    fn an_http_status_is_a_refused_route_not_a_gone_client() {
        let renamed = |path: &str| {
            if path == SUMMONER_PATH {
                Err("HTTP 404 Not Found".to_string())
            } else {
                serve(path)
            }
        };
        let result = refresh(&renamed, &mut None, 0);
        assert_eq!(classify(result), (Seen::Refused("summoner"), None));
    }
}
