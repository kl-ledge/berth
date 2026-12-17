//! Volume, audio outputs, network and battery, from berth-shell's [`StatusWatcher`] to the core.
//!
//! Each reading becomes a [`StatusView`] on the watcher thread, which takes the core lock
//! for `set_status` and `set_system_accent` alone and posts the publication. It reads nothing itself.

use berth_core::appearance::accent::Rgb;
use berth_core::bar::{BatteryView, NetworkView, OutputView, StatusView, Toggle, VolumeView};
use berth_shell::{Network, StatusWatcher, SystemStatus};
use tauri::{AppHandle, Manager};

use crate::app::{sync_and_publish_later, Shared};
use crate::log;

/// Starts the watcher and keeps it for the life of the app. When it cannot start, the bar
/// shows the status as unknown and the cause is logged.
pub fn start(app: &AppHandle) {
    let handle = app.clone();
    let spawned = StatusWatcher::spawn(move |status| {
        let accent = status.accent.map(accent_palette);
        let shared = handle.state::<Shared>();
        let mut core = shared.lock();
        core.set_system_accent(accent);
        core.set_status(status_view(status));
        drop(core);
        sync_and_publish_later(&handle);
    });
    match spawned {
        Ok(watcher) => {
            app.manage(watcher);
        }
        Err(e) => log::line(&format!("status: watcher not started: {e}")),
    }
}

/// The shell's accent slots as the core's colours.
fn accent_palette(slots: [[u8; 3]; 8]) -> [Rgb; 8] {
    slots.map(|[r, g, b]| Rgb(r, g, b))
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
        battery: status.battery.map(|battery| BatteryView {
            percent: battery.percent,
            charging: battery.plugged,
            filling: battery.charging,
            minutes_left: battery.minutes_left,
        }),
        outputs: status
            .outputs
            .into_iter()
            .map(|output| OutputView {
                id: output.id,
                name: output.name,
                current: output.default,
            })
            .collect(),
        bluetooth: match status.bluetooth {
            None => Toggle::Absent,
            Some(true) => Toggle::On,
            Some(false) => Toggle::Off,
        },
        dark_mode: status.dark_mode,
        dnd: status.dnd,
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
    use berth_shell::{AudioOutput, Battery};

    fn reading() -> SystemStatus {
        SystemStatus {
            volume: None,
            network: Network::Unknown,
            battery: None,
            outputs: Vec::new(),
            bluetooth: None,
            dark_mode: None,
            dnd: None,
            accent: None,
        }
    }

    #[test]
    fn the_shell_palette_becomes_core_colours() {
        let slots = std::array::from_fn(|i| [i as u8, 10 + i as u8, 20 + i as u8]);
        let palette = accent_palette(slots);
        assert_eq!(palette[0], Rgb(0, 10, 20));
        assert_eq!(palette[7], Rgb(7, 17, 27));
    }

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
            ..reading()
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
                outputs: Vec::new(),
                bluetooth: Toggle::Absent,
                dark_mode: None,
                dnd: None,
            }
        );
        let wired = status_view(SystemStatus {
            network: Network::Wired,
            battery: Some(Battery {
                percent: 80,
                plugged: true,
                charging: false,
                minutes_left: None,
            }),
            ..reading()
        });
        assert_eq!(wired.network, NetworkView::Wired);
        assert_eq!(
            wired.battery,
            Some(BatteryView {
                percent: 80,
                charging: true,
                filling: false,
                minutes_left: None,
            })
        );
    }

    #[test]
    fn outputs_and_switches_reach_the_core_view() {
        let view = status_view(SystemStatus {
            outputs: vec![AudioOutput {
                id: "{0.0.0}".into(),
                name: "Speakers".into(),
                default: true,
            }],
            bluetooth: Some(false),
            dark_mode: Some(true),
            dnd: Some(false),
            ..reading()
        });
        assert_eq!(
            view.outputs,
            [OutputView {
                id: "{0.0.0}".into(),
                name: "Speakers".into(),
                current: true,
            }]
        );
        assert_eq!(
            (view.bluetooth, view.dark_mode, view.dnd),
            (Toggle::Off, Some(true), Some(false))
        );
        let on = status_view(SystemStatus {
            bluetooth: Some(true),
            ..reading()
        });
        assert_eq!(
            (on.bluetooth, status_view(reading()).bluetooth),
            (Toggle::On, Toggle::Absent)
        );
    }

    #[test]
    fn a_reading_carries_outputs_and_toggles() {
        let output = |id: &str, default| AudioOutput {
            id: id.into(),
            name: format!("Output {id}"),
            default,
        };
        let view = status_view(SystemStatus {
            outputs: vec![output("a", false), output("b", true)],
            bluetooth: None,
            ..reading()
        });
        assert_eq!(
            view.outputs,
            [
                OutputView {
                    id: "a".into(),
                    name: "Output a".into(),
                    current: false,
                },
                OutputView {
                    id: "b".into(),
                    name: "Output b".into(),
                    current: true,
                },
            ]
        );
        assert_eq!(view.bluetooth, Toggle::Absent);
        let on = status_view(SystemStatus {
            bluetooth: Some(true),
            ..reading()
        });
        assert_eq!(on.bluetooth, Toggle::On);
    }
}
