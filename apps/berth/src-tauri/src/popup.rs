//! The glass of the popup windows: the context menu, the dock's preview panel, the bar's
//! panel window, the status bubble, the widget gallery, the size pill, the settings window
//! and the « Quoi de neuf » window (spec 2026-12-16 § 8, « toutes les fenêtres »).
//! Each wears the Surface setting's dress ([`surface::popup_dress`]) with DWM's round
//! corner, as the tiles do (ADR 0004), when it is created and at every sync, and tells its
//! view each time the glass goes on or off ([`POPUP_GLASS_EVENT`]): the card is see-through
//! only while the glass is really behind it. A refusal by Windows is tried again at the
//! next sync; an accent refused is replaced by the acrylic until the surface changes.
//!
//! It also runs the show and leave protocol of the popups (spec lot A § 2, the pure part
//! in [`motion`], the calls in `popup/leave.rs`): a popup asked to leave tells its view
//! ([`POPUP_OUT_EVENT`]), which plays its exit and answers `popup_out_done`; Rust hides
//! it then, or at the latest [`berth_core::motion::OUT_DEADLINE_MS`] after, and at once
//! under the motion level `none`.
//!
//! The state is a thread-local that only the main thread reaches, like the docks'.

use std::cell::RefCell;
use std::collections::HashMap;

use berth_core::settings::Surface;
use berth_shell::Corners;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::surface::{self, popup_dress, Dress};
use crate::{log, windows};

mod leave;
pub mod motion;
pub use leave::{leave, out_done, shown};
use motion::PopupMotion;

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

/// Whether the popup `label` is leaving now. Main thread only.
pub fn leaving(label: &str) -> bool {
    MOTION.with_borrow(|m| m.leaving(label))
}

/// The windows dressed here: the menu, the preview, the bar's panel, the status bubble,
/// the settings, the « Quoi de neuf » window, the widget gallery and the size pill.
const LABELS: [&str; 8] = [
    crate::menu::LABEL,
    crate::gallery::LABEL,
    crate::pill::LABEL,
    crate::preview::LABEL,
    crate::panel::LABEL,
    crate::status_tip::LABEL,
    crate::windows::SETTINGS_LABEL,
    crate::windows::WHATS_NEW_LABEL,
];

/// Dresses the menu, the preview, the bar's panel, the status bubble, the settings, the
/// « Quoi de neuf », the gallery and the size pill windows, those that exist, as `surface`
/// asks. Main thread only.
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
    fn a_forgotten_popup_is_announced_again() {
        const L: &str = "forgotten";
        MOTION.with_borrow_mut(|m| m.show(L, Some(1)));
        forget(L);
        assert!(MOTION.with_borrow_mut(|m| m.show(L, Some(1))));
    }

    #[test]
    fn the_settings_window_wears_the_popups_glass() {
        assert!(LABELS.contains(&crate::windows::SETTINGS_LABEL));
        assert!(LABELS.contains(&crate::windows::WHATS_NEW_LABEL));
        for label in [
            crate::menu::LABEL,
            crate::preview::LABEL,
            crate::panel::LABEL,
            crate::status_tip::LABEL,
            crate::gallery::LABEL,
            crate::pill::LABEL,
        ] {
            assert!(LABELS.contains(&label), "{label}");
        }
    }
}
