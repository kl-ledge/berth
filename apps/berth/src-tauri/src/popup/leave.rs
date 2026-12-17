//! The show and leave protocol of the popups (spec lot A § 2), the pure part being in
//! [`super::motion`]: a popup shown anew is told where to grow from ([`shown`]); one
//! asked to leave plays its exit and is hidden at its view's answer or at the deadline
//! ([`leave`], [`out_done`]). Main thread only, like the state in [`super`].

use std::time::Duration;

use berth_core::motion::OUT_DEADLINE_MS;
use tauri::{AppHandle, Emitter, Manager};

use super::motion::Leave;
use super::{PopupShown, MOTION, POPUP_OUT_EVENT, POPUP_SHOWN_EVENT};
use crate::{log, windows};

/// The anchor `(x, y)` (screen pixels) seen from the origin of `window` `(x, y, w, h)`,
/// clamped inside it.
fn anchor_in(anchor: (i32, i32), window: (i32, i32, i32, i32)) -> (i32, i32) {
    let (x, y, w, h) = window;
    (
        (anchor.0 - x).clamp(0, w.max(0)),
        (anchor.1 - y).clamp(0, h.max(0)),
    )
}

/// Records that the popup `label` is shown, at `window` `(x, y, w, h)`, with `key` naming
/// what it shows, and tells its view where to grow from `anchor` (screen pixels) unless
/// it already shows that. A leave in progress is cancelled. Main thread only.
pub fn shown(
    app: &AppHandle,
    label: &str,
    key: Option<u32>,
    anchor: (i32, i32),
    window: (i32, i32, i32, i32),
) {
    if !MOTION.with_borrow_mut(|m| m.show(label, key)) {
        return;
    }
    let (x, y) = anchor_in(anchor, window);
    if let Err(e) = app.emit_to(label, POPUP_SHOWN_EVENT, PopupShown { x, y }) {
        log::line(&format!("popup {label}: {e}"));
    }
}

/// How a popup window is hidden, as it was before the leave protocol.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HideKind {
    /// Tauri's `hide` (`SW_HIDE`): when the popup was active, Windows activates another
    /// window, which the menu and the panel rely on when they name none to give the
    /// foreground to (« Windows picks one »).
    Window,
    /// `berth_shell::hide` (no activation): the preview and the status bubble, never
    /// focused, must not move it.
    NoActivate,
}

/// How the popup `label` is hidden: without activation for the preview and the status
/// bubble only.
fn hide_kind(label: &str) -> HideKind {
    if label == crate::preview::LABEL || label == crate::status_tip::LABEL {
        HideKind::NoActivate
    } else {
        HideKind::Window
    }
}

/// Hides the popup `label` ([`hide_kind`]) and forgets its motion state. Main thread only.
fn hide(app: &AppHandle, label: &str) {
    MOTION.with_borrow_mut(|m| m.hidden(label));
    let Some(window) = app.get_webview_window(label) else {
        return;
    };
    match hide_kind(label) {
        HideKind::Window => {
            if let Err(e) = window.hide() {
                log::line(&format!("popup {label}: {e}"));
            }
        }
        HideKind::NoActivate => match windows::native_handle(&window) {
            Ok(handle) => berth_shell::hide(handle),
            Err(e) => log::line(&format!("popup {label}: {e}")),
        },
    }
}

/// Takes the popup `label` off: at once, or, when it is shown and the motion level moves,
/// by asking its view to play its exit and hiding it at the view's answer or after
/// [`OUT_DEADLINE_MS`], whichever comes first. Main thread only.
///
/// It reads the motion level ([`crate::motion::level`]), which takes the core's lock: never
/// call it while holding that lock.
pub fn leave(app: &AppHandle, label: &str) {
    // Read before the state is borrowed: the level takes the core's lock.
    let level = crate::motion::level(app);
    match MOTION.with_borrow_mut(|m| m.leave(label, level)) {
        None => {}
        Some(Leave::HideNow) => hide(app, label),
        Some(Leave::Animate(token)) => {
            if let Err(e) = app.emit_to(label, POPUP_OUT_EVENT, token) {
                log::line(&format!("popup {label}: {e}"));
            }
            let app = app.clone();
            let label = label.to_owned();
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(Duration::from_millis(OUT_DEADLINE_MS.into())).await;
                windows::later(&app, "popup", move |app| out_done(app, &label, token));
            });
        }
    }
}

/// The view of `label` finished the exit of leave `token`, or the deadline came: hides the
/// popup if that leave is still the current one. Main thread only.
pub fn out_done(app: &AppHandle, label: &str, token: u32) {
    if MOTION.with_borrow_mut(|m| m.finish(label, token)) {
        hide(app, label);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_anchor_is_inside_the_window() {
        assert_eq!(anchor_in((150, 40), (100, 30, 200, 100)), (50, 10));
        assert_eq!(anchor_in((50, 40), (100, 30, 200, 100)), (0, 10));
        assert_eq!(anchor_in((150, 500), (100, 30, 200, 100)), (50, 100));
    }

    #[test]
    fn the_focusable_popups_hide_as_windows_and_the_others_without_activation() {
        assert_eq!(hide_kind(crate::menu::LABEL), HideKind::Window);
        assert_eq!(hide_kind(crate::panel::LABEL), HideKind::Window);
        assert_eq!(hide_kind(crate::preview::LABEL), HideKind::NoActivate);
        assert_eq!(hide_kind(crate::status_tip::LABEL), HideKind::NoActivate);
    }
}
