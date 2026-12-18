//! The local calendar day, for the views that compare a day the network gives with today.
//!
//! The Rust standard library knows only UTC; the local time zone and its daylight saving
//! time are Windows' own, read with `GetLocalTime`.
//! Source: <https://learn.microsoft.com/windows/win32/api/sysinfoapi/nf-sysinfoapi-getlocaltime>

use windows::Win32::System::SystemInformation::GetLocalTime;

/// Today's weekday in the local time zone, 0 being Monday and 6 Sunday.
pub fn local_weekday() -> u8 {
    // SAFETY: GetLocalTime only fills the SYSTEMTIME it returns.
    let now = unsafe { GetLocalTime() };
    monday_first(now.wDayOfWeek)
}

/// A `SYSTEMTIME` weekday (0 Sunday … 6 Saturday) counted from Monday.
fn monday_first(sunday_first: u16) -> u8 {
    u8::try_from((sunday_first + 6) % 7).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
