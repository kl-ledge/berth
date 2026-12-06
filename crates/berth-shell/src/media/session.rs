//! The followed session: its event handlers, what it plays, and the commands it takes.
//!
//! Every handler registered here is removed when its owner is dropped. Removing a handler
//! from a session whose player has closed fails; that failure is ignored, as the session and
//! its handlers are gone with the player.

use std::sync::mpsc::Sender;
use std::time::{SystemTime, UNIX_EPOCH};

use windows::core::RuntimeType;
use windows::Foundation::TypedEventHandler;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};

use super::art::{self, ArtSlot};
use super::{MediaAction, NowPlaying, Signal};

/// A handler that posts `signal` and returns at once; it runs on a WinRT thread-pool thread.
fn post<S: RuntimeType + 'static, A: RuntimeType + 'static>(
    events: &Sender<Signal>,
    signal: Signal,
) -> TypedEventHandler<S, A> {
    let events = events.clone();
    TypedEventHandler::new(move |_, _| {
        let _ = events.send(signal);
        Ok(())
    })
}

/// The manager's handlers: current session changed, sessions added or removed.
pub(super) struct ManagerEvents<'a> {
    manager: &'a Manager,
    current: Option<i64>,
    sessions: Option<i64>,
}

impl<'a> ManagerEvents<'a> {
    /// Registers both handlers; one that Windows refuses is left out and the poll covers it.
    pub(super) fn new(manager: &'a Manager, events: &Sender<Signal>) -> ManagerEvents<'a> {
        ManagerEvents {
            manager,
            current: manager
                .CurrentSessionChanged(&post(events, Signal::Changed))
                .ok(),
            sessions: manager.SessionsChanged(&post(events, Signal::Changed)).ok(),
        }
    }
}

impl Drop for ManagerEvents<'_> {
    fn drop(&mut self) {
        if let Some(token) = self.current {
            let _ = self.manager.RemoveCurrentSessionChanged(token);
        }
        if let Some(token) = self.sessions {
            let _ = self.manager.RemoveSessionsChanged(token);
        }
    }
}

/// The current session and its three handlers: properties, playback, timeline.
pub(super) struct Followed {
    session: Session,
    properties: Option<i64>,
    playback: Option<i64>,
    timeline: Option<i64>,
}

impl Followed {
    /// Registers the session's handlers; one that Windows refuses is left out and the poll
    /// covers it.
    pub(super) fn new(session: Session, events: &Sender<Signal>) -> Followed {
        Followed {
            properties: session
                .MediaPropertiesChanged(&post(events, Signal::Properties))
                .ok(),
            playback: session
                .PlaybackInfoChanged(&post(events, Signal::Changed))
                .ok(),
            timeline: session
                .TimelinePropertiesChanged(&post(events, Signal::Changed))
                .ok(),
            session,
        }
    }

    /// The followed session.
    pub(super) fn session(&self) -> &Session {
        &self.session
    }

    /// Reads what the session plays; `None` when it has no title or its player is gone.
    /// The cover is read again only when `art` asks for it.
    pub(super) fn read(&self, art: &mut ArtSlot, properties_changed: bool) -> Option<NowPlaying> {
        let s = &self.session;
        let props = s.TryGetMediaPropertiesAsync().ok()?.join().ok()?;
        let title = props.Title().map(|h| h.to_string()).unwrap_or_default();
        if title.trim().is_empty() {
            return None;
        }
        let artist = props.Artist().map(|h| h.to_string()).unwrap_or_default();
        let album = props
            .AlbumTitle()
            .map(|h| h.to_string())
            .unwrap_or_default();
        let playing = is_playing(s);
        if art.wants_read(&(title.clone(), artist.clone(), album), properties_changed) {
            art.settle(art::read_png(&props));
        }
        let (position_ms, duration_ms) = s
            .GetTimelineProperties()
            .and_then(|t| {
                Ok(timeline_ms(
                    t.StartTime()?.Duration,
                    t.EndTime()?.Duration,
                    t.Position()?.Duration,
                    t.LastUpdatedTime()?.UniversalTime,
                    now_ticks(),
                    playing,
                ))
            })
            .unwrap_or((0, 0));
        Some(NowPlaying {
            title,
            artist,
            playing,
            position_ms,
            duration_ms,
            art_png: art.png(),
        })
    }

    /// Sends `action` and waits for the player's answer, which is not needed: the new state
    /// arrives through the session's events.
    pub(super) fn command(&self, action: MediaAction) {
        let s = &self.session;
        let op = match action {
            MediaAction::Next => s.TrySkipNextAsync(),
            MediaAction::Previous => s.TrySkipPreviousAsync(),
            MediaAction::PlayPause => {
                // Some players offer only the separate play or pause, not the toggle.
                let toggle = s
                    .GetPlaybackInfo()
                    .and_then(|i| i.Controls())
                    .and_then(|c| c.IsPlayPauseToggleEnabled())
                    .unwrap_or(true);
                if toggle {
                    s.TryTogglePlayPauseAsync()
                } else if is_playing(s) {
                    s.TryPauseAsync()
                } else {
                    s.TryPlayAsync()
                }
            }
        };
        let _ = op.and_then(|op| op.join());
    }
}

impl Drop for Followed {
    fn drop(&mut self) {
        let s = &self.session;
        if let Some(token) = self.properties {
            let _ = s.RemoveMediaPropertiesChanged(token);
        }
        if let Some(token) = self.playback {
            let _ = s.RemovePlaybackInfoChanged(token);
        }
        if let Some(token) = self.timeline {
            let _ = s.RemoveTimelinePropertiesChanged(token);
        }
    }
}

fn is_playing(s: &Session) -> bool {
    s.GetPlaybackInfo()
        .and_then(|i| i.PlaybackStatus())
        .is_ok_and(|status| status == Status::Playing)
}

/// 100-ns ticks between 1601-01-01 (Windows `DateTime`) and 1970-01-01 (Unix epoch).
const UNIX_EPOCH_TICKS: i64 = 116_444_736_000_000_000;
const TICKS_PER_MS: i64 = 10_000;

/// The current time as a Windows `DateTime`: 100-ns ticks since 1601-01-01 UTC.
fn now_ticks() -> i64 {
    let since_unix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_nanos() / 100).unwrap_or(i64::MAX));
    UNIX_EPOCH_TICKS.saturating_add(since_unix)
}

/// Position and duration in milliseconds from a session's timeline, all in 100-ns ticks.
///
/// Players report the position as of `updated`, not of the read: while playing, the time
/// since then is added. The position stays within the track when its length is known.
fn timeline_ms(
    start: i64,
    end: i64,
    position: i64,
    updated: i64,
    now: i64,
    playing: bool,
) -> (u64, u64) {
    let duration = end.saturating_sub(start).max(0);
    let mut at = position.saturating_sub(start);
    if playing && updated > 0 && now > updated {
        at = at.saturating_add(now - updated);
    }
    if duration > 0 {
        at = at.min(duration);
    }
    let ms = |ticks: i64| u64::try_from(ticks.max(0) / TICKS_PER_MS).unwrap_or(0);
    (ms(at), ms(duration))
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: i64 = 10_000_000;

    #[test]
    fn paused_position_is_taken_as_is() {
        assert_eq!(
            timeline_ms(0, 200 * S, 30 * S, 1_000 * S, 1_090 * S, false),
            (30_000, 200_000)
        );
    }

    #[test]
    fn playing_position_moves_on_since_the_players_update() {
        assert_eq!(
            timeline_ms(0, 200 * S, 30 * S, 1_000 * S, 1_005 * S, true),
            (35_000, 200_000)
        );
    }

    #[test]
    fn position_counts_from_the_start_time_and_stops_at_the_end() {
        assert_eq!(
            timeline_ms(10 * S, 70 * S, 40 * S, 0, 0, false),
            (30_000, 60_000)
        );
        assert_eq!(
            timeline_ms(0, 60 * S, 50 * S, 1_000 * S, 1_100 * S, true),
            (60_000, 60_000)
        );
    }

    #[test]
    fn unknown_length_keeps_the_position_and_reports_zero() {
        assert_eq!(timeline_ms(0, 0, 12 * S, 0, 5 * S, true), (12_000, 0));
    }

    #[test]
    fn update_time_in_the_future_or_missing_adds_nothing() {
        assert_eq!(
            timeline_ms(0, 100 * S, 10 * S, 2_000 * S, 1_000 * S, true),
            (10_000, 100_000)
        );
        assert_eq!(
            timeline_ms(0, 100 * S, 10 * S, 0, 1_000 * S, true),
            (10_000, 100_000)
        );
    }

    #[test]
    fn negative_values_never_wrap() {
        assert_eq!(timeline_ms(50 * S, 10 * S, 0, 0, 0, false), (0, 0));
    }

    #[test]
    fn now_is_after_2026_in_windows_ticks() {
        // 2026-01-01T00:00:00Z as a Windows DateTime.
        assert!(now_ticks() > 134_116_992_000_000_000);
    }
}
