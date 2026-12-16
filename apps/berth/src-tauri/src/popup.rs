//! The glass of the popup windows: the context menu, the dock's preview panel, the bar's
//! panel window and the settings window (spec 2026-12-16 § 8, « toutes les fenêtres »).
//! Each wears the Surface setting's dress ([`surface::popup_dress`]) with DWM's round
//! corner, as the tiles do (ADR 0004), when it is created and at every sync, and tells its
//! view each time the glass goes on or off ([`POPUP_GLASS_EVENT`]): the card is see-through
//! only while the glass is really behind it. A refusal by Windows is tried again at the
//! next sync; an accent refused is replaced by the acrylic until the surface changes.
//!
//! It also runs the show and leave protocol of the popups (spec lot A § 2, the pure part
//! in [`motion`]): a popup asked to leave tells its view ([`POPUP_OUT_EVENT`]), which plays
//! its exit and answers `popup_out_done`; Rust hides it then, or at the latest
//! [`OUT_DEADLINE_MS`] after, and at once under the motion level `none`.
//!
//! The state is a thread-local that only the main thread reaches, like the docks'.

use std::cell::RefCell;
use std::collections::HashMap;

use std::time::Duration;

use berth_core::motion::OUT_DEADLINE_MS;
use berth_core::settings::Surface;
use berth_shell::Corners;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::surface::{self, popup_dress, Dress};
use crate::{log, windows};

pub mod motion;
use motion::{Leave, PopupMotion};

/// Sent to a popup window each time its glass goes on or off; the payload is a boolean.
pub const POPUP_GLASS_EVENT: &str = "popup-glass";

/// Sent to a popup's view when it is shown anew; the payload is a [`PopupShown`].
pub const POPUP_SHOWN_EVENT: &str = "berth://popup-shown";

/// Sent to a popup's view when it is asked to leave; the payload is the leave's token.
pub const POPUP_OUT_EVENT: &str = "berth://popup-out";

/// Where a popup's card grows from: the anchor, in physical pixels from the window's
/// top-left, clamped inside the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PopupShown {
    /// Pixels from the window's left edge.
    pub x: i32,
    /// Pixels from the window's top edge.
    pub y: i32,
}

/// What a popup window wears, and what Windows refused it.
#[derive(Debug, Clone, Copy)]
struct Worn {
    /// The surface it was last dressed for.
    surface: Surface,
    /// The dress on it now; `None` while bare.
    dress: Option<Dress>,
    /// Windows refused the accent for `surface`.
    accent_refused: bool,
}

thread_local! {
    /// The popups' dresses by window label; main thread only.
    static POPUPS: RefCell<HashMap<String, Worn>> = RefCell::new(HashMap::new());
    /// The popups' show and leave states; main thread only.
    static MOTION: RefCell<PopupMotion> = RefCell::new(PopupMotion::default());
}

/// Dresses the popup window `label` as `surface` asks, if it exists and does not wear it
/// already, and reports a change of its glass to its view. Main thread only.
pub fn follow(app: &AppHandle, label: &str, surface: Surface) {
    let Some(window) = app.get_webview_window(label) else {
        return;
    };
    let before = POPUPS.with_borrow(|popups| popups.get(label).copied());
    let (worn, refused) = match before {
        Some(w) => (w.dress, w.accent_refused && w.surface == surface),
        None => (None, false),
    };
    let wanted = popup_dress(surface, refused);
    if wanted == worn {
        // Already as asked; a bare window Tauri made is left as it is.
        if before.is_some() {
            POPUPS.with_borrow_mut(|popups| {
                popups.insert(
                    label.to_owned(),
                    Worn {
                        surface,
                        dress: worn,
                        accent_refused: refused,
                    },
                );
            });
        }
        return;
    }
    let handle = match windows::native_handle(&window) {
        Ok(handle) => handle,
        Err(e) => {
            log::line(&format!("popup {label}: {e}"));
            return;
        }
    };
    let theme = surface::theme(Some(window.clone()));
    // Windows refused what was asked: not recorded, so that the next sync tries again.
    let Some(now) = surface::dress(handle, wanted, Corners::Round, theme) else {
        return;
    };
    let accent_refused = refused || (wanted == Some(Dress::Accent) && now != wanted);
    POPUPS.with_borrow_mut(|popups| {
        popups.insert(
            label.to_owned(),
            Worn {
                surface,
                dress: now,
                accent_refused,
            },
        );
    });
    if now.is_some() != worn.is_some() {
        if let Err(e) = app.emit_to(label, POPUP_GLASS_EVENT, now.is_some()) {
            log::line(&format!("popup {label}: {e}"));
        }
    }
}

/// Dresses again, in the theme now in force, the popup windows wearing glass, after the
/// Theme setting changed. Main thread only.
pub fn redress(app: &AppHandle) {
    let worn: Vec<(String, Dress)> = POPUPS.with_borrow(|popups| {
        popups
            .iter()
            .filter_map(|(label, w)| Some((label.clone(), w.dress?)))
            .collect()
    });
    for (label, dress) in worn {
        let Some(window) = app.get_webview_window(&label) else {
            continue;
        };
        let Ok(handle) = windows::native_handle(&window) else {
            continue;
        };
        let theme = surface::theme(Some(window));
        surface::dress(handle, Some(dress), Corners::Round, theme);
    }
}

/// Whether Windows' glass is behind the popup window `label` now. Main thread only.
pub fn glass_on(label: &str) -> bool {
    POPUPS.with_borrow(|popups| popups.get(label).is_some_and(|w| w.dress.is_some()))
}

/// Forgets the popup window `label`, which was destroyed: the next one starts bare, and
/// its first show is announced to its view. Main thread only.
pub fn forget(label: &str) {
    POPUPS.with_borrow_mut(|popups| {
        popups.remove(label);
    });
    MOTION.with_borrow_mut(|m| m.hidden(label));
}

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
    /// `berth_shell::hide` (no activation): the preview, never focused, must not move it.
    NoActivate,
}

/// How the popup `label` is hidden: without activation for the preview only.
fn hide_kind(label: &str) -> HideKind {
    if label == crate::preview::LABEL {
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

/// Whether the popup `label` is leaving now. Main thread only.
pub fn leaving(label: &str) -> bool {
    MOTION.with_borrow(|m| m.leaving(label))
}

/// The windows dressed here: the menu, the preview, the bar's panel and the settings.
const LABELS: [&str; 4] = [
    crate::menu::LABEL,
    crate::preview::LABEL,
    crate::panel::LABEL,
    crate::windows::SETTINGS_LABEL,
];

/// Dresses the menu, the preview, the bar's panel and the settings windows, those that
/// exist, as `surface` asks. Main thread only.
pub fn follow_all(app: &AppHandle, surface: Surface) {
    for label in LABELS {
        follow(app, label, surface);
    }
}

/// The surface the « Transparence » slider gives now. Reads the core's lock, so never call
/// it holding that lock.
pub fn current_surface(app: &AppHandle) -> Surface {
    app.state::<crate::app::Shared>()
        .lock()
        .settings()
        .surface()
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
    fn the_focusable_popups_hide_as_windows_and_the_preview_without_activation() {
        assert_eq!(hide_kind(crate::menu::LABEL), HideKind::Window);
        assert_eq!(hide_kind(crate::panel::LABEL), HideKind::Window);
        assert_eq!(hide_kind(crate::preview::LABEL), HideKind::NoActivate);
    }

    #[test]
    fn a_forgotten_popup_is_announced_again() {
        const L: &str = "forgotten";
        MOTION.with_borrow_mut(|m| m.show(L, Some(1)));
        forget(L);
        assert!(MOTION.with_borrow_mut(|m| m.show(L, Some(1))));
    }

    #[test]
    fn the_settings_window_wears_the_popups_glass() {
        assert!(LABELS.contains(&crate::windows::SETTINGS_LABEL));
        for label in [
            crate::menu::LABEL,
            crate::preview::LABEL,
            crate::panel::LABEL,
        ] {
            assert!(LABELS.contains(&label), "{label}");
        }
    }
}
