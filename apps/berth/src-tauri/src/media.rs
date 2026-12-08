//! The bridge from the system media session to the core, the cover and the transport
//! commands.
//!
//! [`start`] runs berth-shell's [`MediaWatcher`]; what it reports arrives on the watcher
//! thread, where [`Covers`] turns it into a [`MediaState`]. Every state is stored in the
//! core, so a window opened later reads a fresh position; the snapshot carries only the
//! cover's id, and views fetch the cover with [`art()`] once per id. When to publish is
//! [`Throttle`]'s call; a seek held back by its one-second window is published by a task that
//! sleeps until the window ends.
//!
//! Lock rule: the bridge lock and the core lock are never nested, the core lock is taken
//! only to store the state, never across a WinRT call or a sleep, and publishing is posted
//! to the main thread.

mod art;
mod throttle;

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use berth_core::media::MediaState;
use berth_shell::{MediaAction, MediaWatcher, NowPlaying};
use serde::Deserialize;
use tauri::{AppHandle, Manager};

use self::art::Covers;
use self::throttle::{Decision, Throttle};
use crate::app::{sync_and_publish_later, Shared};
use crate::log;

/// A transport command as the view sends it: `"playPause"`, `"next"` or `"previous"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MediaCommand {
    /// Pause when playing, play otherwise.
    PlayPause,
    /// Next track.
    Next,
    /// Previous track.
    Previous,
}

impl From<MediaCommand> for MediaAction {
    fn from(command: MediaCommand) -> MediaAction {
        match command {
            MediaCommand::PlayPause => MediaAction::PlayPause,
            MediaCommand::Next => MediaAction::Next,
            MediaCommand::Previous => MediaAction::Previous,
        }
    }
}

/// The covers and the publishing throttle, between two reports of the watcher.
#[derive(Default)]
struct Bridge {
    covers: Covers,
    throttle: Throttle,
}

/// The app's one [`Bridge`], shared by the watcher thread, the trailing publications and
/// the `media_art` command.
struct MediaBridge(Mutex<Bridge>);

impl MediaBridge {
    fn lock(&self) -> MutexGuard<'_, Bridge> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Starts the watcher and keeps it for the life of the app. When Windows refuses the
/// media session the music tiles say nothing plays, and the cause is logged.
pub fn start(app: &AppHandle) {
    app.manage(MediaBridge(Mutex::new(Bridge::default())));
    let handle = app.clone();
    match MediaWatcher::spawn(move |now| on_change(&handle, now)) {
        Ok(watcher) => {
            app.manage(watcher);
        }
        Err(e) => log::line(&format!("media: watcher not started: {e}")),
    }
}

/// The cover with id `id` as a `data:` URL, while it is the current one.
pub fn art(app: &AppHandle, id: &str) -> Option<String> {
    app.try_state::<MediaBridge>()?.lock().covers.art(id)
}

/// Runs on the watcher thread for each change it reports.
fn on_change(app: &AppHandle, now: Option<NowPlaying>) {
    let shared = app.state::<MediaBridge>();
    let (state, decision) = {
        let mut bridge = shared.lock();
        let state: Option<MediaState> = now.map(|now| bridge.covers.state_of(now));
        let decision = bridge.throttle.report(state.clone(), Instant::now());
        (state, decision)
    };
    app.state::<Shared>().lock().set_media(state);
    match decision {
        Decision::Publish => sync_and_publish_later(app),
        Decision::Later(wait) => publish_after(app.clone(), wait),
        Decision::Skip => {}
    }
}

/// Publishes the latest state once the window ends, if it is still worth it. The core
/// already holds that state; only the bridge decides, and no lock is held while waiting.
fn publish_after(app: AppHandle, wait: Duration) {
    tauri::async_runtime::spawn(async move {
        let mut wait = wait;
        loop {
            tokio::time::sleep(wait).await;
            let decision = app
                .state::<MediaBridge>()
                .lock()
                .throttle
                .trailing(Instant::now());
            match decision {
                Decision::Publish => return sync_and_publish_later(&app),
                Decision::Later(more) => wait = more,
                Decision::Skip => return,
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_are_the_three_camel_case_names() {
        let parse = |s: &str| serde_json::from_str::<MediaCommand>(s).ok();
        assert_eq!(parse(r#""playPause""#), Some(MediaCommand::PlayPause));
        assert_eq!(parse(r#""next""#), Some(MediaCommand::Next));
        assert_eq!(parse(r#""previous""#), Some(MediaCommand::Previous));
        assert_eq!(parse(r#""play_pause""#), None);
        assert_eq!(parse(r#""stop""#), None);
        assert_eq!(
            MediaAction::from(MediaCommand::PlayPause),
            MediaAction::PlayPause
        );
        assert_eq!(MediaAction::from(MediaCommand::Next), MediaAction::Next);
        assert_eq!(
            MediaAction::from(MediaCommand::Previous),
            MediaAction::Previous
        );
    }
}
