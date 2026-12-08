//! Brightness read and set through the monitor configuration API (`dxva2`), which speaks
//! DDC/CI to the screen.
//!
//! Values are the screen's raw ones, between its own minimum and maximum; converting them to
//! a percentage is the caller's business. Every call blocks for tens of milliseconds
//! (Microsoft documents about 40 ms for a read and 50 ms for a write; measured ~60 ms here),
//! which is why only the brightness thread makes them. Sources:
//! <https://learn.microsoft.com/windows/win32/api/highlevelmonitorconfigurationapi/nf-highlevelmonitorconfigurationapi-getmonitorbrightness>,
//! <https://learn.microsoft.com/windows/win32/api/highlevelmonitorconfigurationapi/nf-highlevelmonitorconfigurationapi-setmonitorbrightness>.
//! The physical monitor handles are opened for one call and destroyed right after it.

use windows::Win32::Devices::Display::{
    DestroyPhysicalMonitors, GetMonitorBrightness, GetNumberOfPhysicalMonitorsFromHMONITOR,
    GetPhysicalMonitorsFromHMONITOR, SetMonitorBrightness, PHYSICAL_MONITOR,
};

use super::DdcReading;
use crate::log::log_line;
use crate::monitors::handle_of;

/// The brightness of the screen `monitor` (a [`crate::Monitor::id`]), from the first of its
/// physical monitors that answers; [`DdcReading::Unsupported`] when the screen is gone or
/// none answers.
pub(super) fn read(monitor: &str) -> DdcReading {
    with_physical(monitor, |physical| {
        physical.iter().find_map(|p| {
            let (mut min, mut current, mut max) = (0u32, 0u32, 0u32);
            // SAFETY: `p` is a live physical handle from `with_physical`; the out-pointers
            // are locals. Source:
            // <https://learn.microsoft.com/windows/win32/api/highlevelmonitorconfigurationapi/nf-highlevelmonitorconfigurationapi-getmonitorbrightness>
            let ok = unsafe {
                GetMonitorBrightness(p.hPhysicalMonitor, &mut min, &mut current, &mut max)
            } != 0;
            ok.then_some(DdcReading::Raw { min, current, max })
        })
    })
    .flatten()
    .unwrap_or(DdcReading::Unsupported)
}

/// Sets `raw` on every physical monitor of the screen `monitor`; logs when none takes it.
pub(super) fn write(monitor: &str, raw: u32) {
    let set = with_physical(monitor, |physical| {
        let mut any = false;
        for p in physical {
            // SAFETY: `p` is a live physical handle from `with_physical`. Source:
            // <https://learn.microsoft.com/windows/win32/api/highlevelmonitorconfigurationapi/nf-highlevelmonitorconfigurationapi-setmonitorbrightness>
            any |= unsafe { SetMonitorBrightness(p.hPhysicalMonitor, raw) } != 0;
        }
        any
    });
    if set != Some(true) {
        log_line(&format!("brightness: {raw} not set on {monitor}"));
    }
}

/// Runs `f` on the physical monitors behind the screen `monitor`, then destroys their
/// handles; `None` when the screen is gone or has no physical monitor.
fn with_physical<R>(monitor: &str, f: impl FnOnce(&[PHYSICAL_MONITOR]) -> R) -> Option<R> {
    let handle = handle_of(monitor)?;
    let mut count = 0u32;
    // SAFETY: `handle` comes from the current enumeration; `count` is a local.
    unsafe { GetNumberOfPhysicalMonitorsFromHMONITOR(handle, &mut count) }.ok()?;
    if count == 0 {
        return None;
    }
    let mut physical = vec![PHYSICAL_MONITOR::default(); count as usize];
    // SAFETY: `physical` holds exactly `count` entries, as the call requires. Source:
    // <https://learn.microsoft.com/windows/win32/api/physicalmonitorenumerationapi/nf-physicalmonitorenumerationapi-getphysicalmonitorsfromhmonitor>
    unsafe { GetPhysicalMonitorsFromHMONITOR(handle, &mut physical) }.ok()?;
    let result = f(&physical);
    // SAFETY: the handles were opened above and are not used after this call. Source:
    // <https://learn.microsoft.com/windows/win32/api/physicalmonitorenumerationapi/nf-physicalmonitorenumerationapi-destroyphysicalmonitors>
    if let Err(error) = unsafe { DestroyPhysicalMonitors(&physical) } {
        log_line(&format!(
            "brightness: physical monitors not released: {error}"
        ));
    }
    Some(result)
}
