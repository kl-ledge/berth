//! Internet connection, read from `Windows.Networking.Connectivity`.
//!
//! It tells wired from Wi-Fi and gives the signal bars; it does not name the network or
//! tell a VPN from a plain link.

use windows::core::HRESULT;
use windows::Networking::Connectivity::{
    NetworkConnectivityLevel, NetworkInformation, NetworkStatusChangedEventHandler,
};
use windows::Win32::Foundation::S_OK;

use super::Network;
use crate::log::log_line;

/// Wired or Wi-Fi from what the profile says; `Offline` when there is no internet.
pub(super) fn network_from(internet: bool, wifi_bars: Option<u8>) -> Network {
    match (internet, wifi_bars) {
        (false, _) => Network::Offline,
        (true, Some(bars)) => Network::Wifi { bars },
        (true, None) => Network::Wired,
    }
}

/// What a failed `GetInternetConnectionProfile` means: the call reports "no profile" as a
/// null result, which the crate turns into an error whose code is `S_OK`; anything else is
/// a real failure.
pub(super) fn profile_error(code: HRESULT) -> Network {
    if code == S_OK {
        Network::Offline
    } else {
        Network::Unknown
    }
}

/// The connection now. No profile, or a level under full internet access (a captive portal
/// is `ConstrainedInternetAccess`), is `Offline`; a failed read is `Unknown`.
pub(super) fn read() -> Network {
    let profile = match NetworkInformation::GetInternetConnectionProfile() {
        Ok(profile) => profile,
        Err(error) => return profile_error(error.code()),
    };
    let Ok(level) = profile.GetNetworkConnectivityLevel() else {
        return Network::Unknown;
    };
    let internet = level == NetworkConnectivityLevel::InternetAccess;
    let wifi = profile.IsWlanConnectionProfile().unwrap_or(false);
    let bars = wifi.then(|| {
        profile
            .GetSignalBars()
            .and_then(|bars| bars.Value())
            .unwrap_or(0)
    });
    network_from(internet, bars)
}

/// The `NetworkStatusChanged` registration; removed on drop.
pub(super) struct NetworkEvents(Option<i64>);

impl NetworkEvents {
    /// Registers `notice`, which runs on a WinRT thread-pool thread; if Windows refuses, the
    /// poll covers it.
    pub(super) fn new(notice: impl Fn() + Send + 'static) -> NetworkEvents {
        let handler = NetworkStatusChangedEventHandler::new(move |_| {
            notice();
            Ok(())
        });
        let token = NetworkInformation::NetworkStatusChanged(&handler)
            .map_err(|error| log_line(&format!("status: no network notifications: {error}")))
            .ok();
        NetworkEvents(token)
    }
}

impl Drop for NetworkEvents {
    fn drop(&mut self) {
        if let Some(token) = self.0 {
            let _ = NetworkInformation::RemoveNetworkStatusChanged(token);
        }
    }
}

#[cfg(test)]
mod tests {
    use windows::Win32::Foundation::E_FAIL;

    use super::*;

    #[test]
    fn offline_wins_over_wifi() {
        assert_eq!(network_from(false, Some(3)), Network::Offline);
        assert_eq!(network_from(false, None), Network::Offline);
    }

    #[test]
    fn a_null_profile_is_offline_and_a_failure_is_unknown() {
        assert_eq!(profile_error(S_OK), Network::Offline);
        assert_eq!(profile_error(E_FAIL), Network::Unknown);
    }

    #[test]
    fn wifi_keeps_its_bars_and_the_rest_is_wired() {
        assert_eq!(network_from(true, Some(4)), Network::Wifi { bars: 4 });
        assert_eq!(network_from(true, None), Network::Wired);
    }
}
