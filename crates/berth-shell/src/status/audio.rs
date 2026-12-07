//! Volume and mute of the default output, with the registrations that announce changes.
//!
//! It follows the default render device for the console role; it does not touch other
//! devices or apps' own volumes. COM objects here belong to the status thread (MTA); the two
//! callbacks run on COM threads and only post a notice and set a flag.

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
        if self.rebind.swap(false, Ordering::AcqRel) {
            self.bound = None;
        }
        if self.bound.is_none() {
            self.bound = self.bind();
        }
        let volume = &self.bound.as_ref()?.volume;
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
