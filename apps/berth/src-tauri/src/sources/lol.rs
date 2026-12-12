//! The League of Legends widget's source: the player's profile, read from the
//! League client running on this PC while a tile of it is placed.
//!
//! The client's `lockfile` (next to its executable) gives the port and password
//! of its local API; both change at every client start, so it is read again each
//! time the client is found. The last profile is cached on disk, and shown as
//! not live while the client is closed.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use berth_core::layout::InstanceId;
use berth_core::lol::{
    build, image_file, image_path, load, parse_champions, parse_lockfile, parse_matches,
    parse_ranked, parse_summoner, save, Lockfile, LolView, CHAMPIONS_PATH, MATCHES_PATH,
    PROCESS_STEP, PROFILE_STEP, RANKED_PATH, SUMMONER_PATH,
};

use super::{Publisher, Source};
use crate::log;
use crate::lol_http::{is_http_status, LolHttp, MAX_IMAGE};
use crate::png::png_data_url;

/// The League client's process, whose folder holds the `lockfile`.
const CLIENT_EXE: &str = "LeagueClientUx.exe";

/// What a route gives: its body, or why it could not be fetched.
type Fetch<'a> = &'a dyn Fn(&str) -> Result<Vec<u8>, String>;

/// Feeds the `lol` widget; asks only while a tile of it is placed.
pub struct LolSource {
    http: LolHttp,
    /// The lockfile of the client now running, shared with the `image` action,
    /// which runs on another thread; `None` while the client is closed.
    lock: Mutex<Option<Lockfile>>,
}

impl LolSource {
    /// A source with its own HTTP client.
    pub fn new() -> LolSource {
        LolSource {
            http: LolHttp::new(),
            lock: Mutex::new(None),
        }
    }

    /// The current lockfile; the guard is held for the copy only.
    fn lockfile(&self) -> Option<Lockfile> {
        self.lock
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn set_lockfile(&self, lock: Option<Lockfile>) {
        *self.lock.lock().unwrap_or_else(PoisonError::into_inner) = lock;
    }

    /// One look at the client: the verdict, and the new profile when one was read.
    fn look(
        &self,
        due: bool,
        champions: &mut Option<HashMap<u32, String>>,
    ) -> (Seen, Option<LolView>) {
        let Some(lock) = read_lockfile() else {
            self.set_lockfile(None);
            return (Seen::Gone, None);
        };
        self.set_lockfile(Some(lock.clone()));
        if !due {
            return (Seen::Idle, None);
        }
        let fetch = |path: &str| self.http.get(&lock, path);
        classify(refresh(&fetch, champions, now_ms()))
    }
}

impl Source for LolSource {
    fn kind(&self) -> &'static str {
        "lol"
    }

    fn run(self: std::sync::Arc<Self>, publisher: Publisher) {
        let dir = cache_dir();
        let mut shown: Option<LolView> = None;
        let mut champions = None;
        let mut link = Link::Closed;
        let mut last_refresh: Option<Instant> = None;
        loop {
            publisher.wait_wanted();
            // Nothing is read from disk while no tile is placed.
            let view =
                shown.get_or_insert_with(|| load(&dir).map_or_else(LolView::unset, LolView::stale));
            publish(&publisher, view);
            while publisher.wanted() {
                let due = link == Link::Closed
                    || last_refresh.is_none_or(|at| at.elapsed() >= PROFILE_STEP);
                let (seen, fresh) = self.look(due, &mut champions);
                if due && matches!(seen, Seen::Answered | Seen::Refused(_)) {
                    last_refresh = Some(Instant::now());
                }
                if let Some(fresh) = fresh {
                    if let Err(e) = save(&dir, &fresh) {
                        log::line(&format!("lol: cache not written: {e}"));
                    }
                    *view = fresh;
                    publish(&publisher, view);
                }
                let step = transition(&link, &seen);
                if let Some(notice) = step.notice {
                    log::line(&notice);
                }
                if step.republish_stale {
                    *view = view.clone().stale();
                    publish(&publisher, view);
                }
                link = step.next;
                sleep_while_wanted(&publisher, PROCESS_STEP);
            }
        }
    }

    fn action(
        &self,
        _tile: InstanceId,
        name: &str,
        payload: serde_json::Value,
    ) -> Result<serde_json::Value, String> {
        if name != "image" {
            return Err(format!("unknown action {name}"));
        }
        let id = payload
            .get("id")
            .and_then(serde_json::Value::as_str)
            .ok_or("image: no id")?;
        let lock = self.lockfile();
        let fetch = |path: &str| match &lock {
            Some(lock) => self.http.get_limited(lock, path, MAX_IMAGE),
            None => Err("client closed".to_string()),
        };
        Ok(image(&fetch, &cache_dir().join("images"), id)
            .map_or(serde_json::Value::Null, serde_json::Value::String))
    }
}

fn cache_dir() -> PathBuf {
    berth_shell::cache_dir("lol")
}

/// The lockfile of the running client; `None` when it is not running or the file
/// is missing or malformed.
fn read_lockfile() -> Option<Lockfile> {
    let dir = berth_shell::process_dir(CLIENT_EXE)?;
    parse_lockfile(&std::fs::read_to_string(dir.join("lockfile")).ok()?)
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

fn publish(publisher: &Publisher, view: &LolView) {
    if let Ok(value) = serde_json::to_value(view) {
        publisher.publish(value);
    }
}

/// Sleeps up to `delay`, a second at a time, and returns early when the last tile goes.
fn sleep_while_wanted(publisher: &Publisher, delay: Duration) {
    let until = Instant::now() + delay;
    while publisher.wanted() && Instant::now() < until {
        std::thread::sleep(
            Duration::from_secs(1).min(until.saturating_duration_since(Instant::now())),
        );
    }
}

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

/// What a refresh says about the client.
fn classify(result: Result<LolView, Fail>) -> (Seen, Option<LolView>) {
    match result {
        Ok(view) => (Seen::Answered, Some(view)),
        Err(Fail::Gone(_)) => (Seen::Gone, None),
        Err(Fail::Route { route, .. }) => (Seen::Refused(route), None),
    }
}

/// The first bytes of every PNG file.
const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

/// Where the next temporary file of an image goes: unique per call, so two
/// threads never write the same one.
fn temp_for(file: &Path) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let mut name = file.as_os_str().to_owned();
    name.push(format!(".{n}.tmp"));
    PathBuf::from(name)
}

/// The image `id` as a data URL: from the cache first, else from the client,
/// which is then written to the cache when it gave a PNG. `None` for an id
/// the widget does not use, or when neither has a PNG of it.
fn image(fetch: Fetch, dir: &Path, id: &str) -> Option<String> {
    let file = dir.join(image_file(id)?);
    if let Some(bytes) = std::fs::read(&file)
        .ok()
        .filter(|b| b.starts_with(PNG_SIGNATURE))
    {
        return Some(png_data_url(&bytes));
    }
    let bytes = fetch(&image_path(id)?)
        .ok()
        .filter(|b| b.starts_with(PNG_SIGNATURE))?;
    if std::fs::create_dir_all(dir).is_ok() {
        // Through a temp file and a rename: a reader never sees a half-written image.
        let tmp = temp_for(&file);
        if std::fs::write(&tmp, &bytes).is_err() || std::fs::rename(&tmp, &file).is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
    }
    Some(png_data_url(&bytes))
}

/// How the client was last found.
#[derive(Debug, Clone, PartialEq)]
enum Link {
    /// Not running, or not answering.
    Closed,
    /// Answering, and its profile reads.
    Open,
    /// Answering, but this route's body does not parse.
    Refusing(&'static str),
}

/// What one look at the client found.
#[derive(Debug, Clone, PartialEq)]
enum Seen {
    /// No client, or it does not answer (a lockfile left by a dead client too).
    Gone,
    /// The client answered and the profile parsed.
    Answered,
    /// The client answered, but this route did not parse.
    Refused(&'static str),
    /// The client runs; nothing was asked this time.
    Idle,
}

/// What `run` does after a look: the new link, the one log line a change
/// deserves, and whether the shown profile must be republished as not live.
#[derive(Debug, PartialEq)]
struct Step {
    next: Link,
    notice: Option<String>,
    republish_stale: bool,
}

/// The state transition of `run`: a log line only when the state changes, never
/// per attempt.
fn transition(prev: &Link, seen: &Seen) -> Step {
    let step = |next: Link, notice: Option<String>, republish_stale: bool| Step {
        next,
        notice,
        republish_stale,
    };
    match (prev, seen) {
        (Link::Closed, Seen::Gone) => step(Link::Closed, None, false),
        (_, Seen::Gone) => step(Link::Closed, Some("lol: client gone".into()), true),
        (Link::Closed, Seen::Answered) => step(Link::Open, Some("lol: client found".into()), false),
        (Link::Refusing(_), Seen::Answered) => {
            step(Link::Open, Some("lol: profile reads again".into()), false)
        }
        (Link::Refusing(was), Seen::Refused(route)) if was == route => {
            step(prev.clone(), None, false)
        }
        (_, Seen::Refused(route)) => step(
            Link::Refusing(route),
            Some(format!("lol: route {route} does not parse")),
            false,
        ),
        (_, Seen::Answered | Seen::Idle) => step(prev.clone(), None, false),
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use berth_core::lol::{LolState, CHAMPIONS_PATH, MATCHES_PATH, RANKED_PATH, SUMMONER_PATH};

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

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\nbody";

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

    #[test]
    fn image_refuses_a_forged_id() {
        let dir = tempfile::tempdir().unwrap();
        let calls = Cell::new(0);
        let fetch = |_: &str| {
            calls.set(calls.get() + 1);
            Ok(PNG.to_vec())
        };
        assert_eq!(image(&fetch, dir.path(), "champion:../../x"), None);
        assert_eq!(calls.get(), 0);
    }

    #[test]
    fn image_is_served_from_the_cache_without_the_client() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("champion-103.png"), PNG).unwrap();
        let down = |_: &str| Err("connection refused".to_string());
        let url = image(&down, dir.path(), "champion:103").unwrap();
        assert!(url.starts_with("data:image/png;base64,"));
    }

    #[test]
    fn image_is_fetched_once_then_cached() {
        let dir = tempfile::tempdir().unwrap();
        let calls = Cell::new(0);
        let fetch = |path: &str| {
            assert_eq!(path, "/lol-game-data/assets/v1/champion-icons/103.png");
            calls.set(calls.get() + 1);
            Ok(PNG.to_vec())
        };
        let first = image(&fetch, dir.path(), "champion:103").unwrap();
        let second = image(&fetch, dir.path(), "champion:103").unwrap();
        assert_eq!(first, second);
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn image_does_not_cache_an_empty_body() {
        let dir = tempfile::tempdir().unwrap();
        let empty = |_: &str| Ok(Vec::new());
        assert_eq!(image(&empty, dir.path(), "champion:103"), None);
        assert!(!dir.path().join("champion-103.png").exists());
    }

    #[test]
    fn image_refuses_a_body_that_is_not_a_png() {
        let dir = tempfile::tempdir().unwrap();
        let html = |_: &str| Ok(b"<html>".to_vec());
        assert_eq!(image(&html, dir.path(), "champion:103"), None);
        assert!(!dir.path().join("champion-103.png").exists());
    }

    #[test]
    fn image_ignores_a_cached_file_that_is_not_a_png() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("champion-103.png"), b"\x89PN").unwrap();
        let down = |_: &str| Err("connection refused".to_string());
        assert_eq!(image(&down, dir.path(), "champion:103"), None);
        let fetch = |_: &str| Ok(PNG.to_vec());
        assert!(image(&fetch, dir.path(), "champion:103").is_some());
        assert_eq!(
            std::fs::read(dir.path().join("champion-103.png")).unwrap(),
            PNG
        );
        let leftovers = std::fs::read_dir(dir.path()).unwrap().count();
        assert_eq!(leftovers, 1, "no temp file stays");
    }

    #[test]
    fn an_emblem_has_no_client_path() {
        let dir = tempfile::tempdir().unwrap();
        let fetch = |_: &str| panic!("no request for an emblem");
        assert_eq!(image(&fetch, dir.path(), "emblem:GOLD"), None);
    }

    /// Runs `seen` through [`transition`] and returns the log lines and the
    /// number of stale republications.
    fn replay(seens: &[Seen]) -> (Vec<String>, usize) {
        let mut link = Link::Closed;
        let (mut lines, mut stale) = (Vec::new(), 0);
        for seen in seens {
            let step = transition(&link, seen);
            lines.extend(step.notice);
            stale += usize::from(step.republish_stale);
            link = step.next;
        }
        (lines, stale)
    }

    #[test]
    fn a_lockfile_with_a_dead_client_is_a_closed_client_logged_once() {
        // The lockfile is there, the connection is refused: `look` says Gone each time.
        let (lines, stale) = replay(&[
            Seen::Gone,
            Seen::Gone,
            Seen::Answered,
            Seen::Idle,
            Seen::Gone,
            Seen::Gone,
            Seen::Gone,
        ]);
        assert_eq!(lines, ["lol: client found", "lol: client gone"]);
        assert_eq!(stale, 1);
    }

    #[test]
    fn a_closed_client_from_the_start_logs_nothing_and_keeps_the_cached_view() {
        assert_eq!(replay(&[Seen::Gone, Seen::Gone]), (Vec::new(), 0));
    }

    #[test]
    fn a_route_that_does_not_parse_is_logged_once_with_its_name() {
        let (lines, stale) = replay(&[
            Seen::Answered,
            Seen::Refused("ranked"),
            Seen::Refused("ranked"),
            Seen::Refused("matches"),
            Seen::Answered,
        ]);
        assert_eq!(
            lines,
            [
                "lol: client found",
                "lol: route ranked does not parse",
                "lol: route matches does not parse",
                "lol: profile reads again",
            ]
        );
        assert_eq!(stale, 0);
    }
}
