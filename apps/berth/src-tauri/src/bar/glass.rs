//! The glass of a bar window: Windows' acrylic behind the strip under a glass surface,
//! with square corners, since the strip spans its screen's top edge (ADR 0004). Each
//! change DWM accepts is reported to the bar's view ([`BAR_GLASS_EVENT`]), whose strip
//! is see-through only while the acrylic is really behind it.
//!
//! Only puts the glass on and off; [`glass_change`] decides when.

use berth_core::settings::Surface;
use berth_shell::Corners;
use tauri::Emitter;

use super::panel::glass_change;
use super::{BarWindow, BARS};
use crate::{log, surface};

/// Sent to a bar window each time its acrylic goes on or off; the payload is a boolean.
pub const BAR_GLASS_EVENT: &str = "bar-glass";

impl BarWindow {
    /// Sets the surface the bar follows, then dresses it.
    pub(super) fn follow(&mut self, surface: Surface) {
        self.surface = surface;
        self.dress();
    }

    /// Puts the acrylic on or takes it off as the surface and the panel ask. Records and
    /// reports the change only once DWM accepted it, so that a refusal is tried again at
    /// the next sync and the view never shows a see-through strip over no acrylic.
    pub(super) fn dress(&mut self) {
        let Some(on) = glass_change(self.glass, self.surface, self.panel.is_some()) else {
            return;
        };
        let theme = surface::bench_theme();
        if !surface::wear(self.handle, on.then_some(Corners::Square), theme) {
            return;
        }
        self.glass = on;
        if let Err(e) = self.app.emit_to(self.label.as_str(), BAR_GLASS_EVENT, on) {
            log::line(&format!("bar: {e}"));
        }
    }
}

/// Whether bar window `label` wears the acrylic now; `false` for any other window.
/// Main thread only.
pub fn glass_of(label: &str) -> bool {
    BARS.with_borrow(|bars| {
        bars.windows
            .iter()
            .any(|bar| bar.label == label && bar.glass)
    })
}
