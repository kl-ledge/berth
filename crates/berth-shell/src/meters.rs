//! System and network measurements for the System and Network widgets. Plain tuples:
//! `berth-core::meters` holds the calculations, the app maps one to the other.

use std::mem::MaybeUninit;

use windows::core::PCWSTR;
use windows::Networking::Connectivity::NetworkInformation;
use windows::Win32::Foundation::{ERROR_SUCCESS, FILETIME};
use windows::Win32::NetworkManagement::IpHelper::{
    FreeMibTable, GetIfTable2, MIB_IF_ROW2, MIB_IF_TABLE2,
};
use windows::Win32::NetworkManagement::Ndis::IfOperStatusUp;
use windows::Win32::Storage::FileSystem::{GetDiskFreeSpaceExW, GetDriveTypeW};
use windows::Win32::System::Performance::{
    PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterArrayW,
    PdhOpenQueryW, PDH_CSTATUS_NEW_DATA, PDH_CSTATUS_VALID_DATA, PDH_FMT_COUNTERVALUE_ITEM_W,
    PDH_FMT_DOUBLE, PDH_HCOUNTER, PDH_HQUERY, PDH_MORE_DATA,
};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::GetSystemTimes;

/// `GetDriveTypeW` for a hard disk, SSD or fixed partition; the constant lives behind the
/// `Win32_System_WindowsProgramming` feature, which nothing else here needs.
/// <https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-getdrivetypew>
const DRIVE_FIXED: u32 = 3;

/// Bit 0 of `InterfaceAndOperStatusFlags`: a physical (hardware) interface.
const HARDWARE_INTERFACE: u8 = 1;

/// English PDH counter path for per-process GPU engine utilization, invariant across
/// Windows UI languages when added with `PdhAddEnglishCounterW`.
/// <https://learn.microsoft.com/windows/win32/api/pdh/nf-pdh-pdhaddenglishcounterw>
const GPU_ENGINE_COUNTER: &str = r"\GPU Engine(*)\Utilization Percentage";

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

/// Holds a PDH query over `\GPU Engine(*)\Utilization Percentage` so consecutive ticks
/// measure per-process GPU engine load without waking a sleeping discrete GPU.
pub struct GpuMeter {
    query: PDH_HQUERY,
    counter: PDH_HCOUNTER,
    primed: bool,
}

impl GpuMeter {
    /// Opens the PDH query and registers the wildcard GPU engine counter; `None` when PDH
    /// or the counter is unavailable.
    pub fn open() -> Option<GpuMeter> {
        let mut query = PDH_HQUERY::default();
        // SAFETY: `query` is a valid out pointer; `PCWSTR::null()` selects the live system.
        if unsafe { PdhOpenQueryW(PCWSTR::null(), 0, &mut query) } != ERROR_SUCCESS.0 {
            return None;
        }
        let path: Vec<u16> = GPU_ENGINE_COUNTER.encode_utf16().chain(Some(0)).collect();
        let mut counter = PDH_HCOUNTER::default();
        // SAFETY: `query` is open, `path` is NUL-terminated for the call, and `counter` is
        // a valid out pointer.
        if unsafe { PdhAddEnglishCounterW(query, PCWSTR(path.as_ptr()), 0, &mut counter) }
            != ERROR_SUCCESS.0
        {
            // SAFETY: `query` was opened above and is not used after this close.
            unsafe { PdhCloseQuery(query) };
            return None;
        }
        Some(GpuMeter {
            query,
            counter,
            primed: false,
        })
    }

    /// Collects one sample and returns `(instance_name, utilization_percent)` for each
    /// valid engine instance. The first call records the PDH baseline and returns `None`.
    pub fn samples(&mut self) -> Option<Vec<(String, f64)>> {
        // SAFETY: `self.query` is an open PDH query handle.
        if unsafe { PdhCollectQueryData(self.query) } != ERROR_SUCCESS.0 {
            return None;
        }
        if !self.primed {
            self.primed = true;
            return None;
        }
        let mut bytes = 0u32;
        let mut count = 0u32;
        let mut buf: Vec<MaybeUninit<PDH_FMT_COUNTERVALUE_ITEM_W>> = Vec::new();
        for _ in 0..3 {
            let ptr =
                (!buf.is_empty()).then(|| buf.as_mut_ptr().cast::<PDH_FMT_COUNTERVALUE_ITEM_W>());
            // SAFETY: `self.counter` belongs to `self.query`; `ptr` is either `None`
            // (size probe) or points to `bytes` writable bytes aligned to
            // `PDH_FMT_COUNTERVALUE_ITEM_W`.
            let status = unsafe {
                PdhGetFormattedCounterArrayW(
                    self.counter,
                    PDH_FMT_DOUBLE,
                    &mut bytes,
                    &mut count,
                    ptr,
                )
            };
            if status == ERROR_SUCCESS.0 {
                if count == 0 || ptr.is_none() {
                    return Some(Vec::new());
                }
                if count as usize > buf.len() {
                    return None;
                }
                // SAFETY: `PdhGetFormattedCounterArrayW` initialized the first `count`
                // items inside `buf`, and their `szName` strings live in the tail of `buf`.
                let items = unsafe {
                    std::slice::from_raw_parts(
                        buf.as_ptr().cast::<PDH_FMT_COUNTERVALUE_ITEM_W>(),
                        count as usize,
                    )
                };
                let mut out = Vec::with_capacity(items.len());
                for item in items {
                    if !matches!(
                        item.FmtValue.CStatus,
                        PDH_CSTATUS_VALID_DATA | PDH_CSTATUS_NEW_DATA
                    ) || item.szName.is_null()
                    {
                        continue;
                    }
                    // SAFETY: `szName` is a non-null NUL-terminated UTF-16 string inside `buf`.
                    let name = unsafe { item.szName.to_string() };
                    let Ok(name) = name else {
                        continue;
                    };
                    // SAFETY: `PDH_FMT_DOUBLE` was requested and `CStatus` is valid.
                    let value = unsafe { item.FmtValue.Anonymous.doubleValue };
                    out.push((name, value));
                }
                return Some(out);
            }
            if status != PDH_MORE_DATA || bytes == 0 {
                return None;
            }
            let elem = std::mem::size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>();
            let len = (bytes as usize).div_ceil(elem);
            buf = Vec::with_capacity(len);
            buf.resize_with(len, MaybeUninit::uninit);
            bytes = u32::try_from(len.checked_mul(elem)?).ok()?;
        }
        None
    }
}

impl Drop for GpuMeter {
    fn drop(&mut self) {
        // SAFETY: `self.query` was opened in `open` and is closed once on drop.
        unsafe { PdhCloseQuery(self.query) };
    }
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

/// The system drive's root, like `"C:"`.
pub fn system_drive() -> String {
    std::env::var("SystemDrive").unwrap_or_else(|_| "C:".to_owned())
}

/// `(free, total)` bytes of the fixed drive at `root` (like `"D:"`); `None` when there is
/// no such drive, or when it is not fixed.
///
/// Only fixed drives are read: on an empty optical or card-reader drive the call can raise
/// Windows' « no disk » dialog, and on a lost network drive it can block for the SMB
/// timeout, every 2 s. `GetDriveTypeW` answers without touching the medium.
pub fn disk_space(root: &str) -> Option<(u64, u64)> {
    let path: Vec<u16> = format!("{root}\\").encode_utf16().chain(Some(0)).collect();
    // SAFETY: `path` is NUL-terminated and outlives the call.
    if unsafe { GetDriveTypeW(PCWSTR(path.as_ptr())) } != DRIVE_FIXED {
        return None;
    }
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
    Some((free, total))
}

/// `(luid, rx bytes, tx bytes, hardware, up)` for every row of the interface table, with no
/// filtering: the caller keeps the cards for which `berth_core::meters::counted(hardware, up)`
/// is true (physical and up; WSL, Hyper-V and loopback do not count).
pub fn if_counters() -> Vec<(u64, u64, u64, bool, bool)> {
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
        .map(|row| {
            // SAFETY: reading the `Value` view of the LUID union, a plain u64.
            let luid = unsafe { row.InterfaceLuid.Value };
            let hardware = row.InterfaceAndOperStatusFlags._bitfield & HARDWARE_INTERFACE != 0;
            let up = row.OperStatus == IfOperStatusUp;
            (luid, row.InOctets, row.OutOctets, hardware, up)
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
        let root = system_drive();
        let (_, total) = disk_space(&root).expect("disk");
        assert!(root.ends_with(':') && total > 0);
        assert_eq!(disk_space("?:"), None);
        let cards = if_counters();
        let mut luids: Vec<u64> = cards.iter().map(|c| c.0).collect();
        luids.sort_unstable();
        luids.dedup();
        assert_eq!(luids.len(), cards.len());
        if let Some(mut gpu) = GpuMeter::open() {
            assert!(gpu.samples().is_none());
            let _ = gpu.samples();
        }
        let _ = connection_name();
    }
}
