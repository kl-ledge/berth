//! Per-monitor brightness as the control center shows it, and the mapping
//! between a percentage and a monitor's DDC/CI range.
//!
//! It reads or writes nothing: the shell talks to the monitors.

use serde::{Deserialize, Serialize};

use crate::layout::MonitorId;

/// What is known of one monitor's brightness.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Brightness {
    /// Not read yet.
    Reading,
    /// The monitor does not answer brightness requests.
    Unsupported,
    /// Current level.
    Level {
        /// 0 to 100.
        percent: u8,
    },
}

/// The brightness of one connected monitor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorBrightness {
    /// The monitor it belongs to.
    pub monitor: MonitorId,
    /// What is known of its brightness.
    pub brightness: Brightness,
}

/// Converts a raw DDC/CI reading to a percentage, rounded to the nearest and
/// clamped to 0..=100. An empty range (`max <= min`) reads as 0.
pub fn percent_of(min: u32, current: u32, max: u32) -> u8 {
    if max <= min {
        return 0;
    }
    let range = u64::from(max - min);
    let offset = u64::from(current.clamp(min, max) - min);
    ((offset * 100 + range / 2) / range) as u8
}

/// Converts a percentage (clamped to 100) to the raw value to write, rounded
/// to the nearest. An empty range yields `min`.
pub fn raw_of(min: u32, max: u32, percent: u8) -> u32 {
    if max <= min {
        return min;
    }
    let range = u64::from(max - min);
    let offset = (range * u64::from(percent.min(100)) + 50) / 100;
    min + offset as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_of_maps_the_ddc_range() {
        assert_eq!(percent_of(0, 50, 100), 50);
        assert_eq!(percent_of(20, 20, 120), 0);
        assert_eq!(percent_of(0, 37, 75), 49);
        assert_eq!(percent_of(10, 10, 10), 0);
        assert_eq!(percent_of(0, 200, 100), 100);
    }

    #[test]
    fn raw_of_is_the_inverse_rounded() {
        assert_eq!(raw_of(0, 100, 50), 50);
        assert_eq!(raw_of(20, 120, 100), 120);
        assert_eq!(raw_of(0, 75, 49), 37);
        assert_eq!(raw_of(10, 10, 80), 10);
    }
}
