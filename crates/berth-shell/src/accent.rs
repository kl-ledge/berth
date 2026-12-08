//! The accent: user32's undocumented `SetWindowCompositionAttribute` with
//! `WCA_ACCENT_POLICY`, the blur Windows 10 introduced before system backdrops. First a
//! trial for the dock's plate (ADR 0007): DWM's acrylic system backdrop keeps a luminosity
//! layer of its own, dark in the dark theme, that no tint above it lightens; the accent's
//! acrylic is tinted by a colour of the caller's choosing, down to fully clear, and its
//! plain blur has no tint at all. Unlike a system backdrop, the accent does not depend on
//! the window looking active.
//!
//! The function is looked up at run time, so a Windows without it is an error, not a
//! failure to start. Microsoft documents only its prototype and `WCA_ACCENT_POLICY`; the
//! accent policy, its states and its flag are undocumented, taken from their common use
//! by third-party programs, and may change with any Windows update. This module never
//! decides which window wears an accent, and never uses `SetWindowRgn`.
//! Source: <https://learn.microsoft.com/windows/win32/dwm/setwindowcompositionattribute>

use std::ffi::c_void;
use std::io;

use windows::core::{s, w, BOOL};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWM_WINDOW_CORNER_PREFERENCE,
};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};

use crate::glass::corner_preference;
use crate::{Corners, WindowHandle};

/// `WCA_ACCENT_POLICY` in `WINDOWCOMPOSITIONATTRIB`.
const WCA_ACCENT_POLICY: u32 = 19;
const ACCENT_DISABLED: u32 = 0;
const ACCENT_ENABLE_BLURBEHIND: u32 = 3;
const ACCENT_ENABLE_ACRYLICBLURBEHIND: u32 = 4;
/// The flag commonly used so that the acrylic accent takes `gradient` as its tint.
const ACCENT_FLAGS_TINTED: u32 = 2;

/// The blur an accent puts behind a window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Accent {
    /// Acrylic tinted by `rgba`: red, green, blue, then the tint's opacity (0 clear).
    Acrylic {
        /// The tint, red, green, blue and opacity.
        rgba: [u8; 4],
    },
    /// A plain blur, with no tint and no luminosity layer.
    Blur,
}

#[repr(C)]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct AccentPolicy {
    state: u32,
    flags: u32,
    /// `0xAABBGGRR`.
    gradient: u32,
    animation: u32,
}

#[repr(C)]
struct CompositionData {
    attribute: u32,
    data: *mut c_void,
    size: usize,
}

type SetWindowCompositionAttribute = unsafe extern "system" fn(HWND, *mut CompositionData) -> BOOL;

/// The policy that asks for `accent`, or turns the accent off (`None`).
fn policy(accent: Option<Accent>) -> AccentPolicy {
    match accent {
        None => AccentPolicy {
            state: ACCENT_DISABLED,
            ..AccentPolicy::default()
        },
        Some(Accent::Blur) => AccentPolicy {
            state: ACCENT_ENABLE_BLURBEHIND,
            ..AccentPolicy::default()
        },
        Some(Accent::Acrylic { rgba: [r, g, b, a] }) => AccentPolicy {
            state: ACCENT_ENABLE_ACRYLICBLURBEHIND,
            flags: ACCENT_FLAGS_TINTED,
            gradient: u32::from_le_bytes([r, g, b, a]),
            animation: 0,
        },
    }
}

/// Puts `accent` behind `window` with DWM's `corners`, or takes it off (`None`), which
/// gives the window its default corners back.
///
/// # Errors
/// `Unsupported` when user32 has no `SetWindowCompositionAttribute`; an error when the
/// call returns false. The corners are asked for once the accent is set; DWM refusing
/// them is no error.
pub fn set_accent(
    window: WindowHandle,
    accent: Option<Accent>,
    corners: Corners,
) -> io::Result<()> {
    let set = lookup().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::Unsupported,
            "SetWindowCompositionAttribute not found in user32",
        )
    })?;
    let mut policy = policy(accent);
    let mut data = CompositionData {
        attribute: WCA_ACCENT_POLICY,
        data: std::ptr::from_mut(&mut policy).cast(),
        size: size_of::<AccentPolicy>(),
    };
    // SAFETY: `data` and the policy it points to live for the call, with the size
    // given; a stale handle makes the call return false.
    if !unsafe { set(window.hwnd(), &mut data) }.as_bool() {
        // Not documented to set the last error: say what failed instead.
        return Err(io::Error::other(
            "SetWindowCompositionAttribute returned false",
        ));
    }
    let corner = corner_preference(accent.map(|_| corners));
    // The accent is on whatever DWM answers here: a refused corner leaves square
    // corners, which the bench measures, and must not read as a refused accent.
    // SAFETY: DWM reads the preference from a reference that lives for the call.
    let _ = unsafe {
        DwmSetWindowAttribute(
            window.hwnd(),
            DWMWA_WINDOW_CORNER_PREFERENCE,
            std::ptr::from_ref(&corner).cast(),
            size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
        )
    };
    Ok(())
}

fn lookup() -> Option<SetWindowCompositionAttribute> {
    // SAFETY: user32 is loaded in every process with windows; the name is a static
    // C string. The address is that of the exported function, whose prototype is the
    // one Microsoft documents.
    unsafe {
        let user32 = GetModuleHandleW(w!("user32.dll")).ok()?;
        let address = GetProcAddress(user32, s!("SetWindowCompositionAttribute"))?;
        Some(std::mem::transmute::<
            unsafe extern "system" fn() -> isize,
            SetWindowCompositionAttribute,
        >(address))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_acrylic_tint_is_abgr() {
        let p = policy(Some(Accent::Acrylic {
            rgba: [0x2c, 0x29, 0x24, 0x20],
        }));
        assert_eq!(p.state, ACCENT_ENABLE_ACRYLICBLURBEHIND);
        assert_eq!(p.gradient, 0x2024_292c);
        assert_eq!(p.flags, ACCENT_FLAGS_TINTED);
    }

    #[test]
    fn blur_has_no_tint_and_none_turns_it_off() {
        assert_eq!(policy(Some(Accent::Blur)).state, ACCENT_ENABLE_BLURBEHIND);
        assert_eq!(policy(Some(Accent::Blur)).gradient, 0);
        assert_eq!(policy(None).state, ACCENT_DISABLED);
    }

    #[test]
    fn an_accent_takes_the_corners_asked_and_none_gives_the_default_back() {
        use windows::Win32::Graphics::Dwm::{DWMWCP_DEFAULT, DWMWCP_DONOTROUND, DWMWCP_ROUND};
        assert_eq!(corner_preference(Some(Corners::Round)), DWMWCP_ROUND);
        assert_eq!(corner_preference(Some(Corners::Square)), DWMWCP_DONOTROUND);
        assert_eq!(corner_preference(None), DWMWCP_DEFAULT);
    }

    #[test]
    fn this_windows_has_the_function() {
        assert!(lookup().is_some());
    }

    #[test]
    fn a_plate_wears_and_drops_an_accent() {
        let plate = crate::Plate::open(WindowHandle(0)).expect("plate");
        set_accent(plate.handle(), Some(Accent::Blur), Corners::Round).expect("blur");
        set_accent(
            plate.handle(),
            Some(Accent::Acrylic {
                rgba: [0, 0, 0, 0x20],
            }),
            Corners::Square,
        )
        .expect("acrylic");
        set_accent(plate.handle(), None, Corners::Round).expect("off");
    }
}
