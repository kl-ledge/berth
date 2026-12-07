//! Volume and mute of the default output and the registrations that announce changes; it
//! also sets the volume and the default output. Listing the outputs is in `outputs`.
//!
//! It follows the default render device for the console role; it does not touch apps' own
//! volumes. COM objects here belong to the status thread (MTA); the two callbacks run on COM
//! threads and only post a notice and set a flag.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use windows::core::{implement, Result, PCWSTR};
use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::Media::Audio::Endpoints::{
    IAudioEndpointVolume, IAudioEndpointVolumeCallback, IAudioEndpointVolumeCallback_Impl,
};
use windows::Win32::Media::Audio::{
    eConsole, eRender, EDataFlow, ERole, IMMDeviceEnumerator, IMMNotificationClient,
    IMMNotificationClient_Impl, MMDeviceEnumerator, AUDIO_VOLUME_NOTIFICATION_DATA, DEVICE_STATE,
};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};

use super::{outputs, policy, AudioOutput};
use crate::log::log_line;

/// Posts a notice to the status thread; shared by both callbacks.
type Notice = Arc<dyn Fn() + Send + Sync>;

/// Volume or mute changed on the bound endpoint.
#[implement(IAudioEndpointVolumeCallback)]
struct VolumeCallback(Notice);

impl IAudioEndpointVolumeCallback_Impl for VolumeCallback_Impl {
    fn OnNotify(&self, _: *mut AUDIO_VOLUME_NOTIFICATION_DATA) -> Result<()> {
        (self.0)();
        Ok(())
    }
}

/// The default output changed or a device came or went: the endpoint must be bound again.
#[implement(IMMNotificationClient)]
struct DeviceCallback {
    notice: Notice,
    rebind: Arc<AtomicBool>,
}

impl DeviceCallback {
    fn changed(&self) -> Result<()> {
        self.rebind.store(true, Ordering::Release);
        (self.notice)();
        Ok(())
    }
}

impl IMMNotificationClient_Impl for DeviceCallback_Impl {
    fn OnDeviceStateChanged(&self, _: &PCWSTR, _: DEVICE_STATE) -> Result<()> {
        self.changed()
    }
    fn OnDeviceAdded(&self, _: &PCWSTR) -> Result<()> {
        self.changed()
    }
    fn OnDeviceRemoved(&self, _: &PCWSTR) -> Result<()> {
        self.changed()
    }
    fn OnDefaultDeviceChanged(&self, flow: EDataFlow, _: ERole, _: &PCWSTR) -> Result<()> {
        if flow == eRender {
            self.changed()?;
        }
        Ok(())
    }
    fn OnPropertyValueChanged(&self, _: &PCWSTR, _: &PROPERTYKEY) -> Result<()> {
        Ok(())
    }
}

/// The endpoint volume interface and the callback registered on it.
struct Bound {
    volume: IAudioEndpointVolume,
    callback: IAudioEndpointVolumeCallback,
}

impl Drop for Bound {
    fn drop(&mut self) {
        // SAFETY: `callback` was registered on `volume` and is unregistered once; failing
        // for a device that is gone is harmless.
        let _ = unsafe { self.volume.UnregisterControlChangeNotify(&self.callback) };
    }
}

/// The audio side of the watcher.
pub(super) struct Audio {
    enumerator: IMMDeviceEnumerator,
    client: IMMNotificationClient,
    rebind: Arc<AtomicBool>,
    notice: Notice,
    bound: Option<Bound>,
}

impl Audio {
    /// Creates the enumerator, listens for device changes and binds the default output.
    ///
    /// # Errors
    /// Fails when the device enumerator is not available; having no output is not an error.
    pub(super) fn new(notice: Notice) -> Result<Audio> {
        // SAFETY: plain COM creation on a thread that joined the MTA.
        let enumerator: IMMDeviceEnumerator =
            unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }?;
        let rebind = Arc::new(AtomicBool::new(true));
        let client: IMMNotificationClient = DeviceCallback {
            notice: notice.clone(),
            rebind: rebind.clone(),
        }
        .into();
        // SAFETY: `client` is a live COM object, unregistered in `Drop`.
        unsafe { enumerator.RegisterEndpointNotificationCallback(&client) }?;
        Ok(Audio {
            enumerator,
            client,
            rebind,
            notice,
            bound: None,
        })
    }

    /// Volume in percent and mute of the default output; `None` without one.
    pub(super) fn read(&mut self) -> Option<(u8, bool)> {
        let volume = &self.bound()?.volume;
        // SAFETY: plain COM calls on a live interface.
        let read = unsafe {
            volume
                .GetMasterVolumeLevelScalar()
                .and_then(|v| volume.GetMute().map(|m| (v, m.as_bool())))
        };
        match read {
            Ok((scalar, muted)) => Some(((scalar.clamp(0.0, 1.0) * 100.0).round() as u8, muted)),
            Err(_) => {
                // The device went away between the notice and the read.
                self.bound = None;
                None
            }
        }
    }

    /// Active outputs in Windows' enumeration order, the default one marked.
    pub(super) fn outputs(&self) -> Vec<AudioOutput> {
        outputs::list(&self.enumerator)
    }

    /// Sets the default output's volume to `percent` (over 100 counts as 100), and unmutes
    /// it when raising it from mute. Without an output it does nothing.
    pub(super) fn set_volume(&mut self, percent: u8) {
        let Some(bound) = self.bound() else {
            log_line("status: volume not set, no output");
            return;
        };
        let volume = &bound.volume;
        // SAFETY: plain COM calls on a live interface; a null event context is allowed.
        let set = unsafe {
            volume
                .SetMasterVolumeLevelScalar(volume_scalar_of(percent), std::ptr::null())
                .and_then(|()| volume.GetMute())
                .and_then(|muted| {
                    if unmute_needed(muted.as_bool(), percent) {
                        volume.SetMute(false, std::ptr::null())
                    } else {
                        Ok(())
                    }
                })
        };
        if let Err(error) = set {
            log_line(&format!("status: volume not set: {error}"));
            self.bound = None;
        }
    }

    /// Makes `id` the default output; an id that is not an active output is logged and
    /// ignored.
    pub(super) fn set_output(&mut self, id: &str) {
        if !self.outputs().iter().any(|output| output.id == id) {
            log_line(&format!("status: unknown audio output {id}"));
            return;
        }
        match policy::set_default_output(id) {
            // Bind the new default at the next read without waiting for Windows' notice.
            Ok(()) => self.rebind.store(true, Ordering::Release),
            Err(error) => log_line(&format!("status: default output not set: {error}")),
        }
    }

    /// The default output's binding, made again after a device notice or a failure.
    fn bound(&mut self) -> Option<&Bound> {
        if self.rebind.swap(false, Ordering::AcqRel) {
            self.bound = None;
        }
        if self.bound.is_none() {
            self.bound = self.bind();
        }
        self.bound.as_ref()
    }

    fn bind(&self) -> Option<Bound> {
        // SAFETY: plain COM calls; the callback is stored with the interface it is
        // registered on and unregistered with it.
        unsafe {
            let device = self
                .enumerator
                .GetDefaultAudioEndpoint(eRender, eConsole)
                .ok()?;
            let volume: IAudioEndpointVolume = device.Activate(CLSCTX_ALL, None).ok()?;
            let callback: IAudioEndpointVolumeCallback = VolumeCallback(self.notice.clone()).into();
            volume.RegisterControlChangeNotify(&callback).ok()?;
            Some(Bound { volume, callback })
        }
    }
}

/// The endpoint scalar (0.0 to 1.0) for a volume in percent; over 100 counts as 100.
fn volume_scalar_of(percent: u8) -> f32 {
    f32::from(percent.min(100)) / 100.0
}

/// Whether setting the volume to `percent` must also unmute: only when raising a muted
/// output, so that dragging the slider to zero keeps it muted.
fn unmute_needed(muted: bool, percent: u8) -> bool {
    muted && percent > 0
}

impl Drop for Audio {
    fn drop(&mut self) {
        self.bound = None;
        // SAFETY: registered in `new`, unregistered once.
        let _ = unsafe {
            self.enumerator
                .UnregisterEndpointNotificationCallback(&self.client)
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn volume_scalar_of_clamps_to_one() {
        assert_eq!(volume_scalar_of(100), 1.0);
        assert_eq!(volume_scalar_of(150), 1.0);
        assert!((volume_scalar_of(37) - 0.37).abs() < 1e-6);
    }

    #[test]
    fn unmute_needed_only_when_raising_a_muted_output() {
        assert!(unmute_needed(true, 10));
        assert!(!unmute_needed(true, 0));
        assert!(!unmute_needed(false, 10));
    }
}
