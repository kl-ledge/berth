//! Whether Ctrl is held now, for a window drag that switches to drop zones under Ctrl.
//!
//! It reads the state of keys now; it hooks nothing and never takes a keystroke away from
//! anyone, so Berth cannot swallow Ctrl or slow anyone's typing. A low-level hook would
//! sit in every keystroke of the system instead.
//! Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-getasynckeystate>

use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VIRTUAL_KEY, VK_CONTROL, VK_RMENU,
};

/// Whether Ctrl is held now, AltGr not counted.
///
/// Either Ctrl key counts. AltGr reaches Windows as Ctrl plus right Alt, so Ctrl counts
/// only while right Alt is up.
/// Source: <https://learn.microsoft.com/windows/win32/inputdev/about-keyboard-input>
pub fn ctrl_held() -> bool {
    // SAFETY: GetAsyncKeyState takes a key code by value; the high bit says it is down.
    let down = |key: VIRTUAL_KEY| unsafe { GetAsyncKeyState(i32::from(key.0)) } < 0;
    ctrl_from(down(VK_CONTROL), down(VK_RMENU))
}

/// Whether the right Alt key is held now: with Ctrl, that is AltGr on the layouts that have
/// it.
pub fn right_alt_held() -> bool {
    // SAFETY: GetAsyncKeyState takes a key code by value; the high bit says it is down.
    unsafe { GetAsyncKeyState(i32::from(VK_RMENU.0)) < 0 }
}

/// Ctrl as Berth counts it, from the state of Ctrl and of right Alt.
fn ctrl_from(ctrl: bool, right_alt: bool) -> bool {
    ctrl && !right_alt
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn right_alt_cancels_ctrl() {
        assert!(ctrl_from(true, false));
        assert!(!ctrl_from(true, true)); // AltGr
        assert!(!ctrl_from(false, false));
        assert!(!ctrl_from(false, true));
    }
}
