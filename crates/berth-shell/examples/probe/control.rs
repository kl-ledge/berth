//! `--control`: what the control center reads, printed once. Audio outputs and the default
//! one, the radios, the theme, the Windows accent palette, the do-not-disturb state and each
//! screen's DDC/CI brightness with the time each read took.
//!
//! It only reads, except with `--write-dnd` (switches do not disturb, reads it back, then
//! switches it back) and `--write-brightness` (writes each screen's current brightness
//! back unchanged).

use std::time::Instant;

use windows::core::PCWSTR;
use windows::Devices::Radios::{Radio, RadioAccessStatus};
use windows::Win32::Devices::Display::{
    DestroyPhysicalMonitors, GetMonitorBrightness, GetNumberOfPhysicalMonitorsFromHMONITOR,
    GetPhysicalMonitorsFromHMONITOR, SetMonitorBrightness, PHYSICAL_MONITOR,
};
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Foundation::{LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{EnumDisplayMonitors, HDC, HMONITOR};
use windows::Win32::Media::Audio::{
    eConsole, eRender, IMMDeviceEnumerator, MMDeviceEnumerator, DEVICE_STATE_ACTIVE,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED, STGM_READ,
};
use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};

/// `WNF_SHEL_QUIETHOURS_ACTIVE_PROFILE_CHANGED`. Source:
/// <https://gist.github.com/riverar/980120d7e3a13ed8b1d665cf974c8e31>
const WNF_QUIET_HOURS: u64 = 0x0D83_063E_A3BF_1C75;

windows_link::link!("ntdll.dll" "system" fn NtQueryWnfStateData(state: *const u64, type_id: *const core::ffi::c_void, scope: *const core::ffi::c_void, stamp: *mut u32, buffer: *mut core::ffi::c_void, size: *mut u32) -> i32);
windows_link::link!("ntdll.dll" "system" fn NtUpdateWnfStateData(state: *const u64, buffer: *const core::ffi::c_void, length: u32, type_id: *const core::ffi::c_void, scope: *const core::ffi::c_void, match_stamp: u32, check_stamp: u32) -> i32);

pub fn run() -> std::io::Result<()> {
    // SAFETY: joins the MTA for this probe thread.
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    outputs();
    radios();
    theme();
    accent();
    let write_dnd = std::env::args().any(|a| a == "--write-dnd");
    dnd(write_dnd);
    brightness(std::env::args().any(|a| a == "--write-brightness"));
    Ok(())
}

fn outputs() {
    // SAFETY: plain COM calls on the probe thread, which joined the MTA.
    let result = unsafe {
        (|| -> windows::core::Result<()> {
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let default = enumerator.GetDefaultAudioEndpoint(eRender, eConsole)?;
            let default_id = default.GetId()?.to_string()?;
            let devices = enumerator.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
            let started = Instant::now();
            for i in 0..devices.GetCount()? {
                let device = devices.Item(i)?;
                let id = device.GetId()?.to_string()?;
                let store = device.OpenPropertyStore(STGM_READ)?;
                let name = store.GetValue(&PKEY_Device_FriendlyName)?;
                let mark = if id == default_id { "*" } else { " " };
                println!("output {mark} {name} [{id}]");
            }
            println!("outputs listed in {} ms", started.elapsed().as_millis());
            Ok(())
        })()
    };
    if let Err(e) = result {
        println!("outputs: {e}");
    }
}

fn radios() {
    let result = (|| -> windows::core::Result<()> {
        let access = Radio::RequestAccessAsync()?.join()?;
        println!(
            "radio access {access:?} (allowed = {:?})",
            RadioAccessStatus::Allowed
        );
        let radios = Radio::GetRadiosAsync()?.join()?;
        for radio in radios {
            println!(
                "radio {:?} {:?} {}",
                radio.Kind()?,
                radio.State()?,
                radio.Name()?
            );
        }
        Ok(())
    })();
    if let Err(e) = result {
        println!("radios: {e}");
    }
}

fn dword(value: PCWSTR) -> Option<u32> {
    let mut data = 0u32;
    let mut size = 4u32;
    // SAFETY: `data` and `size` live across the call and match RRF_RT_REG_DWORD.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            windows::core::w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            value,
            RRF_RT_REG_DWORD,
            None,
            Some((&mut data as *mut u32).cast()),
            Some(&mut size),
        )
    };
    status.is_ok().then_some(data)
}

fn theme() {
    println!(
        "theme AppsUseLightTheme={:?} SystemUsesLightTheme={:?}",
        dword(windows::core::w!("AppsUseLightTheme")),
        dword(windows::core::w!("SystemUsesLightTheme"))
    );
}

fn accent() {
    const SLOTS: [&str; 8] = [
        "Light3", "Light2", "Light1", "Accent", "Dark1", "Dark2", "Dark3", "unused",
    ];
    match berth_shell::accent_palette() {
        Ok(palette) => {
            for (name, [r, g, b]) in SLOTS.iter().zip(palette) {
                println!("accent {name:<7} #{r:02x}{g:02x}{b:02x}");
            }
        }
        Err(e) => println!("accent: {e}"),
    }
}

fn read_quiet() -> Option<(u32, u32)> {
    let mut profile = 0u32;
    let mut size = 4u32;
    let mut stamp = 0u32;
    // SAFETY: the buffer is a u32 of `size` bytes; the other pointers are null or ours.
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
    println!("dnd read status {status:#x} size {size} stamp {stamp}");
    (status == 0).then_some((profile, stamp))
}

fn write_quiet(profile: u32) -> i32 {
    // SAFETY: the buffer is a u32 that lives across the call.
    unsafe {
        NtUpdateWnfStateData(
            &WNF_QUIET_HOURS,
            (&profile as *const u32).cast(),
            4,
            std::ptr::null(),
            std::ptr::null(),
            0,
            0,
        )
    }
}

fn dnd(write: bool) {
    let Some((profile, _)) = read_quiet() else {
        println!("dnd: unreadable");
        return;
    };
    println!("dnd profile {profile}");
    if write {
        let other = if profile == 0 { 1 } else { 0 };
        println!("dnd write {other}: {:#x}", write_quiet(other));
        std::thread::sleep(std::time::Duration::from_secs(12));
        println!("dnd after write: {:?}", read_quiet());
        println!("dnd restore {profile}: {:#x}", write_quiet(profile));
        std::thread::sleep(std::time::Duration::from_secs(1));
        println!("dnd after restore: {:?}", read_quiet());
    }
}

fn brightness(write: bool) {
    let mut handles: Vec<HMONITOR> = Vec::new();
    unsafe extern "system" fn collect(
        monitor: HMONITOR,
        _: HDC,
        _: *mut RECT,
        data: LPARAM,
    ) -> windows::core::BOOL {
        // SAFETY: `data` is the Vec passed below, alive for the enumeration.
        unsafe { (*(data.0 as *mut Vec<HMONITOR>)).push(monitor) };
        true.into()
    }
    // SAFETY: `collect` only pushes into `handles`, which outlives the call.
    let _ = unsafe {
        EnumDisplayMonitors(
            None,
            None,
            Some(collect),
            LPARAM(&mut handles as *mut _ as isize),
        )
    };
    for monitor in handles {
        let started = Instant::now();
        let mut count = 0u32;
        // SAFETY: plain dxva2 calls; the physical handles are destroyed below.
        unsafe {
            if GetNumberOfPhysicalMonitorsFromHMONITOR(monitor, &mut count).is_err() || count == 0 {
                println!("screen {monitor:?}: no physical monitor");
                continue;
            }
            let mut physical = vec![PHYSICAL_MONITOR::default(); count as usize];
            if GetPhysicalMonitorsFromHMONITOR(monitor, &mut physical).is_err() {
                println!("screen {monitor:?}: physical monitors not read");
                continue;
            }
            for p in &physical {
                let description = p.szPhysicalMonitorDescription;
                let name = String::from_utf16_lossy(&description);
                let (mut min, mut cur, mut max) = (0u32, 0u32, 0u32);
                let ok =
                    GetMonitorBrightness(p.hPhysicalMonitor, &mut min, &mut cur, &mut max) != 0;
                println!(
                    "screen {monitor:?} {}: ok={ok} min={min} cur={cur} max={max} in {} ms",
                    name.trim_end_matches('\0'),
                    started.elapsed().as_millis()
                );
                if ok && write {
                    let t = Instant::now();
                    let set = SetMonitorBrightness(p.hPhysicalMonitor, cur) != 0;
                    println!(
                        "  wrote {cur} back: {set} in {} ms",
                        t.elapsed().as_millis()
                    );
                }
            }
            let _ = DestroyPhysicalMonitors(&physical);
        }
    }
}
