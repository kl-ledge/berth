//! The tray list held open under an application's menu, and its end.
//!
//! A right click from the open tray list opens the application's menu over the list, and
//! the view keeps the list through that loss of the keyboard. When the menu ends, Windows
//! gives the foreground to another window, never back to the bar, so the view would keep a
//! list it has no keyboard for. Here the hold ends: the bar takes the foreground back when
//! Windows allows it, else its panel folds and the view is told to close its menu.
//!
//! [`MenuHold`] remembers which process the click went to; [`outcome`] is the pure rule.

use std::sync::{Mutex, PoisonError};

use berth_shell::WindowHandle;
use tauri::{AppHandle, Emitter, Manager};

use super::{later, BARS};

/// Event sent to a bar whose panel was folded from Rust: its view closes its menu.
pub const PANEL_FOLDED_EVENT: &str = "bar-panel-folded";

/// What the event listener saw while a hold may be on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seen {
    /// Another process's popup menu closed.
    MenuEnded,
    /// A window came to the foreground: one of Berth's, or one of process `pid`.
    Foreground {
        /// The window is Berth's.
        own: bool,
        /// Its process; `None` when the window is already gone.
        pid: Option<u32>,
    },
}

/// What becomes of a hold after something was seen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// The application's menu may still be open: keep the hold.
    Keep,
    /// Berth has the keyboard again: the hold is over and nothing is left to do.
    Release,
    /// The menu ended elsewhere: give the bar the keyboard back or fold its panel.
    End,
}

/// The rule for a hold on process `holder`. The application brings its own window to the
/// front to show its menu, which keeps the hold; its menu closing, or any other
/// application coming to the front, ends it.
pub fn outcome(holder: u32, seen: Seen) -> Outcome {
    match seen {
        Seen::MenuEnded => Outcome::End,
        Seen::Foreground { own: true, .. } => Outcome::Release,
        Seen::Foreground { pid, .. } if pid == Some(holder) => Outcome::Keep,
        Seen::Foreground { .. } => Outcome::End,
    }
}

/// The process a right click from the tray went to, while its menu may be open.
#[derive(Default)]
pub struct MenuHold(Mutex<Option<u32>>);

/// Remembers that a right click went to the icon of `window`. Call it before the click
/// is sent: the application's window comes to the front right after.
pub fn begin(app: &AppHandle, window: WindowHandle) {
    let Some(state) = app.try_state::<MenuHold>() else {
        return;
    };
    *state.0.lock().unwrap_or_else(PoisonError::into_inner) = berth_shell::window_process(window);
}

/// Applies what the event listener saw to the hold, if one is on.
pub fn seen(app: &AppHandle, seen: Seen) {
    let Some(state) = app.try_state::<MenuHold>() else {
        return;
    };
    let ended = {
        let mut holder = state.0.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(pid) = *holder else {
            return;
        };
        match outcome(pid, seen) {
            Outcome::Keep => return,
            Outcome::Release => {
                *holder = None;
                false
            }
            Outcome::End => {
                *holder = None;
                true
            }
        }
    };
    if ended {
        later(app, reclaim);
    }
}

/// Every bar with an open panel but without the foreground takes it back, or folds its
/// panel and tells its view. Main thread only.
fn reclaim(app: &AppHandle) {
    let folded: Vec<String> = BARS.with_borrow_mut(|bars| {
        bars.windows
            .iter_mut()
            .filter(|bar| bar.panel.is_some())
            .filter(|bar| berth_shell::foreground_window() != Some(bar.handle))
            .filter(|bar| !berth_shell::give_foreground(bar.handle))
            .filter_map(|bar| bar.fold().map(|_| bar.label.clone()))
            .collect()
    });
    for label in folded {
        crate::log::line(&format!("bar: {label} folded its panel after a tray menu"));
        if let Err(e) = app.emit_to(label.as_str(), PANEL_FOLDED_EVENT, ()) {
            crate::log::line(&format!("bar: {e}"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const APP: u32 = 40;

    #[test]
    fn the_application_bringing_its_menu_forward_keeps_the_hold() {
        let seen = Seen::Foreground {
            own: false,
            pid: Some(APP),
        };
        assert_eq!(outcome(APP, seen), Outcome::Keep);
    }

    #[test]
    fn its_menu_closing_or_another_application_ends_the_hold() {
        assert_eq!(outcome(APP, Seen::MenuEnded), Outcome::End);
        for pid in [Some(41), None] {
            let seen = Seen::Foreground { own: false, pid };
            assert_eq!(outcome(APP, seen), Outcome::End, "{pid:?}");
        }
    }

    #[test]
    fn berth_in_front_again_releases_the_hold() {
        let seen = Seen::Foreground {
            own: true,
            pid: Some(std::process::id()),
        };
        assert_eq!(outcome(APP, seen), Outcome::Release);
    }
}
