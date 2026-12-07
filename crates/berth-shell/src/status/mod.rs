//! Volume, network and battery, read from Windows and reported when they change.
//!
//! It reads the default output's volume, the internet connection and the power status, and
//! calls back with the three together. It does not change any of them, and it does not know
//! how the bar shows them: `berth-core` has its own view types.
//!
//! Threading: one thread, `berth-shell-status`, joins the process MTA and owns every COM and
//! WinRT object. Notifications arrive on other threads (the audio and WinRT thread pools) or
//! as a window message (power); each one only posts `WM_STATUS` to the thread and returns.
//! The thread lets a burst settle for [`SETTLE`], reads the three sources, and calls
//! `on_change` itself, on that thread, when the result differs from the last one reported.
//! A slow [`POLL`] covers what Windows does not announce (Wi-Fi signal, a missed notice).

mod audio;
mod coalesce;
mod network;
mod power;
mod watcher;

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

/// Everything the status area shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SystemStatus {
    /// Default output's volume in percent (0 to 100) and whether it is muted; `None` without
    /// an output device.
    pub volume: Option<(u8, bool)>,
    /// Internet connection.
    pub network: Network,
    /// Battery charge in percent (0 to 100) and whether it is charging; `None` on a machine
    /// without a battery or when Windows does not know the charge.
    pub battery: Option<(u8, bool)>,
}

/// Running status watcher; it stops, releasing every registration, when dropped.
pub struct StatusWatcher {
    /// Held for its `Drop`, which stops the thread.
    _watch: watcher::Watch,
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
        watcher::Watch::spawn(on_change).map(|_watch| StatusWatcher { _watch })
    }
}
