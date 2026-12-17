//! Volume, audio outputs, network, battery, Bluetooth, dark mode, the Windows accent palette
//! and do-not-disturb, read
//! from Windows and reported when they change, and the actions the control center asks for.
//!
//! It reads the default output's volume, the active outputs, the internet connection, the
//! power status, the Bluetooth radio, the theme and the quiet-hours state, and calls back
//! with them together. It sets the volume, the default output, the Bluetooth radio and the
//! theme when asked ([`Control`]); do-not-disturb is read only. It does not know how the bar
//! shows them: `berth-core` has its own view types.
//!
//! Threading: one thread, `berth-shell-status`, joins the process MTA and owns every COM and
//! WinRT object. Notifications arrive on other threads (the audio and WinRT thread pools) or
//! as a window message (power, theme); each one only posts `WM_STATUS` to the thread and
//! returns.
//! The thread lets a burst settle for [`SETTLE`], reads the sources, and calls
//! `on_change` itself, on that thread, when the result differs from the last one reported.
//! A slow [`POLL`] covers what Windows does not announce (Wi-Fi signal, do-not-disturb, a
//! missed notice).
//! A [`Control`] is queued on a channel and the thread woken with `WM_CONTROL`; it runs the
//! action there, then reads again as after a notice.

mod accent;
mod audio;
mod coalesce;
mod control;
mod network;
mod outputs;
mod policy;
mod power;
mod quiet;
mod radio;
mod theme;
mod watcher;

pub use accent::accent_palette;
pub use control::Control;

use std::time::Duration;

use windows::core::Result;

/// Pause that groups a burst of notices (a volume key held down sends dozens) into one read.
const SETTLE: Duration = Duration::from_millis(150);
/// Longest wait between two reads.
const POLL: Duration = Duration::from_secs(5);

/// How the machine is connected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Network {
    /// Connected, not over Wi-Fi.
    Wired,
    /// Connected over Wi-Fi.
    Wifi {
        /// Signal strength as Windows reports it, 0 to 5.
        bars: u8,
    },
    /// No internet access.
    Offline,
    /// Not read yet, or Windows could not say.
    Unknown,
}

/// An active audio output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioOutput {
    /// Windows' endpoint id, stable across restarts; what [`Control::SetOutput`] takes.
    pub id: String,
    /// Friendly name, as the Sound settings show it.
    pub name: String,
    /// Whether it is the default output.
    pub default: bool,
}

/// The battery, as `GetSystemPowerStatus` reports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Battery {
    /// Charge in percent, 0 to 100.
    pub percent: u8,
    /// Whether the charger is plugged in, or Windows says the battery charges.
    pub plugged: bool,
    /// Whether Windows says the battery charges; a plugged-in PC that limits its charge
    /// does not.
    pub charging: bool,
    /// Time left on battery in minutes, rounded to the nearest 5 so that Windows' estimate,
    /// which moves often, does not report a change at each step; `None` while Windows does
    /// not know it (always on the charger, and for a while after unplugging).
    pub minutes_left: Option<u32>,
}

/// Everything the status area and the control center show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemStatus {
    /// Default output's volume in percent (0 to 100) and whether it is muted; `None` without
    /// an output device.
    pub volume: Option<(u8, bool)>,
    /// Internet connection.
    pub network: Network,
    /// The battery; `None` on a machine without one or when Windows does not know the
    /// charge.
    pub battery: Option<Battery>,
    /// Active audio outputs in Windows' order; empty without one.
    pub outputs: Vec<AudioOutput>,
    /// Whether the Bluetooth radio is on; `None` without one or when not read.
    pub bluetooth: Option<bool>,
    /// Whether apps use the dark theme; `None` when not read.
    pub dark_mode: Option<bool>,
    /// Whether do-not-disturb is on; `None` when not read.
    pub dnd: Option<bool>,
    /// The eight accent slots as `[r, g, b]` (see [`accent_palette`]); `None` when not read.
    pub accent: Option<[[u8; 3]; 8]>,
}

/// Running status watcher; it stops, releasing every registration, when dropped.
pub struct StatusWatcher {
    /// The thread; its `Drop` stops it.
    watch: watcher::Watch,
}

impl StatusWatcher {
    /// Starts the watcher thread; `on_change` runs on that thread, once at start and then on
    /// every change of the status.
    ///
    /// Do not drop the watcher from inside `on_change`: `Drop` joins the watcher thread,
    /// which would then wait for itself.
    ///
    /// # Errors
    /// Fails when the thread or its window cannot be created.
    pub fn spawn(on_change: impl Fn(SystemStatus) + Send + 'static) -> Result<StatusWatcher> {
        watcher::Watch::spawn(on_change).map(|watch| StatusWatcher { watch })
    }

    /// Queues `control` for the watcher thread, which runs it and then reports the new
    /// status through `on_change`. It never blocks; a failure is logged by the thread.
    pub fn control(&self, control: Control) {
        self.watch.control(control);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_watcher_can_live_in_shared_state() {
        fn shared<T: Send + Sync>() {}
        shared::<StatusWatcher>();
    }
}
