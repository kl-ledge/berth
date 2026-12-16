//! Windows' own window arrangement (Snap): reading it, and switching its snapping at the
//! screen edges for the session.
//!
//! Berth turns the edges off while it places windows itself, and the guard gives them back
//! ([`crate::RestoreAction::EdgeSnapping`]). It leaves the arrangement itself on: that one
//! switch also carries the restore of a maximized window dragged by its title bar
//! (`SPI_SETDRAGFROMMAXIMIZE` asks for `SPI_GETWINARRANGING` to be TRUE). Writes leave the
//! user profile alone: they omit `SPIF_UPDATEINIFILE`, so the change lasts for the session
//! only.
//! Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-systemparametersinfow>
//!
//! It decides nothing about when to switch: the app does.

use std::ffi::c_void;

use serde::{Deserialize, Serialize};
use windows::core::BOOL;
use windows::Win32::UI::WindowsAndMessaging::{
    SystemParametersInfoW, SPIF_SENDCHANGE, SPI_GETDOCKMOVING, SPI_GETSNAPSIZING,
    SPI_GETWINARRANGING, SPI_SETDOCKMOVING, SPI_SETSNAPSIZING, SPI_SETWINARRANGING,
    SYSTEM_PARAMETERS_INFO_ACTION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
};

use crate::log::log_line;

/// Windows' snapping at the screen edges: the two parts of its window arrangement that act
/// on a window the user drags or sizes to an edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EdgeSnapping {
    /// A window dragged to the top, left or right edge is docked there
    /// (`SPI_GETDOCKMOVING`).
    pub dock_moving: bool,
    /// A window sized to the top or bottom edge takes the whole height
    /// (`SPI_GETSNAPSIZING`).
    pub snap_sizing: bool,
}

impl EdgeSnapping {
    /// Both parts off: the edges are Berth's.
    pub const OFF: EdgeSnapping = EdgeSnapping {
        dock_moving: false,
        snap_sizing: false,
    };
}

/// Whether Windows' window arrangement, the switch over all of its snapping, is on; `None`
/// when Windows will not say.
pub fn window_arranging() -> Option<bool> {
    read(SPI_GETWINARRANGING, "window arrangement")
}

/// Turns Windows' window arrangement on or off for this session; returns whether Windows
/// accepted. Only the guard calls it, for a marker an older Berth left.
pub(crate) fn set_window_arranging(on: bool) -> bool {
    write(SPI_SETWINARRANGING, on, "window arrangement")
}

/// Windows' snapping at the screen edges as it is now; `None` when Windows will not say.
/// It acts only while [`window_arranging`] is on.
pub fn edge_snapping() -> Option<EdgeSnapping> {
    Some(EdgeSnapping {
        dock_moving: read(SPI_GETDOCKMOVING, "docking at the edges")?,
        snap_sizing: read(SPI_GETSNAPSIZING, "sizing to the edges")?,
    })
}

/// Sets Windows' snapping at the screen edges for this session; returns whether Windows
/// accepted both parts. Writing the values it already has is harmless, so the guard may
/// apply it twice.
pub fn set_edge_snapping(to: EdgeSnapping) -> bool {
    let moving = write(SPI_SETDOCKMOVING, to.dock_moving, "docking at the edges");
    let sizing = write(SPI_SETSNAPSIZING, to.snap_sizing, "sizing to the edges");
    moving && sizing
}

/// Reads the boolean setting of the `SPI_GET*` action `action`, called `name` in the log.
fn read(action: SYSTEM_PARAMETERS_INFO_ACTION, name: &str) -> Option<bool> {
    let mut on = BOOL::default();
    // SPI_GETWINARRANGING, SPI_GETDOCKMOVING and SPI_GETSNAPSIZING: pvParam points to a BOOL
    // that receives the state.
    // Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-systemparametersinfow>
    // SAFETY: `on` is a BOOL owned by this frame and outlives the call; the callers pass
    // only the three actions above.
    let read = unsafe {
        SystemParametersInfoW(
            action,
            0,
            Some(&mut on as *mut BOOL as *mut c_void),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    match read {
        Ok(()) => Some(on.as_bool()),
        Err(error) => {
            log_line(&format!("arranging: cannot read {name}: {error}"));
            None
        }
    }
}

/// Writes the boolean setting of the `SPI_SET*` action `action`, called `name` in the log,
/// for this session, and tells top-level windows (`WM_SETTINGCHANGE`); returns whether
/// Windows accepted.
fn write(action: SYSTEM_PARAMETERS_INFO_ACTION, on: bool, name: &str) -> bool {
    // These actions take the state as the value of pvParam itself, not through a pointer.
    // uiParam carries it too, as other boolean SPI_SET* actions read it there; the unused
    // one is ignored. No SPIF_UPDATEINIFILE: the profile keeps the user's value (Ruling 13).
    // Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-systemparametersinfow>
    // SAFETY: pvParam is a plain value that Windows does not dereference for the three
    // actions the callers pass.
    let written = unsafe {
        SystemParametersInfoW(
            action,
            u32::from(on),
            Some(usize::from(on) as *mut c_void),
            SPIF_SENDCHANGE,
        )
    };
    if let Err(error) = &written {
        log_line(&format!("arranging: cannot set {name} to {on}: {error}"));
    }
    written.is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arranging_and_the_edges_can_be_read() {
        assert!(window_arranging().is_some());
        assert!(edge_snapping().is_some());
    }

    /// Puts the machine's values back when dropped, even after a failed assertion.
    struct PutBack(EdgeSnapping);

    impl Drop for PutBack {
        fn drop(&mut self) {
            set_edge_snapping(self.0);
        }
    }

    /// Writes the machine's real setting: run by hand on the bench only
    /// (`cargo test -p berth-shell arranging -- --ignored`), never by `tools/check.sh`.
    #[test]
    #[ignore = "toggles the owner's snap setting; run by hand on the bench"]
    fn the_edges_can_be_read_written_and_put_back() {
        let before = edge_snapping().expect("readable");
        let _put_back = PutBack(before);
        assert!(set_edge_snapping(EdgeSnapping::OFF));
        assert_eq!(edge_snapping(), Some(EdgeSnapping::OFF));
        assert!(set_edge_snapping(before));
        assert_eq!(edge_snapping(), Some(before));
    }
}
