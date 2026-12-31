//! Top bar intents and placement on the core.
//!
//! These intents never touch the layout lock: it guards widgets only.

use crate::appearance::accent::Rgb;
use crate::bar::{
    bar_rect, BarPanelView, Brightness, MonitorBrightness, Observation, StatusView, TrayIcon,
    TrayKey,
};
use crate::layout::{MonitorId, Rect, WidgetKind};
use crate::settings::{bar_widgets, BAR_PCT_MAX, BAR_PCT_MIN};
use crate::snapshot::ActiveApp;

use super::Core;

/// Where the bar goes on one monitor and whether it is shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BarPlacement {
    /// The monitor the bar belongs to.
    pub monitor: MonitorId,
    /// The bar's rectangle in physical pixels.
    pub rect: Rect,
    /// False while a fullscreen window covers the monitor and the setting
    /// asks the bar to step aside.
    pub visible: bool,
}

impl Core {
    /// Returns one bar per monitor, in monitor order.
    pub fn bar_layout(&self) -> Vec<BarPlacement> {
        self.monitors
            .iter()
            .map(|m| BarPlacement {
                monitor: m.id.clone(),
                rect: bar_rect(m, self.settings.bar_pct),
                visible: !(self.settings.fullscreen_hides_bar
                    && self.fullscreen.is_fullscreen(&m.id)),
            })
            .collect()
    }

    /// Sets the bar scale: rounded to the nearest step of 5 (half up), then
    /// clamped to the allowed range.
    pub fn set_bar_pct(&mut self, pct: u16) {
        let snapped = pct.saturating_add(2) / 5 * 5;
        self.settings.bar_pct = snapped.clamp(BAR_PCT_MIN, BAR_PCT_MAX);
    }

    /// Sets the widgets shown in the middle of the bar, in bar order. Invalid names and
    /// repeats are dropped (see [`bar_widgets`]). The layout lock does not apply: a bar
    /// widget is not a tile.
    pub fn set_bar_widgets(&mut self, kinds: Vec<WidgetKind>) {
        self.settings.bar_widgets = bar_widgets(kinds);
        self.follow_bar_views();
    }

    /// Chooses whether a fullscreen window hides the bar on its monitor.
    pub fn set_fullscreen_hides_bar(&mut self, on: bool) {
        self.settings.fullscreen_hides_bar = on;
    }

    /// Records what the shell saw of a window, and where the window in front is
    /// maximized.
    pub fn observe_window(&mut self, obs: Observation) {
        self.maximized_on = obs.maximized_on.clone();
        self.fullscreen.observe(obs);
    }

    /// Stores the application in front; `None` means the desktop.
    pub fn set_active_app(&mut self, app: Option<ActiveApp>) {
        self.active_app = app;
    }

    /// Records the open bar panel; `None` once it closed.
    pub fn set_bar_panel(&mut self, panel: Option<BarPanelView>) {
        self.bar_panel = panel;
    }

    /// Replaces the icons present in the notification area.
    pub fn set_tray(&mut self, icons: Vec<TrayIcon>) {
        self.tray = icons;
    }

    /// Pins an icon to the bar (appended last when not already pinned) or
    /// moves it back to the overflow.
    pub fn pin_tray(&mut self, key: &TrayKey, pinned: bool) {
        let list = &mut self.settings.tray_pinned;
        if pinned {
            if !list.contains(key) {
                list.push(key.clone());
            }
        } else {
            list.retain(|k| k != key);
        }
    }

    /// Stores the readouts the status area and the control center show.
    pub fn set_status(&mut self, status: StatusView) {
        self.status = status;
    }

    /// Stores the Windows accent palette the « Windows » accent resolves from (slots as
    /// `AccentPalette` holds them, see `appearance::accent::resolve`); `None` when it could
    /// not be read.
    pub fn set_system_accent(&mut self, palette: Option<[Rgb; 8]>) {
        self.system_accent = palette;
    }

    /// The Windows accent palette last stored, if any.
    pub fn system_accent(&self) -> Option<&[Rgb; 8]> {
        self.system_accent.as_ref()
    }
}

impl Core {
    /// Stores what is known of one monitor's brightness; an unknown monitor
    /// is ignored.
    pub fn set_brightness(&mut self, monitor: &MonitorId, brightness: Brightness) {
        if let Some(entry) = self.brightness.iter_mut().find(|b| &b.monitor == monitor) {
            entry.brightness = brightness;
        }
    }

    /// Aligns the brightness list with the connected monitors: entries of
    /// monitors that left are dropped, new ones start as `Reading`.
    pub(super) fn sync_brightness(&mut self) {
        let mut previous = std::mem::take(&mut self.brightness);
        self.brightness = self
            .monitors
            .iter()
            .map(|m| {
                let known = previous.iter().position(|b| b.monitor == m.id);
                match known {
                    Some(i) => previous.swap_remove(i),
                    None => MonitorBrightness {
                        monitor: m.id.clone(),
                        brightness: Brightness::Reading,
                    },
                }
            })
            .collect();
    }
}
