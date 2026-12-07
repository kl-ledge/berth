//! Win+← and Win+→: which key events the keyboard hook swallows, and which place.
//!
//! It is pure: [`WinArrows::verdict`] reads one key event and answers, keeping each
//! arrow's state and whether Win's release needs the neutral key. It installs no hook and
//! places nothing: [`super::win_hook`] does both.
//!
//! A low-level hook cannot tell a first press from an auto-repeat (`KBDLLHOOKSTRUCT` has
//! no previous-state bit), so each arrow's state is followed through every event, passed
//! or not: only a press of an arrow that was up may place, and a release is swallowed
//! only when its press was, or the application would keep the key down.
//! Source: <https://learn.microsoft.com/windows/win32/api/winuser/ns-winuser-kbdllhookstruct>
//!
//! Win+↑ and Win+↓ are not here: Windows still handles them while its snapping is off.

use berth_core::placement::PlaceKey;
use berth_shell::KeyEvent;

// Virtual-key codes.
// Source: <https://learn.microsoft.com/windows/win32/inputdev/virtual-key-codes>
const VK_LEFT: u16 = 0x25;
const VK_RIGHT: u16 = 0x27;
const VK_LWIN: u16 = 0x5B;
const VK_RWIN: u16 = 0x5C;

/// What the hook does with one key event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Let it through.
    Pass,
    /// Keep it from every other application.
    Swallow,
    /// Keep it, and put the window in front in this place.
    SwallowAndPlace(PlaceKey),
    /// Win's release after a swallowed Win+arrow: send the neutral key first, then let it
    /// through, or Windows reads a lone Win press and opens Start.
    PassAfterNeutralKey,
}

/// Where one arrow key is, as the hook saw it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Arrow {
    /// Released, or never seen.
    #[default]
    Up,
    /// Down, and its press went to the application: so do its repeats and its release.
    Passed,
    /// Down, and its press was swallowed: so are its repeats and its release.
    Swallowed,
}

/// The state of the keys the hook follows: each arrow, and whether one was swallowed
/// since Win went down.
#[derive(Debug, Default)]
pub struct WinArrows {
    left: Arrow,
    right: Arrow,
    masked: bool,
}

impl WinArrows {
    /// The verdict on `event`. `placeable` says whether Berth may place the window in
    /// front; it is asked only for a Win+← or Win+→ press, the one case that needs it.
    ///
    /// - Win+← or Win+→ pressed while that arrow was up, with neither Shift, Ctrl nor
    ///   Alt, on a window Berth may place: swallowed and placed. Its repeats and its
    ///   release are swallowed and place nothing more.
    /// - An arrow whose press passed: its repeats and its release pass, Win or not.
    /// - Win released after a swallow: [`Verdict::PassAfterNeutralKey`], once. A fresh Win
    ///   press forgets a swallow whose Win release was never seen.
    /// - Anything else, and every injected event (Berth's own neutral key among them):
    ///   passed.
    pub fn verdict(&mut self, event: KeyEvent, placeable: impl FnOnce() -> bool) -> Verdict {
        if event.injected {
            return Verdict::Pass;
        }
        let (arrow, key) = match event.key {
            VK_LEFT => (&mut self.left, PlaceKey::LeftHalf),
            VK_RIGHT => (&mut self.right, PlaceKey::RightHalf),
            VK_LWIN | VK_RWIN => return self.win(event),
            _ => return Verdict::Pass,
        };
        if event.up {
            return match std::mem::take(arrow) {
                Arrow::Swallowed => Verdict::Swallow,
                Arrow::Up | Arrow::Passed => Verdict::Pass,
            };
        }
        match *arrow {
            Arrow::Swallowed => return Verdict::Swallow,
            Arrow::Passed => return Verdict::Pass,
            Arrow::Up => {}
        }
        let m = event.modifiers;
        if !m.win || m.shift || m.ctrl || m.alt || !placeable() {
            *arrow = Arrow::Passed;
            return Verdict::Pass;
        }
        *arrow = Arrow::Swallowed;
        self.masked = true;
        Verdict::SwallowAndPlace(key)
    }

    /// The verdict on a Win key event: always passed, after the neutral key when it
    /// releases a swallowed combination. A Win press with no Win already held (its own
    /// state lags in the hook, so a repeat shows Win held) forgets an older swallow.
    fn win(&mut self, event: KeyEvent) -> Verdict {
        if !event.up {
            if !event.modifiers.win {
                self.masked = false;
            }
            return Verdict::Pass;
        }
        if std::mem::take(&mut self.masked) {
            Verdict::PassAfterNeutralKey
        } else {
            Verdict::Pass
        }
    }
}

#[cfg(test)]
mod tests;
