//! Battery charge and charger state from `GetSystemPowerStatus`.
//!
//! It does not follow changes: the thread's window receives `WM_POWERBROADCAST` and posts a
//! notice (see `watcher`).

use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};

/// `BatteryFlag` bit: no system battery. Source:
/// <https://learn.microsoft.com/windows/win32/api/winbase/ns-winbase-system_power_status>
const FLAG_NO_BATTERY: u8 = 128;
/// `BatteryFlag` bit: charging.
const FLAG_CHARGING: u8 = 8;
/// `BatteryLifePercent` value for an unknown charge.
const PERCENT_UNKNOWN: u8 = 255;
/// `ACLineStatus` value for a plugged-in charger.
const AC_ONLINE: u8 = 1;

/// Percent and charging from the raw fields; `None` without a battery or without a charge.
pub(super) fn battery_from(ac_line: u8, flag: u8, percent: u8) -> Option<(u8, bool)> {
    if flag & FLAG_NO_BATTERY != 0 || percent == PERCENT_UNKNOWN {
        return None;
    }
    let charging = flag & FLAG_CHARGING != 0 || ac_line == AC_ONLINE;
    Some((percent.min(100), charging))
}

/// The battery now; `None` when there is none or Windows fails to say.
pub(super) fn read() -> Option<(u8, bool)> {
    let mut s = SYSTEM_POWER_STATUS::default();
    // SAFETY: `s` is a valid SYSTEM_POWER_STATUS owned by this frame.
    unsafe { GetSystemPowerStatus(&mut s) }.ok()?;
    battery_from(s.ACLineStatus, s.BatteryFlag, s.BatteryLifePercent)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_battery_flag_gives_none() {
        assert_eq!(battery_from(1, 128, 100), None);
        assert_eq!(battery_from(1, 128 | 8, 0), None);
    }

    #[test]
    fn unknown_percent_gives_none() {
        assert_eq!(battery_from(0, 1, 255), None);
    }

    #[test]
    fn charging_comes_from_the_flag_or_the_charger() {
        assert_eq!(battery_from(0, 1, 80), Some((80, false)));
        assert_eq!(battery_from(0, 8, 80), Some((80, true)));
        assert_eq!(battery_from(1, 1, 100), Some((100, true)));
    }

    #[test]
    fn a_reported_percent_never_exceeds_100() {
        assert_eq!(battery_from(0, 1, 101), Some((100, false)));
        if let Some((percent, _)) = read() {
            assert!(percent <= 100);
        }
    }
}
