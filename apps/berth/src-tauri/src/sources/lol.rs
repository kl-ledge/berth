//! The League of Legends widget's source: the player's profile, read from the
//! League client running on this PC while a tile of it is placed.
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
use berth_core::lol::{load, parse_lockfile, save, Lockfile, LolView, PROCESS_STEP};

use super::lol_image::image;
use super::lol_link::{due, refusals_after, transition, Link, Seen};
use super::lol_refresh::read_profile;
use super::{Publisher, Source};
use crate::log;
use crate::lol_http::{LolHttp, MAX_IMAGE};

/// The League client's process, whose folder holds the `lockfile`.
const CLIENT_EXE: &str = "LeagueClientUx.exe";

/// Feeds the `lol` widget; asks only while a tile of it is placed.
pub struct LolSource {
    http: LolHttp,
    /// The lockfile of the client now running, shared with the `image` action,
    /// which runs on another thread; `None` while the client is closed or no
    /// tile is placed.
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

    /// Stores `lock` as the current lockfile; true when it differs from the one
    /// stored before (port or password: the client restarted).
    fn set_lockfile(&self, lock: Option<Lockfile>) -> bool {
        let mut stored = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let changed = *stored != lock;
        *stored = lock;
        changed
    }

    /// Reads the profile from the client `lock` names: the verdict, and the new
    /// profile when one was read.
    fn ask(
        &self,
        lock: &Lockfile,
        champions: &mut Option<HashMap<u32, String>>,
    ) -> (Seen, Option<LolView>) {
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
        let mut shown: Option<LolView> = None;
        let mut champions = None;
        let mut link = Link::Closed;
        let mut refusals = 0;
        let mut last_refresh: Option<Instant> = None;
        loop {
            publisher.wait_wanted();
            // Nothing is read from disk while no tile is placed.
            let view =
                shown.get_or_insert_with(|| load(&dir).map_or_else(LolView::unset, LolView::stale));
            publish(&publisher, view);
            while publisher.wanted() {
                let lock = read_lockfile();
                let changed = self.set_lockfile(lock.clone());
                let (seen, fresh) = match lock {
                    None => (Seen::Gone, None),
                    Some(lock) => {
                        let since = last_refresh.map(|at| at.elapsed());
                        if due(&link, refusals, since, changed) {
                            let (seen, fresh) = self.ask(&lock, &mut champions);
                            if matches!(seen, Seen::Answered | Seen::Refused(_)) {
                                last_refresh = Some(Instant::now());
                            }
                            (seen, fresh)
                        } else {
                            (Seen::Idle, None)
                        }
                    }
                };
                refusals = refusals_after(refusals, &seen);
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
            // The password is not kept while no tile wants the client.
            self.set_lockfile(None);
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
