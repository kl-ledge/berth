//! The glass of a bar window: the surface's dress behind the strip ([`surface::dress_of`]:
//! the dock's accent blur above 0 on the « Transparence » slider, DWM's acrylic only once
//! Windows refused it), with square
//! corners, since the strip spans its screen's top edge (ADR 0004). Each change Windows
//! accepts is reported to the bar's view ([`BAR_GLASS_EVENT`]), whose strip is
//! see-through only while the glass is really behind it.
//!
//! Only puts the glass on and off; [`dress_change`] decides when.

use berth_core::settings::Surface;
use berth_shell::Corners;
use tauri::Emitter;

use super::panel::dress_change;
use super::{BarWindow, BARS};
use crate::surface::Dress;
use crate::{log, surface};

/// Sent to a bar window each time its glass goes on or off; the payload is a boolean.
pub const BAR_GLASS_EVENT: &str = "bar-glass";

impl BarWindow {
    /// Sets the surface the bar follows, then dresses it.
    /// A new surface tries the accent again if Windows refused it before.
    pub(super) fn follow(&mut self, surface: Surface) {
        if surface != self.surface {
            self.accent_refused = false;
        }
        self.surface = surface;
        self.dress();
    }

    /// Dresses the glass it wears again in the forced theme, after the Theme setting
    /// changed; a bare bar is left as it is.
    pub(super) fn redress(&mut self) {
        let Some(worn) = self.glass else {
            return;
        };
        let theme = surface::forced_theme();
        if let Some(Some(now)) = surface::dress(self.handle, Some(worn), Corners::Square, theme) {
            self.glass = Some(now);
        }
    }

    /// Puts the glass on, changes it or takes it off as the surface asks.
    /// Records the change only once Windows accepted it, so that a refusal is tried again
    /// at the next sync, and reports it when the glass goes on or off, so that the view
    /// never shows a see-through strip over no glass.
    pub(super) fn dress(&mut self) {
        let Some(wanted) = dress_change(self.glass, self.surface, self.accent_refused) else {
            return;
        };
        let theme = surface::forced_theme();
        let Some(worn) = surface::dress(self.handle, wanted, Corners::Square, theme) else {
            return;
        };
        if wanted == Some(Dress::Accent) && worn != wanted {
            self.accent_refused = true;
        }
        let was_on = self.glass.is_some();
        self.glass = worn;
        let on = worn.is_some();
        if on == was_on {
            return;
        }
        if let Err(e) = self.app.emit_to(self.label.as_str(), BAR_GLASS_EVENT, on) {
            log::line(&format!("bar: {e}"));
        }
    }
}

/// Whether bar window `label` wears glass now; `false` for any other window.
/// Main thread only.
pub fn glass_of(label: &str) -> bool {
    BARS.with_borrow(|bars| {
        bars.windows
            .iter()
            .any(|bar| bar.label == label && bar.glass.is_some())
    })
}
