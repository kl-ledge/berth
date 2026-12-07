//! System and network measurements for the System and Network widgets. Plain tuples:
//! `berth-core::meters` holds the calculations, the app maps one to the other.

use windows::core::PCWSTR;
use windows::Networking::Connectivity::NetworkInformation;
use windows::Win32::Foundation::FILETIME;
use windows::Win32::NetworkManagement::IpHelper::{
    FreeMibTable, GetIfTable2, MIB_IF_ROW2, MIB_IF_TABLE2,
};
use windows::Win32::NetworkManagement::Ndis::IfOperStatusUp;
use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::GetSystemTimes;

/// Bit 0 of `InterfaceAndOperStatusFlags`: a physical (hardware) interface.
const HARDWARE_INTERFACE: u8 = 1;

/// Same rule as `berth_core::meters::counted` (this crate does not depend on the core, which
/// holds the tested copy): a physical card that is up.
fn counted(hardware: bool, up: bool) -> bool {
    hardware && up
}

fn filetime(t: FILETIME) -> u64 {
    (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime)
}

/// Cumulative `(idle, kernel, user)` CPU times in 100 ns units; kernel includes idle.
pub fn cpu_times() -> Option<(u64, u64, u64)> {
    let (mut idle, mut kernel, mut user) = (
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
    );
    // SAFETY: the three pointers are valid FILETIMEs that live for the call.
    unsafe { GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)) }.ok()?;
    Some((filetime(idle), filetime(kernel), filetime(user)))
}

/// `(used, total)` physical memory in bytes.
pub fn memory() -> Option<(u64, u64)> {
    let mut status = MEMORYSTATUSEX {
        dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // SAFETY: `status` is a valid MEMORYSTATUSEX with `dwLength` set.
    unsafe { GlobalMemoryStatusEx(&mut status) }.ok()?;
    Some((
        status.ullTotalPhys.saturating_sub(status.ullAvailPhys),
        status.ullTotalPhys,
    ))
}

/// `(root, free, total)` of the system drive; the root is like `"C:"`.
pub fn system_disk() -> Option<(String, u64, u64)> {
    let root = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".to_owned());
    let path: Vec<u16> = format!("{root}\\").encode_utf16().chain(Some(0)).collect();
    let (mut free, mut total) = (0u64, 0u64);
    // SAFETY: `path` is NUL-terminated and outlives the call; the out pointers are valid.
    unsafe {
        GetDiskFreeSpaceExW(
            PCWSTR(path.as_ptr()),
            Some(&mut free),
            Some(&mut total),
            None,
        )
    }
    .ok()?;
    Some((root, free, total))
}

/// `(luid, rx bytes, tx bytes)` of every physical card that is up. Virtual cards (WSL,
/// Hyper-V) and the loopback are left out so traffic is not counted twice.
pub fn if_counters() -> Vec<(u64, u64, u64)> {
    let mut table: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
    // SAFETY: `table` is a valid out pointer; on success Windows owns the allocation until
    // `FreeMibTable`.
    if unsafe { GetIfTable2(&mut table) }.is_err() || table.is_null() {
        return Vec::new();
    }
    // SAFETY: on success `table` points to `NumEntries` rows, valid until freed below.
    let rows = unsafe {
        std::slice::from_raw_parts(
            std::ptr::addr_of!((*table).Table).cast::<MIB_IF_ROW2>(),
            (*table).NumEntries as usize,
        )
    };
    let cards = rows
        .iter()
        .filter(|row| {
            counted(
                row.InterfaceAndOperStatusFlags._bitfield & HARDWARE_INTERFACE != 0,
                row.OperStatus == IfOperStatusUp,
            )
        })
        .map(|row| {
            // SAFETY: reading the `Value` view of the LUID union, a plain u64.
            let luid = unsafe { row.InterfaceLuid.Value };
            (luid, row.InOctets, row.OutOctets)
        })
        .collect();
    // SAFETY: `table` came from `GetIfTable2` and is freed exactly once, after the last use.
    unsafe { FreeMibTable(table.cast()) };
    cards
}

/// Name of the internet connection profile (the Wi-Fi network, or the cable's profile).
pub fn connection_name() -> Option<String> {
    let profile = NetworkInformation::GetInternetConnectionProfile().ok()?;
    let name = profile.ProfileName().ok()?.to_string();
    (!name.is_empty()).then_some(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_read_answers() {
        assert!(cpu_times().is_some());
        let (used, total) = memory().expect("memory");
        assert!(total > 0 && used <= total);
        let (root, _, total) = system_disk().expect("disk");
        assert!(root.ends_with(':') && total > 0);
        let cards = if_counters();
        let mut luids: Vec<u64> = cards.iter().map(|c| c.0).collect();
        luids.sort_unstable();
        luids.dedup();
        assert_eq!(luids.len(), cards.len());
        let _ = connection_name();
    }
}
