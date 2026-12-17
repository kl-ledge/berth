//! Readouts shown in the bar's status area.

use serde::{Deserialize, Serialize};

/// Output volume.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VolumeView {
    /// 0 to 100.
    pub percent: u8,
    /// Whether the output is muted.
    pub muted: bool,
}

/// Network connectivity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum NetworkView {
    /// Connected by cable.
    Wired,
    /// Connected over Wi-Fi.
    Wifi {
        /// Signal strength, 0 to 4.
        bars: u8,
    },
    /// No connection.
    Offline,
    /// State not known yet.
    Unknown,
}

/// Battery charge.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatteryView {
    /// 0 to 100.
    pub percent: u8,
    /// Whether the charger is plugged in (the bar's bolt).
    pub charging: bool,
    /// Whether Windows says the battery charges; a plugged-in PC that limits its charge
    /// does not.
    pub filling: bool,
    /// Time left on battery in minutes, rounded to 5; `None` while Windows does not know it.
    pub minutes_left: Option<u32>,
}

/// One audio output the user can switch to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputView {
    /// Stable endpoint identifier.
    pub id: String,
    /// Name shown in the list.
    pub name: String,
    /// Whether it is the default output.
    pub current: bool,
}

/// A switch that may not exist on the machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Toggle {
    /// No such hardware.
    Absent,
    /// Switched on.
    On,
    /// Switched off.
    Off,
}

/// Everything the status area shows; absent hardware is `None`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusView {
    /// Output volume, if there is an audio device.
    pub volume: Option<VolumeView>,
    /// Network state.
    pub network: NetworkView,
    /// Battery, if the machine has one.
    pub battery: Option<BatteryView>,
    /// Active audio outputs.
    pub outputs: Vec<OutputView>,
    /// The Bluetooth radio.
    pub bluetooth: Toggle,
    /// Whether apps use the dark theme; `None` when not known.
    pub dark_mode: Option<bool>,
    /// Whether do-not-disturb is on; `None` when not known. Read only.
    pub dnd: Option<bool>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn network_view_serializes_with_a_kind_tag() {
        let json = serde_json::to_value(NetworkView::Wifi { bars: 3 }).unwrap();
        assert_eq!(json, serde_json::json!({"kind":"wifi","bars":3}));
        let json = serde_json::to_value(NetworkView::Offline).unwrap();
        assert_eq!(json, serde_json::json!({"kind":"offline"}));
    }

    #[test]
    fn status_view_uses_camel_case_and_nulls() {
        let view = StatusView {
            volume: Some(VolumeView {
                percent: 40,
                muted: false,
            }),
            network: NetworkView::Wired,
            battery: None,
            outputs: vec![],
            bluetooth: Toggle::Absent,
            dark_mode: None,
            dnd: None,
        };
        let json = serde_json::to_value(view).unwrap();
        assert_eq!(
            json,
            serde_json::json!({
                "volume": {"percent": 40, "muted": false},
                "network": {"kind": "wired"},
                "battery": null,
                "outputs": [],
                "bluetooth": "absent",
                "darkMode": null,
                "dnd": null
            })
        );
    }

    #[test]
    fn battery_view_serializes_minutes_left() {
        let battery = BatteryView {
            percent: 72,
            charging: false,
            filling: false,
            minutes_left: Some(190),
        };
        assert_eq!(
            serde_json::to_value(battery).unwrap(),
            serde_json::json!({"percent": 72, "charging": false, "filling": false, "minutesLeft": 190})
        );
        let plugged = BatteryView {
            percent: 100,
            charging: true,
            filling: false,
            minutes_left: None,
        };
        assert_eq!(
            serde_json::to_value(plugged).unwrap()["minutesLeft"],
            serde_json::Value::Null
        );
    }

    #[test]
    fn status_view_serializes_the_control_fields() {
        let view = StatusView {
            volume: None,
            network: NetworkView::Unknown,
            battery: None,
            outputs: vec![OutputView {
                id: "{0.0.0}".into(),
                name: "Speakers".into(),
                current: true,
            }],
            bluetooth: Toggle::Off,
            dark_mode: Some(true),
            dnd: None,
        };
        let json = serde_json::to_value(view).unwrap();
        assert_eq!(
            json,
            serde_json::json!({
                "volume": null,
                "network": {"kind": "unknown"},
                "battery": null,
                "outputs": [{"id": "{0.0.0}", "name": "Speakers", "current": true}],
                "bluetooth": "off",
                "darkMode": true,
                "dnd": null
            })
        );
    }
}
