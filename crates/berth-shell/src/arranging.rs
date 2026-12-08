//! Windows' own window arrangement (Snap): reading it, and switching it for the session.
//!
//! Berth turns it off while it places windows itself, and the guard gives it back
//! ([`crate::RestoreAction::WindowArranging`]). Writes leave the user profile alone: they
//! omit `SPIF_UPDATEINIFILE`, so the change lasts for the session only.
//! Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-systemparametersinfow>
//!
//! It decides nothing about when to switch: the app does.

use std::ffi::c_void;

use windows::core::BOOL;
use windows::Win32::UI::WindowsAndMessaging::{
    SystemParametersInfoW, SPIF_SENDCHANGE, SPI_GETWINARRANGING, SPI_SETWINARRANGING,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
};

use crate::log::log_line;

/// Whether Windows' window arrangement (snapping a dragged window to an edge, Win+arrows)
/// is on; `None` when Windows will not say.
pub fn window_arranging() -> Option<bool> {
    let mut on = BOOL::default();
    // SPI_GETWINARRANGING: pvParam points to a BOOL that receives the state.
    // Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-systemparametersinfow>
    // SAFETY: `on` is a BOOL owned by this frame and outlives the call.
    let read = unsafe {
        SystemParametersInfoW(
            SPI_GETWINARRANGING,
            0,
            Some(&mut on as *mut BOOL as *mut c_void),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    match read {
        Ok(()) => Some(on.as_bool()),
        Err(error) => {
            log_line(&format!("arranging: cannot read it: {error}"));
            None
        }
    }
}

/// Turns Windows' window arrangement on or off for this session, and tells top-level
/// windows (`WM_SETTINGCHANGE`); returns whether Windows accepted. Writing the value it
/// already has is harmless, so the guard may apply it twice.
pub fn set_window_arranging(on: bool) -> bool {
    // SPI_SETWINARRANGING takes the state as the value of pvParam itself, not through a
    // pointer. uiParam carries it too, as other boolean SPI_SET* actions read it there;
    // the unused one is ignored. No SPIF_UPDATEINIFILE: the profile keeps the user's value
    // (Ruling 13).
    // Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-systemparametersinfow>
    // SAFETY: pvParam is a plain value that Windows does not dereference for this action.
    let written = unsafe {
        SystemParametersInfoW(
            SPI_SETWINARRANGING,
            u32::from(on),
            Some(usize::from(on) as *mut c_void),
            SPIF_SENDCHANGE,
        )
    };
    if let Err(error) = &written {
        log_line(&format!("arranging: cannot set it to {on}: {error}"));
    }
    written.is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arranging_can_be_read() {
        assert!(window_arranging().is_some());
    }

    /// Puts the machine's value back when dropped, even after a failed assertion.
    struct PutBack(bool);

    impl Drop for PutBack {
        fn drop(&mut self) {
            set_window_arranging(self.0);
        }
    }

    /// Writes the machine's real setting: run by hand on the bench only
    /// (`cargo test -p berth-shell arranging -- --ignored`), never by `tools/check.sh`.
    #[test]
    #[ignore = "toggles the owner's snap setting; run by hand on the bench"]
    fn arranging_can_be_read_written_and_put_back() {
        let before = window_arranging().expect("readable");
        let _put_back = PutBack(before);
        assert!(set_window_arranging(!before));
        assert_eq!(window_arranging(), Some(!before));
        assert!(set_window_arranging(before));
        assert_eq!(window_arranging(), Some(before));
    }
}
