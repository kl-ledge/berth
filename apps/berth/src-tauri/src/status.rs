//! Volume, network and battery, from berth-shell's [`StatusWatcher`] to the core.
//!
//! Each reading becomes a [`StatusView`] on the watcher thread, which takes the core lock
//! for `set_status` alone and posts the publication. It reads nothing itself.

use berth_core::bar::{BatteryView, NetworkView, StatusView, VolumeView};
use berth_shell::{Network, StatusWatcher, SystemStatus};
use tauri::{AppHandle, Manager};

use crate::app::{sync_and_publish_later, Shared};
use crate::log;

/// Starts the watcher and keeps it for the life of the app. When it cannot start, the bar
/// shows the status as unknown and the cause is logged.
pub fn start(app: &AppHandle) {
    let handle = app.clone();
    let spawned = StatusWatcher::spawn(move |status| {
        handle
            .state::<Shared>()
            .lock()
            .set_status(status_view(status));
        sync_and_publish_later(&handle);
    });
    match spawned {
        Ok(watcher) => {
            app.manage(watcher);
        }
        Err(e) => log::line(&format!("status: watcher not started: {e}")),
    }
}

/// The core's view of a reading.
fn status_view(status: SystemStatus) -> StatusView {
    StatusView {
        volume: status
            .volume
            .map(|(percent, muted)| VolumeView { percent, muted }),
        network: match status.network {
            Network::Wired => NetworkView::Wired,
            Network::Wifi { bars } => NetworkView::Wifi {
                bars: wifi_bars(bars),
            },
            Network::Offline => NetworkView::Offline,
            Network::Unknown => NetworkView::Unknown,
        },
        battery: status
            .battery
            .map(|(percent, charging)| BatteryView { percent, charging }),
    }
}

/// Windows' signal bars (0 to 5) rescaled to the bar's four arcs (0 to 4), rounded to
/// the nearest, half up: 0, 1, 2, 2, 3, 4. Rescaled rather than clamped, so that a full
/// signal is the only one that fills every arc. A value over 5 counts as 5.
fn wifi_bars(windows_bars: u8) -> u8 {
    (windows_bars.min(5) * 8 + 5) / 10
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wifi_bars_rescale_five_to_four() {
        let rescaled: Vec<u8> = (0..=6).map(wifi_bars).collect();
        assert_eq!(rescaled, [0, 1, 2, 2, 3, 4, 4]);
    }

    #[test]
    fn a_reading_becomes_the_core_view() {
        let view = status_view(SystemStatus {
            volume: Some((65, true)),
            network: Network::Wifi { bars: 5 },
            battery: None,
        });
        assert_eq!(
            view,
            StatusView {
                volume: Some(VolumeView {
                    percent: 65,
                    muted: true
                }),
                network: NetworkView::Wifi { bars: 4 },
                battery: None,
            }
        );
        let wired = status_view(SystemStatus {
            volume: None,
            network: Network::Wired,
            battery: Some((80, false)),
        });
        assert_eq!(wired.network, NetworkView::Wired);
        assert_eq!(
            wired.battery,
            Some(BatteryView {
                percent: 80,
                charging: false
            })
        );
    }
}
