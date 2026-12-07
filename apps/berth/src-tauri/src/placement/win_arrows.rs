//! Win+← and Win+→: which key events the keyboard hook swallows, and which place.
//!
//! It is pure: [`WinArrows::verdict`] reads one key event and answers, keeping only which
//! arrows it swallowed and whether Win's release needs the neutral key. It installs no
//! hook and places nothing: [`super::win_hook`] does both.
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

/// The state of the keys the hook took: the arrows swallowed and still down, and
/// whether one was taken since Win went down.
#[derive(Debug, Default)]
pub struct WinArrows {
    left: bool,
    right: bool,
    masked: bool,
}

impl WinArrows {
    /// The verdict on `event`. `placeable` says whether Berth may place the window in
    /// front; it is asked only for a Win+← or Win+→ press, the one case that needs it.
    ///
    /// - Win+← or Win+→ pressed, with neither Shift, Ctrl nor Alt, on a window Berth may
    ///   place: swallowed and placed. Held down, its repeats are swallowed and place
    ///   nothing more.
    /// - The release of a swallowed arrow: swallowed, with Win still down or not.
    /// - Win released after such a swallow: [`Verdict::PassAfterNeutralKey`], once.
    /// - Anything else, and every injected event (Berth's own neutral key among them):
    ///   passed.
    pub fn verdict(&mut self, event: KeyEvent, placeable: impl FnOnce() -> bool) -> Verdict {
        if event.injected {
            return Verdict::Pass;
        }
        if event.up {
            return self.released(event.key);
        }
        let (held, key) = match event.key {
            VK_LEFT => (&mut self.left, PlaceKey::LeftHalf),
            VK_RIGHT => (&mut self.right, PlaceKey::RightHalf),
            _ => return Verdict::Pass,
        };
        if *held {
            return Verdict::Swallow;
        }
        let m = event.modifiers;
        if !m.win || m.shift || m.ctrl || m.alt || !placeable() {
            return Verdict::Pass;
        }
        *held = true;
        self.masked = true;
        Verdict::SwallowAndPlace(key)
    }

    /// The verdict on the release of `key`.
    fn released(&mut self, key: u16) -> Verdict {
        let held = match key {
            VK_LEFT => &mut self.left,
            VK_RIGHT => &mut self.right,
            VK_LWIN | VK_RWIN if self.masked => {
                self.masked = false;
                return Verdict::PassAfterNeutralKey;
            }
            _ => return Verdict::Pass,
        };
        if std::mem::take(held) {
            Verdict::Swallow
        } else {
            Verdict::Pass
        }
    }
}

#[cfg(test)]
mod tests;
