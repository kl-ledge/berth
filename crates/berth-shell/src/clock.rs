//! The local calendar day, for the views that compare a day the network gives with today,
//! and the local time of day, for what pauses at night.
//!
//! The Rust standard library knows only UTC; the local time zone and its daylight saving
//! time are Windows' own, read with `GetLocalTime`.
//! Source: <https://learn.microsoft.com/windows/win32/api/sysinfoapi/nf-sysinfoapi-getlocaltime>

use std::time::Duration;

use windows::Win32::System::SystemInformation::GetLocalTime;

/// Today's weekday in the local time zone, 0 being Monday and 6 Sunday.
pub fn local_weekday() -> u8 {
    // SAFETY: GetLocalTime only fills the SYSTEMTIME it returns.
    let now = unsafe { GetLocalTime() };
    monday_first(now.wDayOfWeek)
}

/// The time since midnight on the local clock, to the second.
pub fn local_time_of_day() -> Duration {
    // SAFETY: GetLocalTime only fills the SYSTEMTIME it returns.
    let now = unsafe { GetLocalTime() };
    since_midnight(now.wHour, now.wMinute, now.wSecond)
}

/// The local date and time, to the second, for a log a person reads: `2026-12-31 14:05:09`.
pub fn local_date_time() -> String {
    // SAFETY: GetLocalTime only fills the SYSTEMTIME it returns.
    let now = unsafe { GetLocalTime() };
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        now.wYear, now.wMonth, now.wDay, now.wHour, now.wMinute, now.wSecond
    )
}

/// Hours, minutes and seconds of a `SYSTEMTIME` as one duration.
fn since_midnight(hour: u16, minute: u16, second: u16) -> Duration {
    Duration::from_secs(u64::from(hour) * 3600 + u64::from(minute) * 60 + u64::from(second))
}

/// A `SYSTEMTIME` weekday (0 Sunday … 6 Saturday) counted from Monday.
fn monday_first(sunday_first: u16) -> u8 {
    u8::try_from((sunday_first + 6) % 7).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_time_of_day_counts_from_midnight() {
        assert_eq!(since_midnight(0, 0, 0), Duration::ZERO);
        assert_eq!(since_midnight(6, 5, 1), Duration::from_secs(21_901));
        assert!(local_time_of_day() < Duration::from_secs(24 * 3600));
    }

    #[test]
    fn sunday_is_the_last_day() {
        assert_eq!(monday_first(0), 6);
        assert_eq!(monday_first(1), 0);
        assert_eq!(monday_first(6), 5);
    }

    #[test]
    fn today_is_a_weekday() {
        assert!(local_weekday() <= 6);
    }

    #[test]
    fn a_date_is_written_for_a_person() {
        let written = local_date_time();
        let shape: String = written
            .chars()
            .map(|c| if c.is_ascii_digit() { '0' } else { c })
            .collect();
        assert_eq!(shape, "0000-00-00 00:00:00");
    }
}
