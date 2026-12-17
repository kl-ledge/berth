//! Battery charge, charger state and time left from `GetSystemPowerStatus`.
//!
//! It does not follow changes: the thread's window receives `WM_POWERBROADCAST` and posts a
//! notice (see `watcher`).

use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};

use super::Battery;

/// `BatteryFlag` bit: no system battery. Source:
/// <https://learn.microsoft.com/windows/win32/api/winbase/ns-winbase-system_power_status>
const FLAG_NO_BATTERY: u8 = 128;
/// `BatteryFlag` bit: charging.
const FLAG_CHARGING: u8 = 8;
/// `BatteryLifePercent` value for an unknown charge.
const PERCENT_UNKNOWN: u8 = 255;
/// `ACLineStatus` value for a plugged-in charger.
const AC_ONLINE: u8 = 1;
/// `BatteryLifeTime` value for an unknown time left, which is also what it holds on the
/// charger.
const LIFE_UNKNOWN: u32 = u32::MAX;
/// The time left is rounded to this many seconds (5 minutes).
const LIFE_STEP_SECS: u32 = 300;

/// The battery from the raw fields; `None` without a battery or without a charge.
pub(super) fn battery_from(ac_line: u8, flag: u8, percent: u8, life_secs: u32) -> Option<Battery> {
    if flag & FLAG_NO_BATTERY != 0 || percent == PERCENT_UNKNOWN {
        return None;
    }
    let charging = flag & FLAG_CHARGING != 0;
    let minutes_left = (life_secs != LIFE_UNKNOWN)
        .then(|| life_secs.saturating_add(LIFE_STEP_SECS / 2) / LIFE_STEP_SECS * 5);
    Some(Battery {
        percent: percent.min(100),
        plugged: charging || ac_line == AC_ONLINE,
        charging,
        minutes_left,
    })
}

/// The battery now; `None` when there is none or Windows fails to say.
pub(super) fn read() -> Option<Battery> {
    let mut s = SYSTEM_POWER_STATUS::default();
    // SAFETY: `s` is a valid SYSTEM_POWER_STATUS owned by this frame.
    unsafe { GetSystemPowerStatus(&mut s) }.ok()?;
    battery_from(
        s.ACLineStatus,
        s.BatteryFlag,
        s.BatteryLifePercent,
        s.BatteryLifeTime,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plugged_and_charging(b: Option<Battery>) -> Option<(u8, bool, bool)> {
        b.map(|b| (b.percent, b.plugged, b.charging))
    }

    #[test]
    fn no_battery_flag_gives_none() {
        assert_eq!(battery_from(1, 128, 100, LIFE_UNKNOWN), None);
        assert_eq!(battery_from(1, 128 | 8, 0, LIFE_UNKNOWN), None);
    }

    #[test]
    fn unknown_percent_gives_none() {
        assert_eq!(battery_from(0, 1, 255, 600), None);
    }

    #[test]
    fn plugged_comes_from_the_flag_or_the_charger() {
        assert_eq!(
            plugged_and_charging(battery_from(0, 1, 80, 600)),
            Some((80, false, false))
        );
        assert_eq!(
            plugged_and_charging(battery_from(0, 8, 80, LIFE_UNKNOWN)),
            Some((80, true, true))
        );
        assert_eq!(
            plugged_and_charging(battery_from(1, 1, 100, LIFE_UNKNOWN)),
            Some((100, true, false))
        );
    }

    #[test]
    fn charging_flag_and_charger_are_kept_apart() {
        // A PC that limits its charge: plugged in at 80 %, Windows does not charge it.
        let limited = battery_from(1, 1, 80, LIFE_UNKNOWN).unwrap();
        assert!(limited.plugged);
        assert!(!limited.charging);
    }

    #[test]
    fn time_left_rounds_to_five_minutes() {
        let left = |secs| battery_from(0, 1, 50, secs).unwrap().minutes_left;
        assert_eq!(left(11_250), Some(190));
        assert_eq!(left(11_100), Some(185));
        assert_eq!(left(149), Some(0));
        assert_eq!(left(LIFE_UNKNOWN), None);
        assert_eq!(left(LIFE_UNKNOWN - 1), Some(71_582_785));
    }

    #[test]
    fn a_reported_percent_never_exceeds_100() {
        assert_eq!(
            battery_from(0, 1, 101, LIFE_UNKNOWN).map(|b| b.percent),
            Some(100)
        );
        if let Some(battery) = read() {
            assert!(battery.percent <= 100);
        }
    }
}
