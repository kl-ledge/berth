//! The League of Legends widget's source: the player's profile and live game
//! flow (queue, champion select, in-game score, post-game summary), read from
//! the League client and the running game on this PC while a tile of it is placed.
//!
//! The client's `lockfile` (next to its executable) gives the port and password
//! of its local API; both change at every client start, so it is read again each
//! time the client is found. The last profile is cached on disk, and shown as
//! not live while the client is closed.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use berth_core::layout::InstanceId;
use berth_core::lol::{
    load, parse_lockfile, save, ChampionCatalog, LatestMatch, Lockfile, LolView, RankedTotals,
    Session,
};

use super::lol_image::image;
use super::lol_link::{due, refusals_after, transition, Link, Seen};
use super::lol_refresh::{read_profile, ProfileRead};
use super::{Publisher, Source};
use crate::log;
use crate::lol_http::{LolHttp, MAX_IMAGE, MAX_SPLASH};

/// The League client's process, whose folder holds the `lockfile`.
const CLIENT_EXE: &str = "LeagueClientUx.exe";

/// Feeds the `lol` widget; asks only while a tile of it is placed.
pub struct LolSource {
    http: LolHttp,
    /// The lockfile of the client now running, shared with the `image` action,
    /// which runs on another thread; `None` while the client is closed or no
    /// tile is placed.
    lock: Mutex<Option<Lockfile>>,
    /// Cached item id -> client `iconPath` map, populated lazily on the first `item:` request.
    items: Mutex<Option<HashMap<u32, String>>>,
}

impl LolSource {
    /// A source with its own HTTP client.
    pub fn new() -> LolSource {
        LolSource {
            http: LolHttp::new(),
            lock: Mutex::new(None),
            items: Mutex::new(None),
        }
    }

    /// The current lockfile; the guard is held for the copy only.
    fn lockfile(&self) -> Option<Lockfile> {
        self.lock
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Stores `lock` as the current lockfile; true when it differs from the one
    /// stored before (port or password: the client restarted).
    fn set_lockfile(&self, lock: Option<Lockfile>) -> bool {
        let mut stored = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let changed = *stored != lock;
        *stored = lock;
        changed
    }

    /// Reads the profile from the client `lock` names: the verdict, and the new
    /// profile read when one succeeded.
    fn ask(
        &self,
        lock: &Lockfile,
        champions: &mut Option<ChampionCatalog>,
    ) -> (Seen, Option<ProfileRead>) {
        let fetch = |path: &str| self.http.get(lock, path);
        read_profile(&fetch, champions, now_ms())
    }
}

impl Source for LolSource {
    fn kind(&self) -> &'static str {
        "lol"
    }

    fn run(self: std::sync::Arc<Self>, publisher: Publisher) {
        let dir = cache_dir();
        let mut profile: Option<LolView> = None;
        let mut published: Option<LolView> = None;
        let mut champions: Option<ChampionCatalog> = None;
        let mut totals = RankedTotals::default();
        let mut latest_match: Option<LatestMatch> = None;
        let mut session = Session::new();
        let mut link = Link::Closed;
        let mut refusals = 0;
        let mut last_refresh: Option<Instant> = None;
        loop {
            publisher.wait_wanted();
            // Nothing is read from disk while no tile is placed.
            let base = profile
                .get_or_insert_with(|| load(&dir).map_or_else(LolView::unset, LolView::stale));
            publish_if_changed(&publisher, &mut published, base);
            while publisher.wanted() {
                let lock = read_lockfile();
                let changed = self.set_lockfile(lock.clone());
                let mut refreshed_now = false;

                if let Some(lock) = &lock {
                    let since = last_refresh.map(|at| at.elapsed());
                    let (seen, fresh) = if due(&link, refusals, since, changed) {
                        let (seen, fresh) = self.ask(lock, &mut champions);
                        if matches!(seen, Seen::Answered | Seen::Refused(_)) {
                            last_refresh = Some(Instant::now());
                        }
                        (seen, fresh)
                    } else {
                        (Seen::Idle, None)
                    };
                    refusals = refusals_after(refusals, &seen);
                    if let Some(read) = fresh {
                        save_profile(&dir, &read.view);
                        *base = read.view;
                        totals = read.totals;
                        latest_match = read.latest_match;
                        refreshed_now = true;
                    }
                    let step = transition(&link, &seen);
                    if let Some(notice) = step.notice {
                        log::line(&notice);
                    }
                    if step.republish_stale {
                        *base = base.clone().stale();
                    }
                    link = step.next;
                }

                let live_fetch = |path: &str| self.http.get_live(path);
                let empty_catalog = ChampionCatalog::default();
                let catalog = champions.as_ref().unwrap_or(&empty_catalog);
                let mut tick = match &lock {
                    Some(lock) => {
                        let client_fetch = |path: &str| self.http.get(lock, path);
                        session.step(
                            Some(&client_fetch),
                            &live_fetch,
                            base,
                            totals,
                            latest_match,
                            catalog,
                        )
                    }
                    None => session.step(None, &live_fetch, base, totals, latest_match, catalog),
                };

                if refreshed_now {
                    if let Some(updated) = session.on_profile_updated(base, totals, latest_match) {
                        tick.view = Some(updated);
                    }
                } else if tick.refresh_profile {
                    if let Some(lock) = &lock {
                        let (seen, fresh) = self.ask(lock, &mut champions);
                        if matches!(seen, Seen::Answered | Seen::Refused(_)) {
                            last_refresh = Some(Instant::now());
                        }
                        refusals = refusals_after(refusals, &seen);
                        if let Some(read) = fresh {
                            save_profile(&dir, &read.view);
                            *base = read.view;
                            totals = read.totals;
                            latest_match = read.latest_match;
                            if let Some(updated) =
                                session.on_profile_updated(base, totals, latest_match)
                            {
                                tick.view = Some(updated);
                            }
                        }
                        let step = transition(&link, &seen);
                        if let Some(notice) = step.notice {
                            log::line(&notice);
                        }
                        link = step.next;
                    }
                }

                if lock.is_none() && !tick.live_active {
                    refusals = refusals_after(refusals, &Seen::Gone);
                    let step = transition(&link, &Seen::Gone);
                    if let Some(notice) = step.notice {
                        log::line(&notice);
                    }
                    if step.republish_stale {
                        *base = base.clone().stale();
                    }
                    link = step.next;
                }

                let next = tick.view.as_ref().unwrap_or(base);
                publish_if_changed(&publisher, &mut published, next);
                sleep_while_wanted(&publisher, tick.delay);
            }
            // The password is not kept while no tile wants the client.
            self.set_lockfile(None);
            session.reset();
            published = None;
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
        let max_bytes = if id.starts_with("splash:") {
            MAX_SPLASH
        } else {
            MAX_IMAGE
        };
        let fetch_image = |path: &str| match &lock {
            Some(lock) => self.http.get_limited(lock, path, max_bytes),
            None => Err("client closed".to_string()),
        };
        let fetch_json = |path: &str| match &lock {
            Some(lock) => self.http.get(lock, path),
            None => Err("client closed".to_string()),
        };
        Ok(image(
            &fetch_image,
            &fetch_json,
            &self.items,
            &cache_dir().join("images"),
            id,
        )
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

fn save_profile(dir: &std::path::Path, view: &LolView) {
    if let Err(e) = save(dir, &view.as_profile()) {
        log::line(&format!("lol: cache not written: {e}"));
    }
}

fn publish_if_changed(publisher: &Publisher, published: &mut Option<LolView>, view: &LolView) {
    if published.as_ref() == Some(view) {
        return;
    }
    if let Ok(value) = serde_json::to_value(view) {
        publisher.publish(value);
        *published = Some(view.clone());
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
