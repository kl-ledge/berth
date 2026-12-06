//! Now playing, read from Windows' system media session (GSMTC), and its transport commands.
//!
//! It follows Windows' current session, the one the system media flyout shows, and reports
//! `None` when there is none or when it has no title. It does not choose among several
//! sessions and keeps no state across runs.
//!
//! Threading: one thread, `berth-media`, joins the process MTA and owns the session manager.
//! WinRT raises the manager's and the session's events on its own thread pool; each handler
//! only posts a [`Signal`] on a channel and returns. The watcher thread waits for a signal, or
//! [`POLL`] at most, lets a burst settle, then reads the current session and calls `on_change`
//! itself, on that thread, when what it reads differs from what it reported last. Commands
//! sent with [`MediaWatcher::send`] go through the same channel, so a session is only ever
//! used from the watcher thread.

mod art;
mod session;

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use windows::core::{Error, IUnknown, Interface, Result};
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionManager as Manager,
};
use windows::Win32::Foundation::E_FAIL;
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};

use self::art::ArtSlot;
use self::session::{Followed, ManagerEvents};

/// Longest wait between two reads: a player that sends no notice is still followed, and a
/// position update the app skipped is sent again.
const POLL: Duration = Duration::from_secs(2);
/// Players change title, artist, cover and state in bursts: one read after the burst.
const SETTLE: Duration = Duration::from_millis(80);

/// What the current media session plays.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NowPlaying {
    /// Track title, never empty.
    pub title: String,
    /// Track artist; empty when the player gives none.
    pub artist: String,
    /// Whether playback is running.
    pub playing: bool,
    /// Position at the moment of the read, in milliseconds, within `0..=duration_ms` when
    /// the duration is known.
    pub position_ms: u64,
    /// Track length in milliseconds; 0 when the player does not say.
    pub duration_ms: u64,
    /// Cover art as PNG, at most [`ART_MAX_PX`] pixels on its longer side.
    pub art_png: Option<Vec<u8>>,
}

/// The longest side of [`NowPlaying::art_png`], in pixels: the large tile's 176 px cover at 200 %.
pub const ART_MAX_PX: u32 = 352;

/// A transport command for the current session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaAction {
    /// Pause when playing, play otherwise.
    PlayPause,
    /// Next track.
    Next,
    /// Previous track (players often restart the current one first).
    Previous,
}

/// What wakes the watcher thread.
#[derive(Debug, Clone, Copy)]
enum Signal {
    /// The current session, the session list, the playback state or the timeline changed.
    Changed,
    /// The current track's properties changed: its cover may have too.
    Properties,
    /// A command to pass on to the current session.
    Command(MediaAction),
    /// The watcher is dropped.
    Stop,
}

/// Running media watcher; it stops, removing every event handler it registered, when dropped.
pub struct MediaWatcher {
    signals: Sender<Signal>,
    thread: Option<JoinHandle<()>>,
}

impl MediaWatcher {
    /// Starts the watcher thread; `on_change` runs on that thread, once at start and then on
    /// every change of what plays (`None`: nothing).
    ///
    /// Do not drop the watcher from inside `on_change`: `Drop` joins the watcher thread,
    /// which would then wait for itself.
    ///
    /// # Errors
    /// Fails when the thread cannot start or Windows refuses the session manager.
    pub fn spawn(on_change: impl Fn(Option<NowPlaying>) + Send + 'static) -> Result<MediaWatcher> {
        let (signals, received) = mpsc::channel();
        let (ready, started) = mpsc::channel();
        let events = signals.clone();
        let thread = thread::Builder::new()
            .name("berth-media".into())
            .spawn(move || run(&received, &events, &on_change, &ready))?;
        match started.recv() {
            Ok(Ok(())) => Ok(MediaWatcher {
                signals,
                thread: Some(thread),
            }),
            Ok(Err(error)) => {
                let _ = thread.join();
                Err(error)
            }
            Err(_) => {
                let _ = thread.join();
                Err(Error::new(E_FAIL, "media watcher thread ended early"))
            }
        }
    }

    /// Passes `action` to the current session, if any, without waiting for it.
    pub fn send(&self, action: MediaAction) {
        let _ = self.signals.send(Signal::Command(action));
    }
}

impl Drop for MediaWatcher {
    fn drop(&mut self) {
        let _ = self.signals.send(Signal::Stop);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Body of the watcher thread.
fn run(
    received: &Receiver<Signal>,
    events: &Sender<Signal>,
    on_change: &dyn Fn(Option<NowPlaying>),
    ready: &Sender<Result<()>>,
) {
    // WinRT objects used from a thread need COM on it; the MTA lets their events arrive on
    // the thread pool without a message loop here.
    // SAFETY: called once on this thread, balanced by CoUninitialize below when it succeeded.
    let com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
    let manager = Manager::RequestAsync().and_then(|op| op.join());
    match manager {
        Ok(manager) => {
            let _ = ready.send(Ok(()));
            watch(&manager, received, events, on_change);
        }
        Err(error) => {
            let _ = ready.send(Err(error));
        }
    }
    if com {
        // SAFETY: every WinRT object of this thread was dropped with `watch` and `manager`.
        unsafe { CoUninitialize() };
    }
}

/// Follows the current session until [`Signal::Stop`]; every handler is removed on return.
fn watch(
    manager: &Manager,
    received: &Receiver<Signal>,
    events: &Sender<Signal>,
    on_change: &dyn Fn(Option<NowPlaying>),
) {
    let _manager_events = ManagerEvents::new(manager, events);
    let mut followed: Option<Followed> = None;
    let mut art = ArtSlot::default();
    let mut last: Option<Option<NowPlaying>> = None;
    let mut properties = true;
    loop {
        let current = manager.GetCurrentSession().ok();
        if !same_session(followed.as_ref().map(Followed::session), current.as_ref()) {
            followed = current.map(|session| Followed::new(session, events));
            properties = true;
        }
        let now = followed.as_ref().and_then(|f| f.read(&mut art, properties));
        if last.as_ref() != Some(&now) {
            on_change(now.clone());
            last = Some(now);
        }
        properties = false;
        let Some(batch) = next_batch(received) else {
            return;
        };
        for signal in batch {
            match signal {
                Signal::Changed => {}
                Signal::Properties => properties = true,
                Signal::Command(action) => {
                    if let Some(f) = &followed {
                        f.command(action);
                    }
                }
                Signal::Stop => return,
            }
        }
    }
}

/// Waits up to [`POLL`] for a signal, then gathers what follows within [`SETTLE`]. An empty
/// batch is a poll; `None` means the channel is gone.
fn next_batch(received: &Receiver<Signal>) -> Option<Vec<Signal>> {
    let first = match received.recv_timeout(POLL) {
        Ok(signal) => signal,
        Err(RecvTimeoutError::Timeout) => return Some(Vec::new()),
        Err(RecvTimeoutError::Disconnected) => return None,
    };
    let mut batch = vec![first];
    let end = Instant::now() + SETTLE;
    while let Some(left) = end.checked_duration_since(Instant::now()) {
        match received.recv_timeout(left) {
            Ok(signal) => batch.push(signal),
            Err(_) => break,
        }
    }
    Some(batch)
}

/// Whether two sessions are the same object, compared by COM identity: several tabs of one
/// browser share an app id but are distinct sessions.
fn same_session(a: Option<&Session>, b: Option<&Session>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => matches!(
            (a.cast::<IUnknown>(), b.cast::<IUnknown>()),
            (Ok(x), Ok(y)) if x == y
        ),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reads this machine's media session without sending it anything.
    #[test]
    fn watcher_reports_once_at_start_and_stops_when_dropped() {
        let (reports, reported) = mpsc::channel();
        let watcher = MediaWatcher::spawn(move |now| {
            let _ = reports.send(now.is_some());
        })
        .unwrap();
        assert!(reported.recv_timeout(Duration::from_secs(10)).is_ok());
        drop(watcher);
        // The callback, and the sender it holds, went with the thread.
        assert!(matches!(
            reported.recv_timeout(Duration::from_secs(5)),
            Err(RecvTimeoutError::Disconnected)
        ));
    }
}
