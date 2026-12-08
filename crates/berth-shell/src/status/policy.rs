//! The default audio output, set through Windows' undocumented `IPolicyConfig`.
//!
//! Windows has no public API to choose the default endpoint; the Sound settings use this
//! interface, and so do tools such as EarTrumpet. It only sets the default; it does not
//! check that the id names an active output (the caller does).
//!
//! Declaration and identifiers from EarTrumpet, `IPolicyConfigWin7` (the interface id used
//! from Windows 7 and again since Windows 10 RS1) and `PolicyConfigClient`:
//! <https://github.com/File-New-Project/EarTrumpet/blob/master/EarTrumpet/Interop/MMDeviceAPI/IPolicyConfig.cs>

#![allow(non_snake_case)]

use windows::core::{IUnknown, IUnknown_Vtbl, Result, GUID, HRESULT, PCWSTR};
use windows::Win32::Media::Audio::{eCommunications, eConsole, eMultimedia, ERole};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};

/// `PolicyConfigClient`, the coclass that implements [`IPolicyConfig`].
const POLICY_CONFIG_CLIENT: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);

/// Only `SetDefaultEndpoint` is called. The ten methods before it are declared to keep its
/// slot in the vtable; their signatures do not matter since they are never called.
#[windows_core::interface("f8679f50-850a-41cf-9c72-430f290290c8")]
unsafe trait IPolicyConfig: IUnknown {
    unsafe fn GetMixFormat(&self) -> HRESULT;
    unsafe fn GetDeviceFormat(&self) -> HRESULT;
    unsafe fn ResetDeviceFormat(&self) -> HRESULT;
    unsafe fn SetDeviceFormat(&self) -> HRESULT;
    unsafe fn GetProcessingPeriod(&self) -> HRESULT;
    unsafe fn SetProcessingPeriod(&self) -> HRESULT;
    unsafe fn GetShareMode(&self) -> HRESULT;
    unsafe fn SetShareMode(&self) -> HRESULT;
    unsafe fn GetPropertyValue(&self) -> HRESULT;
    unsafe fn SetPropertyValue(&self) -> HRESULT;
    unsafe fn SetDefaultEndpoint(&self, id: PCWSTR, role: ERole) -> HRESULT;
}

/// Makes the endpoint `id` the default output for every role, as the Sound settings do.
///
/// Must run on a thread that joined COM.
///
/// # Errors
/// Fails when the coclass cannot be created or Windows refuses the endpoint.
pub(super) fn set_default_output(id: &str) -> Result<()> {
    let wide: Vec<u16> = id.encode_utf16().chain(Some(0)).collect();
    // SAFETY: COM creation on a thread that joined COM; `wide` is NUL-terminated and
    // outlives the calls that read it.
    unsafe {
        let policy: IPolicyConfig = CoCreateInstance(&POLICY_CONFIG_CLIENT, None, CLSCTX_ALL)?;
        for role in [eConsole, eMultimedia, eCommunications] {
            policy
                .SetDefaultEndpoint(PCWSTR(wide.as_ptr()), role)
                .ok()?;
        }
    }
    Ok(())
}
