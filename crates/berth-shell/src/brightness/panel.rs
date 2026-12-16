//! Brightness of a built-in panel (a laptop's), read and set through WMI.
//!
//! Such a panel does not speak DDC/CI: its backlight belongs to the graphics driver, which
//! Windows exposes as the classes `WmiMonitorBrightness` and `WmiMonitorBrightnessMethods`
//! of `root\wmi`. Values are percentages. No administrator right is needed. Only the
//! brightness thread calls this module: every call waits for WMI. Sources:
//! <https://learn.microsoft.com/windows/win32/wmicoreprov/wmimonitorbrightness>,
//! <https://learn.microsoft.com/windows/win32/wmicoreprov/wmisetbrightness-method-in-class-wmimonitorbrightnessmethods>.

use windows::core::{w, Error, IUnknown, Param, Result, BSTR, HRESULT, PCWSTR};
use windows::Win32::System::Com::{
    CoCreateInstance, CoSetProxyBlanket, CLSCTX_INPROC_SERVER, EOAC_NONE, RPC_C_AUTHN_LEVEL_CALL,
    RPC_C_IMP_LEVEL_IMPERSONATE,
};
use windows::Win32::System::Rpc::{RPC_C_AUTHN_WINNT, RPC_C_AUTHZ_NONE};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::System::Wmi::{
    IWbemClassObject, IWbemLocator, IWbemServices, WbemLocator, WBEM_E_NOT_FOUND,
    WBEM_FLAG_FORWARD_ONLY, WBEM_FLAG_RETURN_IMMEDIATELY, WBEM_FLAG_RETURN_WBEM_COMPLETE,
};

use super::BrightnessReading;
use crate::com::Apartment;

/// Longest wait for one WMI row, so that a stuck provider does not hold the thread.
const ROW_TIMEOUT_MS: i32 = 2_000;

/// The brightness of the screen `monitor` (a [`crate::Monitor::id`]) when it is a built-in
/// panel that is on; `None` for any other screen, or when WMI does not answer.
pub(super) fn read(monitor: &str) -> Option<BrightnessReading> {
    let _com = Apartment::mta();
    let services = connect().ok()?;
    let row = row_of(&services, "WmiMonitorBrightness", monitor).ok()??;
    let current = u32::try_from(&property(&row, w!("CurrentBrightness")).ok()?).ok()?;
    Some(BrightnessReading::Raw {
        min: 0,
        current,
        max: 100,
    })
}

/// Sets the built-in panel `monitor` to `percent`.
///
/// # Errors
/// Fails when `monitor` is no longer a panel that is on, or when WMI does not answer or
/// refuses the value.
pub(super) fn write(monitor: &str, percent: u32) -> Result<()> {
    const CLASS: &str = "WmiMonitorBrightnessMethods";
    let _com = Apartment::mta();
    let services = connect()?;
    let row = row_of(&services, CLASS, monitor)?.ok_or_else(missing)?;
    let path = BSTR::try_from(&property(&row, w!("__PATH"))?)?;
    let percent = u8::try_from(percent.min(100)).unwrap_or(100);
    // SAFETY: calls on live interfaces; the out-pointers are locals that outlive each call,
    // and the VARIANTs carry the types WMI asks for: VT_I4 for a uint32, VT_UI1 for a uint8.
    // Source: <https://learn.microsoft.com/windows/win32/wmisdk/numbers>
    unsafe {
        let mut class = None;
        services.GetObject(
            &BSTR::from(CLASS),
            WBEM_FLAG_RETURN_WBEM_COMPLETE,
            None,
            Some(&mut class),
            None,
        )?;
        let mut signature = None;
        class.ok_or_else(missing)?.GetMethod(
            w!("WmiSetBrightness"),
            0,
            &mut signature,
            &mut None,
        )?;
        let arguments = signature.ok_or_else(missing)?.SpawnInstance(0)?;
        arguments.Put(w!("Timeout"), 0, &VARIANT::from(0i32), 0)?;
        arguments.Put(w!("Brightness"), 0, &VARIANT::from(percent), 0)?;
        services.ExecMethod(
            &path,
            &BSTR::from("WmiSetBrightness"),
            WBEM_FLAG_RETURN_WBEM_COMPLETE,
            None,
            &arguments,
            None,
            None,
        )
    }
}

/// WMI has no such object.
fn missing() -> Error {
    Error::from_hresult(HRESULT(WBEM_E_NOT_FOUND.0))
}

/// Opens `root\wmi` on this machine.
fn connect() -> Result<IWbemServices> {
    let empty = BSTR::new();
    // SAFETY: plain COM calls on a thread that joined an apartment; the strings are locals.
    let services = unsafe {
        let locator: IWbemLocator = CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER)?;
        locator.ConnectServer(
            &BSTR::from(r"root\wmi"),
            &empty,
            &empty,
            &empty,
            0,
            &empty,
            None,
        )?
    };
    impersonate(&services)?;
    Ok(services)
}

/// Lets WMI act as the user on calls through `proxy`, which its providers require. It is
/// set per proxy: the process-wide default belongs to the application, not to this module.
/// `proxy` must be the interface that will be called, passed as it is and not `cast`:
/// the settings belong to one interface pointer, and a cast gives another one (the query
/// then fails with `WBEM_E_ACCESS_DENIED`).
/// Source: <https://learn.microsoft.com/windows/win32/wmisdk/setting-the-security-levels-on-a-wmi-connection>
fn impersonate(proxy: impl Param<IUnknown>) -> Result<()> {
    // SAFETY: `proxy` is a live interface; the null name and identity mean the defaults.
    unsafe {
        CoSetProxyBlanket(
            proxy,
            RPC_C_AUTHN_WINNT,
            RPC_C_AUTHZ_NONE,
            PCWSTR::null(),
            RPC_C_AUTHN_LEVEL_CALL,
            RPC_C_IMP_LEVEL_IMPERSONATE,
            None,
            EOAC_NONE,
        )
    }
}

/// The instance of `class` that stands for the screen `monitor` and is on, if any.
fn row_of(
    services: &IWbemServices,
    class: &str,
    monitor: &str,
) -> Result<Option<IWbemClassObject>> {
    let query = format!("SELECT * FROM {class} WHERE Active = TRUE");
    // SAFETY: a call on a live interface with local strings.
    let rows = unsafe {
        services.ExecQuery(
            &BSTR::from("WQL"),
            &BSTR::from(query),
            WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
            None,
        )?
    };
    impersonate(&rows)?;
    loop {
        let mut row = [None];
        let mut count = 0u32;
        // SAFETY: `row` holds the one entry asked for; `count` is a local.
        unsafe { rows.Next(ROW_TIMEOUT_MS, &mut row, &mut count) }.ok()?;
        let [Some(row)] = row else {
            return Ok(None);
        };
        let name = BSTR::try_from(&property(&row, w!("InstanceName"))?)?;
        if is_instance_of(&name.to_string(), monitor) {
            return Ok(Some(row));
        }
    }
}

/// Reads one property of a WMI object.
fn property(object: &IWbemClassObject, name: PCWSTR) -> Result<VARIANT> {
    let mut value = VARIANT::default();
    // SAFETY: `name` is a NUL-terminated literal; `value` is an empty local VARIANT that
    // clears itself when dropped.
    unsafe { object.Get(name, 0, &mut value, None, None)? };
    Ok(value)
}

/// Whether the WMI instance `instance` is the screen `monitor` (a [`crate::Monitor::id`]).
///
/// Both name the same device: WMI as `DISPLAY\<model>\<uid>_<n>`, the interface path as
/// `\\?\DISPLAY#<model>#<uid>#{<class>}`.
fn is_instance_of(instance: &str, monitor: &str) -> bool {
    let device = monitor
        .strip_prefix(r"\\?\")
        .and_then(|path| path.rsplit_once("#{"))
        .map(|(device, _)| device.replace('#', r"\"));
    let instance = instance.rsplit_once('_').map(|(device, _)| device);
    matches!((device, instance), (Some(d), Some(i)) if d.eq_ignore_ascii_case(i))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Both names of one laptop panel, as read on a ThinkPad X1 2-in-1 Gen 9.
    const MONITOR: &str =
        r"\\?\DISPLAY#LEN403A#4&2e5b62d1&0&UID8388688#{e6f07b5f-ee97-4a90-b076-33f57bf4eaa7}";
    const INSTANCE: &str = r"DISPLAY\LEN403A\4&2e5b62d1&0&UID8388688_0";

    #[test]
    fn the_wmi_instance_of_a_screen_is_recognized() {
        assert!(is_instance_of(INSTANCE, MONITOR));
    }

    #[test]
    fn letter_case_does_not_matter() {
        assert!(is_instance_of(&INSTANCE.to_uppercase(), MONITOR));
    }

    #[test]
    fn another_screen_is_not_taken_for_the_panel() {
        let external =
            r"\\?\DISPLAY#AOCB403#8&1808c0c6&0&UID256#{e6f07b5f-ee97-4a90-b076-33f57bf4eaa7}";
        assert!(!is_instance_of(INSTANCE, external));
        assert!(!is_instance_of(
            r"DISPLAY\AOCB403\8&1808c0c6&0&UID2560_0",
            external
        ));
    }

    #[test]
    fn a_gdi_name_matches_no_instance() {
        assert!(!is_instance_of(INSTANCE, r"\\.\DISPLAY1"));
        assert!(!is_instance_of("", ""));
    }
}
