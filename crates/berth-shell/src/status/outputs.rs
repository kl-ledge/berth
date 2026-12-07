//! The list of active audio outputs, with their endpoint id and friendly name.
//!
//! It only lists; choosing the default output is in `policy`.

use windows::core::{Result, PWSTR};
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Media::Audio::{
    eConsole, eRender, IMMDevice, IMMDeviceEnumerator, DEVICE_STATE_ACTIVE,
};
use windows::Win32::System::Com::{CoTaskMemFree, STGM_READ};

use super::AudioOutput;
use crate::log::log_line;

/// Active outputs in Windows' enumeration order, the default one marked. An output whose id
/// or name cannot be read is left out and logged; the list is empty when it cannot be
/// enumerated at all.
pub(super) fn list(enumerator: &IMMDeviceEnumerator) -> Vec<AudioOutput> {
    // SAFETY: plain COM calls on the status thread, which joined the MTA.
    let devices = unsafe {
        enumerator
            .EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)
            .and_then(|devices| devices.GetCount().map(|count| (devices, count)))
    };
    let (devices, count) = match devices {
        Ok(listed) => listed,
        Err(error) => {
            log_line(&format!("status: audio outputs not listed: {error}"));
            return Vec::new();
        }
    };
    // SAFETY: as above.
    let default = unsafe { enumerator.GetDefaultAudioEndpoint(eRender, eConsole) }
        .ok()
        .and_then(|device| device_id(&device));
    (0..count)
        .filter_map(|i| {
            // SAFETY: `i` is below the collection's count.
            let device = unsafe { devices.Item(i) }.ok()?;
            let Some(id) = device_id(&device) else {
                log_line("status: an audio output has no id");
                return None;
            };
            let name = match friendly_name(&device) {
                Ok(name) => name,
                Err(error) => {
                    log_line(&format!("status: audio output {id} has no name: {error}"));
                    return None;
                }
            };
            let default = default.as_deref() == Some(id.as_str());
            Some(AudioOutput { id, name, default })
        })
        .collect()
}

/// The name the Sound settings show for `device`.
fn friendly_name(device: &IMMDevice) -> Result<String> {
    // SAFETY: plain COM calls on a live device; the PROPVARIANT is owned and freed by its
    // wrapper.
    unsafe {
        Ok(device
            .OpenPropertyStore(STGM_READ)?
            .GetValue(&PKEY_Device_FriendlyName)?
            .to_string())
    }
}

/// The endpoint id of `device`; `None` when Windows does not give it.
fn device_id(device: &IMMDevice) -> Option<String> {
    // SAFETY: `GetId` returns a string allocated with CoTaskMemAlloc that the caller frees.
    // Source: <https://learn.microsoft.com/windows/win32/api/mmdeviceapi/nf-mmdeviceapi-immdevice-getid>
    unsafe {
        let raw: PWSTR = device.GetId().ok()?;
        let id = raw.to_string().ok();
        CoTaskMemFree(Some(raw.0 as *const _));
        id
    }
}
