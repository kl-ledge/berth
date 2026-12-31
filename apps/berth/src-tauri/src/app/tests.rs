use berth_core::layout::{MonitorId, MonitorInfo, Rect};

use super::*;

#[test]
fn shell_monitor_becomes_core_monitor() {
    assert_eq!(
        monitor_info(&shell_monitor(1.5)),
        MonitorInfo {
            id: MonitorId("portrait".into()),
            bounds: Rect {
                x: -2160,
                y: 0,
                w: 2160,
                h: 3840
            },
            work: Rect {
                x: -2160,
                y: 0,
                w: 2160,
                h: 3792
            },
            dpi_scale: 1.5,
            primary: false,
        }
    );
}

/// The portrait screen of the bench, at `scale`.
fn shell_monitor(scale: f64) -> berth_shell::Monitor {
    berth_shell::Monitor {
        id: "portrait".into(),
        device: r"\\.\DISPLAY2".into(),
        bounds: (-2160, 0, 2160, 3840),
        work: (-2160, 0, 2160, 3792),
        dpi_scale: scale,
        primary: false,
    }
}
