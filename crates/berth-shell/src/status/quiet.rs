//! Do-not-disturb, read only, from the quiet-hours state Windows keeps in WNF.
//!
//! It does not switch it: writing the WNF state changes the state but not Windows' setting
//! (measured on the owner's machine in lot 4, task 1), so the control center opens the
//! Notifications settings page instead. Windows announces no change to us; the watcher's
//! [`POLL`](super::POLL) picks it up within five seconds.

/// `WNF_SHEL_QUIETHOURS_ACTIVE_PROFILE_CHANGED`, undocumented. Source:
/// <https://gist.github.com/riverar/980120d7e3a13ed8b1d665cf974c8e31>
const WNF_QUIET_HOURS: u64 = 0x0D83_063E_A3BF_1C75;

// No Win32 header declares the WNF calls; ntdll exports them.
windows_link::link!("ntdll.dll" "system" fn NtQueryWnfStateData(state: *const u64, type_id: *const core::ffi::c_void, scope: *const core::ffi::c_void, stamp: *mut u32, buffer: *mut core::ffi::c_void, size: *mut u32) -> i32);

/// Whether do-not-disturb is on; `None` when the state cannot be read.
pub(super) fn read() -> Option<bool> {
    let mut profile = 0u32;
    let mut size = size_of::<u32>() as u32;
    let mut stamp = 0u32;
    // SAFETY: the buffer is a u32 of `size` bytes and every pointer is ours and lives across
    // the call; null type id and scope are what the published callers pass.
    let status = unsafe {
        NtQueryWnfStateData(
            &WNF_QUIET_HOURS,
            std::ptr::null(),
            std::ptr::null(),
            &mut stamp,
            (&mut profile as *mut u32).cast(),
            &mut size,
        )
    };
    (status == 0 && size == size_of::<u32>() as u32).then(|| quiet_on(profile))
}

/// Whether a quiet-hours profile means do-not-disturb is on: 0 is off, any other profile
/// (priority only, alarms only) silences notifications.
pub(super) fn quiet_on(profile: u32) -> bool {
    profile != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn any_profile_but_zero_is_on() {
        assert!(!quiet_on(0));
        assert!(quiet_on(1));
        assert!(quiet_on(2));
    }
}
